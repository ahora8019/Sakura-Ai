//! Deterministic byte-level BPE tokenizer for lossless UTF-8 round-tripping.

use std::collections::{HashMap, HashSet};
use std::fmt;

const MAGIC: &[u8; 8] = b"SKBPE001";
const FORMAT_VERSION: u16 = 1;
const BASE_VOCAB_SIZE: usize = 256;
const MAX_MERGES: usize = 65_280;
const MAX_TOKEN_BYTES: usize = 1 << 20;
const MAX_TOTAL_TOKEN_BYTES: usize = 64 << 20;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BpeConfig {
    pub max_vocab_size: usize,
    pub min_pair_frequency: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TokenizerError {
    InvalidConfiguration(&'static str),
    EmptyCorpus,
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
            Self::InvalidConfiguration(message) => {\n                write!(formatter, "invalid configuration: {message}")\n            },
            Self::EmptyCorpus => write!(formatter, "training corpus must not be empty"),
            Self::PairCountOverflow => write!(formatter, "BPE pair frequency overflow"),
            Self::InvalidModel(message) => write!(formatter, "invalid tokenizer model: {message}"),
            Self::UnsupportedVersion(version) => {\n                write!(formatter, "unsupported tokenizer format version: {version}")\n            },
            Self::UnknownTokenId(id) => write!(formatter, "unknown token ID: {id}"),
            Self::InvalidUtf8 => write!(formatter, "decoded token bytes are not valid UTF-8"),
            Self::ModelTooLarge => write!(formatter, "tokenizer model exceeds safety limits"),
        }
    }
}

impl std::error::Error for TokenizerError {}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BpeTokenizer {
    token_bytes: Vec<Vec<u8>>,
    merges: Vec<(u32, u32)>,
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

        let mut sequences: Vec<Vec<u32>> = corpus
            .iter()
            .map(|text| {\n                text.as_bytes()\n                    .iter()\n                    .map(|byte| u32::from(*byte))\n                    .collect()\n            })
            .collect();
        let mut token_bytes: Vec<Vec<u8>> = (0u16..=255).map(|byte| vec![byte as u8]).collect();
        let mut merges = Vec::new();
        let mut total_token_bytes = BASE_VOCAB_SIZE;

        while token_bytes.len() < config.max_vocab_size {
            let mut counts: HashMap<(u32, u32), usize> = HashMap::new();
            for sequence in &sequences {
                for pair in sequence.windows(2) {
                    let count = counts.entry((pair[0], pair[1])).or_default();
                    *count = count\n                        .checked_add(1)\n                        .ok_or(TokenizerError::PairCountOverflow)?;
                }
            }

            let mut best: Option<((u32, u32), usize)> = None;
            for (pair, count) in counts {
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
                .ok_or(TokenizerError::InvalidModel(\n                    "merge references missing left token",\n                ))?;
            let right = token_bytes
                .get(pair.1 as usize)
                .ok_or(TokenizerError::InvalidModel(\n                    "merge references missing right token",\n                ))?;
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
            let new_id = u32::try_from(token_bytes.len())
                .map_err(|_| TokenizerError::ModelTooLarge)?;
            for sequence in &mut sequences {
                *sequence = merge_sequence(sequence, pair, new_id);
            }
            merges.push(pair);
            token_bytes.push(merged);
        }

        Ok(Self {\n            token_bytes,\n            merges,\n        })
    }

    pub fn encode(&self, text: &str) -> Result<Vec<u32>, TokenizerError> {
        let mut sequence: Vec<u32> = text\n            .as_bytes()\n            .iter()\n            .map(|byte| u32::from(*byte))\n            .collect();
        for (rank, pair) in self.merges.iter().copied().enumerate() {
            let new_id = u32::try_from(BASE_VOCAB_SIZE + rank)
                .map_err(|_| TokenizerError::ModelTooLarge)?;
            sequence = merge_sequence(&sequence, pair, new_id);
        }
        Ok(sequence)
    }

    pub fn decode(&self, ids: &[u32]) -> Result<String, TokenizerError> {
        let mut bytes = Vec::new();
        for &id in ids {
            let token = self
                .token_bytes
                .get(id as usize)
                .ok_or(TokenizerError::UnknownTokenId(id))?;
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
            return Err(TokenizerError::InvalidModel(\n                "unexpected base vocabulary size",\n            ));
        }
        let merge_count = u32::from_le_bytes([bytes[12], bytes[13], bytes[14], bytes[15]]) as usize;
        if merge_count > MAX_MERGES {
            return Err(TokenizerError::ModelTooLarge);
        }
        let expected_len = 16usize
            .checked_add(\n                merge_count\n                    .checked_mul(8)\n                    .ok_or(TokenizerError::ModelTooLarge)?,\n            )
            .ok_or(TokenizerError::ModelTooLarge)?;
        if bytes.len() != expected_len {
            return Err(TokenizerError::InvalidModel(\n                "incorrect serialized length",\n            ));
        }

        let mut token_bytes: Vec<Vec<u8>> = (0u16..=255).map(|byte| vec![byte as u8]).collect();
        let mut merges = Vec::with_capacity(merge_count);
        let mut seen = HashSet::with_capacity(merge_count);
        let mut total_bytes = BASE_VOCAB_SIZE;
        for chunk in bytes[16..].chunks_exact(8) {
            let left = u32::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]);
            let right = u32::from_le_bytes([chunk[4], chunk[5], chunk[6], chunk[7]]);
            let current_size = token_bytes.len() as u32;
            if left >= current_size || right >= current_size {
                return Err(TokenizerError::InvalidModel(\n                    "merge references a future token",\n                ));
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

        Ok(Self { token_bytes, merges })
    }
}

fn merge_sequence(sequence: &[u32], pair: (u32, u32), merged_id: u32) -> Vec<u32> {
    let mut output = Vec::with_capacity(sequence.len());
    let mut index = 0;
    while index < sequence.len() {
        if index + 1 < sequence.len() && (sequence[index], sequence[index + 1]) == pair {
            output.push(merged_id);
            index += 2;
        } else {
            output.push(sequence[index]);
            index += 1;
        }
    }
    output
}
