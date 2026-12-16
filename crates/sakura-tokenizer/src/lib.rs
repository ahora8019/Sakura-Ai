//! Deterministic byte-level BPE tokenizer for lossless UTF-8 round-tripping.

use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, HashSet};
use std::fmt;

const MAGIC: &[u8; 8] = b"SKBPE001";
const FORMAT_VERSION: u16 = 1;
const BASE_VOCAB_SIZE: usize = 256;
const MAX_MERGES: usize = 65_280;
const MAX_TOKEN_BYTES: usize = 1 << 20;
const MAX_TOTAL_TOKEN_BYTES: usize = 64 << 20;
pub const MAX_TRAINING_CORPUS_BYTES: usize = 1 << 20;
pub const MAX_ENCODE_BYTES: usize = 1 << 20;
pub const MAX_DECODE_BYTES: usize = 4 << 20;
const PRIORITY_QUEUE_MIN_MERGES: usize = 128;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BpeConfig {
    pub max_vocab_size: usize,
    pub min_pair_frequency: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TokenizerError {
    InvalidConfiguration(&'static str),
    EmptyCorpus,
    TrainingCorpusTooLarge { limit: usize, actual: usize },
    InputTooLarge { limit: usize, actual: usize },
    DecodedOutputTooLarge { limit: usize, actual: usize },
    PairCountOverflow,
    InvalidModel(&'static str),
    UnsupportedVersion(u16),
    UnknownTokenId(u32),
    InvalidUtf8,
    ModelTooLarge,
}

impl fmt::Display for TokenizerError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidConfiguration(message) => {
                write!(formatter, "invalid configuration: {message}")
            }
            Self::EmptyCorpus => write!(formatter, "training corpus must not be empty"),
            Self::TrainingCorpusTooLarge { limit, actual } => {
                write!(
                    formatter,
                    "training corpus is too large: {actual} bytes (limit {limit})"
                )
            }
            Self::InputTooLarge { limit, actual } => {
                write!(
                    formatter,
                    "input text is too large: {actual} bytes (limit {limit})"
                )
            }
            Self::DecodedOutputTooLarge { limit, actual } => {
                write!(
                    formatter,
                    "decoded output is too large: {actual} bytes (limit {limit})"
                )
            }
            Self::PairCountOverflow => write!(formatter, "BPE pair frequency overflow"),
            Self::InvalidModel(message) => write!(formatter, "invalid tokenizer model: {message}"),
            Self::UnsupportedVersion(version) => {
                write!(formatter, "unsupported tokenizer format version: {version}")
            }
            Self::UnknownTokenId(id) => write!(formatter, "unknown token ID: {id}"),
            Self::InvalidUtf8 => write!(formatter, "decoded token bytes are not valid UTF-8"),
            Self::ModelTooLarge => write!(formatter, "tokenizer model exceeds safety limits"),
        }
    }
}

impl std::error::Error for TokenizerError {}

