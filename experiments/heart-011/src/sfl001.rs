//! SFL-001's frozen, document-level bilingual micro-corpus and evaluation helpers.
//! This module is experiment-scoped: it does not alter the governed learning-data pipeline.

use crate::{next_byte_cross_entropy, DecoderModel, ModelError};
use std::collections::HashSet;
use std::fmt::{Display, Formatter};

pub const MAX_SEQUENCE_BYTES: usize = 64;
const EMBEDDED_CORPUS: &str = include_str!("../data/sfl001_corpus.tsv");

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DatasetRecord {
    pub id: String,
    pub text: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Dataset {
    training: Vec<DatasetRecord>,
    validation: Vec<DatasetRecord>,
    test: Vec<DatasetRecord>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DatasetError {
    InvalidMaximumLength,
    MalformedLine {
        line: usize,
    },
    InvalidSplit {
        line: usize,
    },
    EmptyId {
        line: usize,
    },
    DuplicateId {
        line: usize,
    },
    DuplicateText {
        line: usize,
    },
    EmptyText {
        line: usize,
    },
    SequenceTooShort {
        line: usize,
    },
    SequenceTooLong {
        line: usize,
        bytes: usize,
        maximum: usize,
    },
    MissingTraining,
    MissingValidation,
    MissingTest,
}

impl Display for DatasetError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidMaximumLength => formatter.write_str("dataset.invalid_maximum_length"),
            Self::MalformedLine { line } => write!(formatter, "dataset.malformed_line:{line}"),
            Self::InvalidSplit { line } => write!(formatter, "dataset.invalid_split:{line}"),
            Self::EmptyId { line } => write!(formatter, "dataset.empty_id:{line}"),
            Self::DuplicateId { line } => write!(formatter, "dataset.duplicate_id:{line}"),
            Self::DuplicateText { line } => write!(formatter, "dataset.duplicate_text:{line}"),
            Self::EmptyText { line } => write!(formatter, "dataset.empty_text:{line}"),
            Self::SequenceTooShort { line } => {
                write!(formatter, "dataset.sequence_too_short:{line}")
            }
            Self::SequenceTooLong {
                line,
                bytes,
                maximum,
            } => {
                write!(
                    formatter,
                    "dataset.sequence_too_long:{line}:{bytes}:{maximum}"
                )
            }
            Self::MissingTraining => formatter.write_str("dataset.missing_training_split"),
            Self::MissingValidation => formatter.write_str("dataset.missing_validation_split"),
            Self::MissingTest => formatter.write_str("dataset.missing_test_split"),
        }
    }
}

impl std::error::Error for DatasetError {}

