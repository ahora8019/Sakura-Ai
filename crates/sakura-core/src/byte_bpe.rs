//! Deterministic byte-fallback BPE tokenizer for multilingual text.
//!
//! The 256 UTF-8 byte values are always present, so unseen scripts and emoji
//! remain representable. Learned merges improve compression on the training
//! corpus without introducing an unknown-token path.

use std::collections::BTreeMap;

use sha2::{Digest, Sha256};

use crate::tokenizer::{
    ModelTokenContract, TokenizerBackend, TokenizerBinding, TokenizerDescriptor, TokenizerError,
};

/// Resource and training limits for a byte-fallback BPE vocabulary.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ByteBpeConfig {
    pub vocabulary_size: u32,
    pub min_pair_frequency: usize,
    pub max_input_bytes: usize,
    pub max_output_bytes: usize,
    pub max_tokens: usize,
    /// Maximum total UTF-8 bytes consumed during offline vocabulary training.
    pub max_training_bytes: usize,
}

impl ByteBpeConfig {
    #[must_use]
    pub const fn new(
        vocabulary_size: u32,
        min_pair_frequency: usize,
        max_input_bytes: usize,
        max_output_bytes: usize,
        max_tokens: usize,
    ) -> Self {
        Self {
            vocabulary_size,
            min_pair_frequency,
            max_input_bytes,
            max_output_bytes,
            max_tokens,
            max_training_bytes: 8 * 1024 * 1024,
        }
    }

    fn validate(&self) -> Result<(), TokenizerError> {
        if self.vocabulary_size < 256
            || self.min_pair_frequency == 0
            || self.max_input_bytes == 0
            || self.max_output_bytes == 0
            || self.max_tokens == 0
            || self.max_training_bytes == 0
        {
            return Err(TokenizerError::InvalidDescriptor);
        }
        Ok(())
    }
}

/// A trained deterministic BPE tokenizer with lossless UTF-8 byte fallback.
#[derive(Debug, Clone)]
pub struct ByteBpeTokenizer {
    descriptor: TokenizerDescriptor,
    merges: Vec<(u32, u32)>,
    expansions: Vec<Vec<u8>>,
}

impl ByteBpeTokenizer {
    /// Learns at most the configured vocabulary size minus 256 merges.
    ///
    /// Pair-count ties are resolved lexicographically, making training
    /// reproducible across runs and platforms.
    pub fn train(corpus: &[&str], config: &ByteBpeConfig) -> Result<Self, TokenizerError> {
        config.validate()?;
        if corpus.is_empty() || corpus.iter().any(|text| text.is_empty()) {
            return Err(TokenizerError::EmptyInput);
        }
        let training_bytes = corpus
            .iter()
            .try_fold(0_usize, |total, text| total.checked_add(text.len()))
            .unwrap_or(usize::MAX);
        if training_bytes > config.max_training_bytes {
            return Err(TokenizerError::InputTooLarge {
                limit: config.max_training_bytes,
                actual: training_bytes,
            });
        }

        let mut sequences = corpus
            .iter()
            .map(|text| {
                text.as_bytes()
                    .iter()
                    .map(|byte| u32::from(*byte))
                    .collect()
            })
            .collect::<Vec<Vec<u32>>>();
        let mut merges = Vec::new();
        let mut expansions = (0_u16..=255)
            .map(|byte| vec![byte as u8])
            .collect::<Vec<_>>();

        while 256 + merges.len() < config.vocabulary_size as usize {
            let mut counts = BTreeMap::<(u32, u32), usize>::new();
            for sequence in &sequences {
                for pair in sequence.windows(2) {
                    *counts.entry((pair[0], pair[1])).or_default() += 1;
                }
            }

            let selected = counts
                .into_iter()
                .filter(|(_, count)| *count >= config.min_pair_frequency)
                .max_by(|(left_pair, left_count), (right_pair, right_count)| {
                    left_count
                        .cmp(right_count)
                        .then_with(|| right_pair.cmp(left_pair))
                });

            let Some(((left, right), _)) = selected else {
                break;
            };

            let new_id = 256 + merges.len() as u32;
            for sequence in &mut sequences {
                *sequence = merge_pair(sequence, left, right, new_id);
            }
            let mut bytes = expansions[left as usize].clone();
            bytes.extend_from_slice(&expansions[right as usize]);
            expansions.push(bytes);
            merges.push((left, right));
        }

        let fingerprint = vocabulary_fingerprint(&merges);
        let binding =
            TokenizerBinding::new("sakura.byte-bpe", "0.1.0", format!("sha256:{fingerprint}"));
        let descriptor = TokenizerDescriptor::new(
            "sakura.byte-bpe",
            "0.1.0",
            256 + merges.len() as u32,
            config.max_input_bytes,
            config.max_output_bytes,
            config.max_tokens,
            binding,
        );

        Ok(Self {
            descriptor,
            merges,
            expansions,
        })
    }