#[derive(Debug, Clone, Copy)]
struct EncodeNode {
    token_id: u32,
    previous: Option<usize>,
    next: Option<usize>,
    active: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BpeTokenizer {
    token_bytes: Vec<Vec<u8>>,
    merges: Vec<(u32, u32)>,
    merge_lookup: HashMap<(u32, u32), (usize, u32)>,
}

impl BpeTokenizer {
    pub fn train(corpus: &[&str], config: BpeConfig) -> Result<Self, TokenizerError> {
        if config.max_vocab_size < BASE_VOCAB_SIZE {
            return Err(TokenizerError::InvalidConfiguration(
                "max_vocab_size must be at least 256",
            ));
        }
        if config.max_vocab_size > BASE_VOCAB_SIZE + MAX_MERGES {
            return Err(TokenizerError::InvalidConfiguration(
                "max_vocab_size exceeds the implementation safety limit",
            ));
        }
        if config.min_pair_frequency == 0 {
            return Err(TokenizerError::InvalidConfiguration(
                "min_pair_frequency must be greater than zero",
            ));
        }
        if corpus.is_empty() {
            return Err(TokenizerError::EmptyCorpus);
        }

        let mut corpus_bytes = 0usize;
        for text in corpus {
            corpus_bytes = corpus_bytes.checked_add(text.len()).ok_or(
                TokenizerError::TrainingCorpusTooLarge {
                    limit: MAX_TRAINING_CORPUS_BYTES,
                    actual: usize::MAX,
                },
            )?;
            if corpus_bytes > MAX_TRAINING_CORPUS_BYTES {
                return Err(TokenizerError::TrainingCorpusTooLarge {
                    limit: MAX_TRAINING_CORPUS_BYTES,
                    actual: corpus_bytes,
                });
            }
        }

        let mut sequences: Vec<Vec<u32>> = corpus
            .iter()
            .map(|text| {
                text.as_bytes()
                    .iter()
                    .map(|byte| u32::from(*byte))
                    .collect()
            })
            .collect();
        let mut token_bytes: Vec<Vec<u8>> = (0u16..=255).map(|byte| vec![byte as u8]).collect();
        let mut merges = Vec::new();
        let mut total_token_bytes = BASE_VOCAB_SIZE;
        // Reuse the pair-count table across merge rounds to retain its allocation.
        let mut counts: HashMap<(u32, u32), usize> = HashMap::new();

        while token_bytes.len() < config.max_vocab_size {
            counts.clear();
            for sequence in &sequences {
                for pair in sequence.windows(2) {
                    let count = counts.entry((pair[0], pair[1])).or_default();
                    *count = count
                        .checked_add(1)
                        .ok_or(TokenizerError::PairCountOverflow)?;
                }
            }

            let mut best: Option<((u32, u32), usize)> = None;
            for (&pair, &count) in &counts {
                if count < config.min_pair_frequency {
                    continue;
                }
                match best {
                    None => best = Some((pair, count)),
                    Some((best_pair, best_count))
                        if count > best_count || (count == best_count && pair < best_pair) =>
                    {
                        best = Some((pair, count));
                    }
                    _ => {}
                }
            }

            let Some((pair, _)) = best else {
                break;
            };
            let left = token_bytes
                .get(pair.0 as usize)
                .ok_or(TokenizerError::InvalidModel(
                    "merge references missing left token",
                ))?;
            let right = token_bytes
                .get(pair.1 as usize)
                .ok_or(TokenizerError::InvalidModel(
                    "merge references missing right token",
                ))?;
            let merged_len = left
                .len()
                .checked_add(right.len())
                .ok_or(TokenizerError::ModelTooLarge)?;
            if merged_len > MAX_TOKEN_BYTES {
                break;
            }
            let Some(next_total) = total_token_bytes.checked_add(merged_len) else {
                break;
            };
            if next_total > MAX_TOTAL_TOKEN_BYTES {
                break;
            }
            total_token_bytes = next_total;
            let mut merged = Vec::with_capacity(merged_len);
            merged.extend_from_slice(left);
            merged.extend_from_slice(right);
            let new_id =
                u32::try_from(token_bytes.len()).map_err(|_| TokenizerError::ModelTooLarge)?;
            for sequence in &mut sequences {
                merge_sequence_in_place(sequence, pair, new_id);
            }
            merges.push(pair);
            token_bytes.push(merged);
        }

        let merge_lookup = build_merge_lookup(&merges);
        Ok(Self {
            token_bytes,
            merges,
            merge_lookup,
        })
    }