impl Dataset {
    /// Parse a strict TSV corpus: split<TAB>id<TAB>text.
    /// Exact duplicate text is rejected across the entire corpus to prevent split leakage.
    pub fn parse_tsv(source: &str, maximum_sequence_bytes: usize) -> Result<Self, DatasetError> {
        if maximum_sequence_bytes < 2 {
            return Err(DatasetError::InvalidMaximumLength);
        }

        let mut training = Vec::new();
        let mut validation = Vec::new();
        let mut test = Vec::new();
        let mut ids = HashSet::new();
        let mut texts = HashSet::new();

        for (zero_based_line, raw_line) in source.lines().enumerate() {
            let line_number = zero_based_line + 1;
            if raw_line.trim().is_empty() || raw_line.trim_start().starts_with('#') {
                continue;
            }

            let mut fields = raw_line.splitn(3, '\t');
            let split = fields
                .next()
                .ok_or(DatasetError::MalformedLine { line: line_number })?;
            let id = fields
                .next()
                .ok_or(DatasetError::MalformedLine { line: line_number })?;
            let text = fields
                .next()
                .ok_or(DatasetError::MalformedLine { line: line_number })?;

            if id.trim().is_empty() {
                return Err(DatasetError::EmptyId { line: line_number });
            }
            let destination = match split {
                "train" => &mut training,
                "validation" => &mut validation,
                "test" => &mut test,
                _ => return Err(DatasetError::InvalidSplit { line: line_number }),
            };
            if !ids.insert(id.to_owned()) {
                return Err(DatasetError::DuplicateId { line: line_number });
            }
            if !texts.insert(text.to_owned()) {
                return Err(DatasetError::DuplicateText { line: line_number });
            }
            let byte_length = text.len();
            if byte_length == 0 {
                return Err(DatasetError::EmptyText { line: line_number });
            }
            if byte_length < 2 {
                return Err(DatasetError::SequenceTooShort { line: line_number });
            }
            if byte_length > maximum_sequence_bytes {
                return Err(DatasetError::SequenceTooLong {
                    line: line_number,
                    bytes: byte_length,
                    maximum: maximum_sequence_bytes,
                });
            }

            destination.push(DatasetRecord {
                id: id.to_owned(),
                text: text.to_owned(),
            });
        }

        if training.is_empty() {
            return Err(DatasetError::MissingTraining);
        }
        if validation.is_empty() {
            return Err(DatasetError::MissingValidation);
        }

        if test.is_empty() {
            return Err(DatasetError::MissingTest);
        }

        Ok(Self {
            training,
            validation,
            test,
        })
    }

    pub fn training_records(&self) -> &[DatasetRecord] {
        &self.training
    }

    pub fn validation_records(&self) -> &[DatasetRecord] {
        &self.validation
    }

    pub fn test_records(&self) -> &[DatasetRecord] {
        &self.test
    }
}

pub fn load_embedded_dataset() -> Result<Dataset, DatasetError> {
    Dataset::parse_tsv(EMBEDDED_CORPUS, MAX_SEQUENCE_BYTES)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CheckpointSelectionError {
    InvalidPatience,
    InvalidLoss,
}

impl Display for CheckpointSelectionError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidPatience => formatter.write_str("checkpoint_selection.invalid_patience"),
            Self::InvalidLoss => formatter.write_str("checkpoint_selection.invalid_loss"),
        }
    }
}

impl std::error::Error for CheckpointSelectionError {}

/// Deterministically tracks the best validation checkpoint and early-stopping patience.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ValidationCheckpointSelector {
    best_loss: f64,
    best_epoch: usize,
    patience: usize,
    epochs_without_improvement: usize,
}

impl ValidationCheckpointSelector {
    pub fn new(
        initial_validation_loss: f64,
        patience: usize,
    ) -> Result<Self, CheckpointSelectionError> {
        if patience == 0 {
            return Err(CheckpointSelectionError::InvalidPatience);
        }
        if !initial_validation_loss.is_finite() {
            return Err(CheckpointSelectionError::InvalidLoss);
        }
        Ok(Self {
            best_loss: initial_validation_loss,
            best_epoch: 0,
            patience,
            epochs_without_improvement: 0,
        })
    }

    /// Returns true when this epoch establishes a strictly lower validation loss.
    pub fn observe(
        &mut self,
        epoch: usize,
        validation_loss: f64,
    ) -> Result<bool, CheckpointSelectionError> {
        if !validation_loss.is_finite() {
            return Err(CheckpointSelectionError::InvalidLoss);
        }
        if validation_loss < self.best_loss {
            self.best_loss = validation_loss;
            self.best_epoch = epoch;
            self.epochs_without_improvement = 0;
            Ok(true)
        } else {
            self.epochs_without_improvement = self.epochs_without_improvement.saturating_add(1);
            Ok(false)
        }
    }

    pub const fn best_loss(&self) -> f64 {
        self.best_loss
    }

    pub const fn best_epoch(&self) -> usize {
        self.best_epoch
    }

    pub const fn epochs_without_improvement(&self) -> usize {
        self.epochs_without_improvement
    }