    /// Builds the exact model-side contract required by this vocabulary.
    #[must_use]
    pub fn model_contract(&self, max_context_tokens: usize) -> ModelTokenContract {
        ModelTokenContract::new(
            self.descriptor.vocabulary_size,
            max_context_tokens,
            self.descriptor.binding.clone(),
        )
    }

    /// Returns the number of learned merges (excluding the 256 byte tokens).
    #[must_use]
    pub fn merge_count(&self) -> usize {
        self.merges.len()
    }
}

impl TokenizerBackend for ByteBpeTokenizer {
    fn descriptor(&self) -> TokenizerDescriptor {
        self.descriptor.clone()
    }

    fn encode(&self, text: &str) -> Result<Vec<u32>, TokenizerError> {
        if text.is_empty() {
            return Err(TokenizerError::EmptyInput);
        }
        if text.len() > self.descriptor.max_input_bytes {
            return Err(TokenizerError::InputTooLarge {
                limit: self.descriptor.max_input_bytes,
                actual: text.len(),
            });
        }

        let mut tokens = text
            .as_bytes()
            .iter()
            .map(|byte| u32::from(*byte))
            .collect::<Vec<_>>();
        for (index, (left, right)) in self.merges.iter().copied().enumerate() {
            tokens = merge_pair(&tokens, left, right, 256 + index as u32);
        }
        if tokens.len() > self.descriptor.max_tokens {
            return Err(TokenizerError::TokenLimitExceeded {
                limit: self.descriptor.max_tokens,
                actual: tokens.len(),
            });
        }
        Ok(tokens)
    }

    fn decode(&self, token_ids: &[u32]) -> Result<String, TokenizerError> {
        if token_ids.is_empty() {
            return Err(TokenizerError::EmptyInput);
        }
        if token_ids.len() > self.descriptor.max_tokens {
            return Err(TokenizerError::TokenLimitExceeded {
                limit: self.descriptor.max_tokens,
                actual: token_ids.len(),
            });
        }

        let mut bytes = Vec::new();
        for token_id in token_ids {
            let Some(expansion) = self.expansions.get(*token_id as usize) else {
                return Err(TokenizerError::TokenOutOfVocabulary {
                    token_id: *token_id,
                });
            };
            bytes.extend_from_slice(expansion);
            if bytes.len() > self.descriptor.max_output_bytes {
                return Err(TokenizerError::OutputTooLarge {
                    limit: self.descriptor.max_output_bytes,
                    actual: bytes.len(),
                });
            }
        }
        String::from_utf8(bytes).map_err(|_| TokenizerError::InvalidEncodedText)
    }
}

fn merge_pair(sequence: &[u32], left: u32, right: u32, replacement: u32) -> Vec<u32> {
    let mut output = Vec::with_capacity(sequence.len());
    let mut index = 0;
    while index < sequence.len() {
        if index + 1 < sequence.len() && sequence[index] == left && sequence[index + 1] == right {
            output.push(replacement);
            index += 2;
        } else {
            output.push(sequence[index]);
            index += 1;
        }
    }
    output
}

fn vocabulary_fingerprint(merges: &[(u32, u32)]) -> String {
    let mut digest = Sha256::new();
    digest.update(b"sakura-byte-bpe-v1\0");
    digest.update(256_u32.to_be_bytes());
    for (left, right) in merges {
        digest.update(left.to_be_bytes());
        digest.update(right.to_be_bytes());
    }
    format!("{:x}", digest.finalize())
}