    pub fn encode(&self, text: &str) -> Result<Vec<u32>, TokenizerError> {
        if text.len() > MAX_ENCODE_BYTES {
            return Err(TokenizerError::InputTooLarge {
                limit: MAX_ENCODE_BYTES,
                actual: text.len(),
            });
        }
        if text.is_empty() {
            return Ok(Vec::new());
        }

        if self.merges.len() <= PRIORITY_QUEUE_MIN_MERGES {
            let mut sequence: Vec<u32> = text
                .as_bytes()
                .iter()
                .map(|byte| u32::from(*byte))
                .collect();
            for (rank, pair) in self.merges.iter().copied().enumerate() {
                let merged_id = u32::try_from(BASE_VOCAB_SIZE + rank)
                    .map_err(|_| TokenizerError::ModelTooLarge)?;
                merge_sequence_in_place(&mut sequence, pair, merged_id);
            }
            return Ok(sequence);
        }

        let bytes = text.as_bytes();
        let mut nodes = Vec::with_capacity(bytes.len());
        for (index, byte) in bytes.iter().enumerate() {
            nodes.push(EncodeNode {
                token_id: u32::from(*byte),
                previous: index.checked_sub(1),
                next: (index + 1 < bytes.len()).then_some(index + 1),
                active: true,
            });
        }

        let mut candidates = BinaryHeap::new();
        for index in 0..nodes.len().saturating_sub(1) {
            push_candidate(&mut candidates, &nodes, index, &self.merge_lookup);
        }

        while let Some(Reverse((rank, left_index, right_index))) = candidates.pop() {
            if !nodes[left_index].active
                || !nodes[right_index].active
                || nodes[left_index].next != Some(right_index)
            {
                continue;
            }

            let pair = (nodes[left_index].token_id, nodes[right_index].token_id);
            let Some(&(current_rank, merged_id)) = self.merge_lookup.get(&pair) else {
                continue;
            };
            if current_rank != rank {
                continue;
            }

            nodes[left_index].token_id = merged_id;
            nodes[left_index].next = nodes[right_index].next;
            nodes[right_index].active = false;
            if let Some(next_index) = nodes[right_index].next {
                nodes[next_index].previous = Some(left_index);
            }

            if let Some(previous_index) = nodes[left_index].previous {
                push_candidate(&mut candidates, &nodes, previous_index, &self.merge_lookup);
            }
            push_candidate(&mut candidates, &nodes, left_index, &self.merge_lookup);
        }

        let mut output = Vec::with_capacity(bytes.len());
        let mut current = Some(0usize);
        while let Some(index) = current {
            if nodes[index].active {
                output.push(nodes[index].token_id);
            }
            current = nodes[index].next;
        }
        Ok(output)
    }

    pub fn decode(&self, ids: &[u32]) -> Result<String, TokenizerError> {
        let mut bytes = Vec::new();
        for &id in ids {
            let token = self
                .token_bytes
                .get(id as usize)
                .ok_or(TokenizerError::UnknownTokenId(id))?;
            let next_len = bytes.len().checked_add(token.len()).ok_or(
                TokenizerError::DecodedOutputTooLarge {
                    limit: MAX_DECODE_BYTES,
                    actual: usize::MAX,
                },
            )?;
            if next_len > MAX_DECODE_BYTES {
                return Err(TokenizerError::DecodedOutputTooLarge {
                    limit: MAX_DECODE_BYTES,
                    actual: next_len,
                });
            }
            bytes.extend_from_slice(token);
        }
        String::from_utf8(bytes).map_err(|_| TokenizerError::InvalidUtf8)
    }

    pub fn vocab_size(&self) -> usize {
        self.token_bytes.len()
    }

    pub fn format_version(&self) -> u16 {
        FORMAT_VERSION
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut output = Vec::with_capacity(16 + self.merges.len() * 8);
        output.extend_from_slice(MAGIC);
        output.extend_from_slice(&FORMAT_VERSION.to_le_bytes());
        output.extend_from_slice(&(BASE_VOCAB_SIZE as u16).to_le_bytes());
        output.extend_from_slice(&(self.merges.len() as u32).to_le_bytes());
        for (left, right) in &self.merges {
            output.extend_from_slice(&left.to_le_bytes());
            output.extend_from_slice(&right.to_le_bytes());
        }
        output
    }