    pub const fn patience_remaining(&self) -> usize {
        self.patience
            .saturating_sub(self.epochs_without_improvement)
    }

    pub const fn should_stop(&self) -> bool {
        self.epochs_without_improvement >= self.patience
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ByteMetrics {
    pub mean_loss: f64,
    pub accuracy: f64,
    pub token_count: usize,
}

/// Evaluate next-byte cross-entropy and top-1 accuracy over independent records.
pub fn evaluate_model(
    model: &DecoderModel,
    records: &[DatasetRecord],
) -> Result<ByteMetrics, ModelError> {
    if records.is_empty() {
        return Err(ModelError::EmptyInput);
    }

    let mut total_loss = 0.0;
    let mut correct = 0usize;
    let mut token_count = 0usize;

    for record in records {
        let tokens: Vec<u16> = record
            .text
            .as_bytes()
            .iter()
            .map(|byte| u16::from(*byte))
            .collect();
        if tokens.len() < 2 {
            return Err(ModelError::InsufficientSequence);
        }
        let targets = &tokens[1..];
        let logits = model.forward(&tokens[..tokens.len() - 1])?;
        total_loss += next_byte_cross_entropy(&logits, targets)? * targets.len() as f64;

        for (row, target) in logits.iter().zip(targets) {
            let predicted = argmax(row)?;
            if predicted == *target {
                correct += 1;
            }
        }
        token_count += targets.len();
    }

    if token_count == 0 {
        return Err(ModelError::EmptyInput);
    }
    Ok(ByteMetrics {
        mean_loss: total_loss / token_count as f64,
        accuracy: correct as f64 / token_count as f64,
        token_count,
    })
}

/// Unigram byte baseline estimated only from training targets with Laplace alpha=1.
pub fn unigram_baseline(
    training: &[DatasetRecord],
    validation: &[DatasetRecord],
) -> Result<ByteMetrics, ModelError> {
    if training.is_empty() || validation.is_empty() {
        return Err(ModelError::EmptyInput);
    }

    let mut counts = [0usize; 256];
    let mut training_target_count = 0usize;
    for record in training {
        let bytes = record.text.as_bytes();
        if bytes.len() < 2 {
            return Err(ModelError::InsufficientSequence);
        }
        for byte in &bytes[1..] {
            counts[usize::from(*byte)] += 1;
            training_target_count += 1;
        }
    }
    if training_target_count == 0 {
        return Err(ModelError::EmptyInput);
    }

    let predicted = counts
        .iter()
        .enumerate()
        .max_by_key(|(byte, count)| (**count, std::cmp::Reverse(*byte)))
        .map(|(byte, _)| byte)
        .ok_or(ModelError::InvalidLogits)?;
    let denominator = (training_target_count + 256) as f64;
    let mut total_loss = 0.0;
    let mut correct = 0usize;
    let mut token_count = 0usize;

    for record in validation {
        let bytes = record.text.as_bytes();
        if bytes.len() < 2 {
            return Err(ModelError::InsufficientSequence);
        }
        for target in &bytes[1..] {
            let probability = (counts[usize::from(*target)] + 1) as f64 / denominator;
            total_loss -= probability.ln();
            if usize::from(*target) == predicted {
                correct += 1;
            }
            token_count += 1;
        }
    }

    if token_count == 0 {
        return Err(ModelError::EmptyInput);
    }
    Ok(ByteMetrics {
        mean_loss: total_loss / token_count as f64,
        accuracy: correct as f64 / token_count as f64,
        token_count,
    })
}

fn argmax(logits: &[f64]) -> Result<u16, ModelError> {
    if logits.len() != 256 || logits.iter().any(|value| !value.is_finite()) {
        return Err(ModelError::InvalidLogits);
    }
    let mut best_index = 0usize;
    for index in 1..logits.len() {
        if logits[index] > logits[best_index] {
            best_index = index;
        }
    }
    Ok(best_index as u16)
}