    pub fn from_bytes(bytes: &[u8]) -> Result<Self, TokenizerError> {
        if bytes.len() < 16 || &bytes[..8] != MAGIC {
            return Err(TokenizerError::InvalidModel("bad or truncated header"));
        }
        let version = u16::from_le_bytes([bytes[8], bytes[9]]);
        if version != FORMAT_VERSION {
            return Err(TokenizerError::UnsupportedVersion(version));
        }
        let base_size = u16::from_le_bytes([bytes[10], bytes[11]]) as usize;
        if base_size != BASE_VOCAB_SIZE {
            return Err(TokenizerError::InvalidModel(
                "unexpected base vocabulary size",
            ));
        }
        let merge_count = u32::from_le_bytes([bytes[12], bytes[13], bytes[14], bytes[15]]) as usize;
        if merge_count > MAX_MERGES {
            return Err(TokenizerError::ModelTooLarge);
        }
        let expected_len = 16usize
            .checked_add(
                merge_count
                    .checked_mul(8)
                    .ok_or(TokenizerError::ModelTooLarge)?,
            )
            .ok_or(TokenizerError::ModelTooLarge)?;
        if bytes.len() != expected_len {
            return Err(TokenizerError::InvalidModel("incorrect serialized length"));
        }

        let mut token_bytes: Vec<Vec<u8>> = (0u16..=255).map(|byte| vec![byte as u8]).collect();
        let mut merges = Vec::with_capacity(merge_count);
        let mut seen = HashSet::with_capacity(merge_count);
        let mut total_bytes = BASE_VOCAB_SIZE;
        let (merge_chunks, remainder) = bytes[16..].as_chunks::<8>();
        if !remainder.is_empty() {
            return Err(TokenizerError::InvalidModel("incorrect serialized length"));
        }
        for chunk in merge_chunks {
            let left = u32::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]);
            let right = u32::from_le_bytes([chunk[4], chunk[5], chunk[6], chunk[7]]);
            let current_size = token_bytes.len() as u32;
            if left >= current_size || right >= current_size {
                return Err(TokenizerError::InvalidModel(
                    "merge references a future token",
                ));
            }
            if !seen.insert((left, right)) {
                return Err(TokenizerError::InvalidModel("duplicate merge pair"));
            }
            let left_bytes = &token_bytes[left as usize];
            let right_bytes = &token_bytes[right as usize];
            let merged_len = left_bytes
                .len()
                .checked_add(right_bytes.len())
                .ok_or(TokenizerError::ModelTooLarge)?;
            if merged_len > MAX_TOKEN_BYTES {
                return Err(TokenizerError::ModelTooLarge);
            }
            total_bytes = total_bytes
                .checked_add(merged_len)
                .ok_or(TokenizerError::ModelTooLarge)?;
            if total_bytes > MAX_TOTAL_TOKEN_BYTES {
                return Err(TokenizerError::ModelTooLarge);
            }
            let mut merged = Vec::with_capacity(merged_len);
            merged.extend_from_slice(left_bytes);
            merged.extend_from_slice(right_bytes);
            merges.push((left, right));
            token_bytes.push(merged);
        }

        let merge_lookup = build_merge_lookup(&merges);
        Ok(Self {
            token_bytes,
            merges,
            merge_lookup,
        })
    }
}

fn build_merge_lookup(merges: &[(u32, u32)]) -> HashMap<(u32, u32), (usize, u32)> {
    merges
        .iter()
        .copied()
        .enumerate()
        .map(|(rank, pair)| {
            (
                pair,
                (
                    rank,
                    u32::try_from(BASE_VOCAB_SIZE + rank).expect("bounded merge rank"),
                ),
            )
        })
        .collect()
}

fn push_candidate(
    candidates: &mut BinaryHeap<Reverse<(usize, usize, usize)>>,
    nodes: &[EncodeNode],
    left_index: usize,
    merge_lookup: &HashMap<(u32, u32), (usize, u32)>,
) {
    if !nodes[left_index].active {
        return;
    }
    let Some(right_index) = nodes[left_index].next else {
        return;
    };
    if !nodes[right_index].active {
        return;
    }

    let pair = (nodes[left_index].token_id, nodes[right_index].token_id);
    if let Some((rank, _)) = merge_lookup.get(&pair) {
        candidates.push(Reverse((*rank, left_index, right_index)));
    }
}

fn merge_sequence_in_place(sequence: &mut Vec<u32>, pair: (u32, u32), merged_id: u32) {
    let mut read = 0usize;
    let mut write = 0usize;
    let original_len = sequence.len();

    while read < original_len {
        if read + 1 < original_len && (sequence[read], sequence[read + 1]) == pair {
            sequence[write] = merged_id;
            read += 2;
        } else {
            let token_id = sequence[read];
            sequence[write] = token_id;
            read += 1;
        }
        write += 1;
    }

    sequence.truncate(write);
}
