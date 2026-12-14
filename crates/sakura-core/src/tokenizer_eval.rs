//! Deterministic held-out evaluation metrics for tokenizer backends.

use std::collections::{BTreeMap, HashSet};

use crate::tokenizer::{TokenizerBackend, TokenizerError};

/// One labeled sample in a tokenizer evaluation split.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TokenizerEvaluationSample {
    pub id: String,
    pub language: String,
    pub text: String,
}

/// Aggregate tokenization metrics for a sample set.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TokenizerEvaluationMetrics {
    pub sample_count: usize,
    pub input_bytes: usize,
    /// Baseline token count when every UTF-8 byte is one token.
    pub byte_baseline_tokens: usize,
    pub bpe_tokens: usize,
    /// Signed percentage reduction, in basis points, relative to byte fallback.
    /// Negative values mean the evaluated tokenizer used more tokens than baseline.
    pub token_reduction_basis_points: i64,
    pub exact_round_trips: usize,
}

/// Reproducible overall and per-language tokenizer evaluation results.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TokenizerEvaluationReport {
    pub overall: TokenizerEvaluationMetrics,
    pub by_language: BTreeMap<String, TokenizerEvaluationMetrics>,
}

/// Failures encountered while validating or evaluating a sample set.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TokenizerEvaluationError {
    EmptyDataset,
    InvalidSample,
    DuplicateSampleId { sample_id: String },
    RoundTripMismatch { sample_id: String },
    MetricOverflow,
    Tokenizer(TokenizerError),
}

impl TokenizerEvaluationReport {
    /// Evaluates exact round-trip behavior and token counts on caller-supplied samples.
    ///
    /// The caller is responsible for ensuring that samples belong to a held-out split
    /// and were not used to train the tokenizer vocabulary.
    pub fn evaluate<T: TokenizerBackend>(
        tokenizer: &T,
        samples: &[TokenizerEvaluationSample],
    ) -> Result<Self, TokenizerEvaluationError> {
        if samples.is_empty() {
            return Err(TokenizerEvaluationError::EmptyDataset);
        }

        let mut report = Self::default();
        let mut seen_ids = HashSet::with_capacity(samples.len());

        for sample in samples {
            if sample.id.trim().is_empty()
                || sample.language.trim().is_empty()
                || sample.text.is_empty()
            {
                return Err(TokenizerEvaluationError::InvalidSample);
            }
            if !seen_ids.insert(sample.id.as_str()) {
                return Err(TokenizerEvaluationError::DuplicateSampleId {
                    sample_id: sample.id.clone(),
                });
            }

            let token_ids = tokenizer
                .encode(&sample.text)
                .map_err(TokenizerEvaluationError::Tokenizer)?;
            let decoded = tokenizer
                .decode(&token_ids)
                .map_err(TokenizerEvaluationError::Tokenizer)?;
            if decoded != sample.text {
                return Err(TokenizerEvaluationError::RoundTripMismatch {
                    sample_id: sample.id.clone(),
                });
            }

            let input_bytes = sample.text.len();
            let token_count = token_ids.len();
            add_sample(&mut report.overall, input_bytes, token_count)?;
            add_sample(
                report
                    .by_language
                    .entry(sample.language.clone())
                    .or_default(),
                input_bytes,
                token_count,
            )?;
        }

        finalize_metrics(&mut report.overall)?;
        for metrics in report.by_language.values_mut() {
            finalize_metrics(metrics)?;
        }

        Ok(report)
    }
}

fn add_sample(
    metrics: &mut TokenizerEvaluationMetrics,
    input_bytes: usize,
    token_count: usize,
) -> Result<(), TokenizerEvaluationError> {
    metrics.sample_count = metrics
        .sample_count
        .checked_add(1)
        .ok_or(TokenizerEvaluationError::MetricOverflow)?;
    metrics.input_bytes = metrics
        .input_bytes
        .checked_add(input_bytes)
        .ok_or(TokenizerEvaluationError::MetricOverflow)?;
    metrics.byte_baseline_tokens = metrics
        .byte_baseline_tokens
        .checked_add(input_bytes)
        .ok_or(TokenizerEvaluationError::MetricOverflow)?;
    metrics.bpe_tokens = metrics
        .bpe_tokens
        .checked_add(token_count)
        .ok_or(TokenizerEvaluationError::MetricOverflow)?;
    metrics.exact_round_trips = metrics
        .exact_round_trips
        .checked_add(1)
        .ok_or(TokenizerEvaluationError::MetricOverflow)?;
    Ok(())
}

fn finalize_metrics(
    metrics: &mut TokenizerEvaluationMetrics,
) -> Result<(), TokenizerEvaluationError> {
    let baseline = i128::try_from(metrics.byte_baseline_tokens)
        .map_err(|_| TokenizerEvaluationError::MetricOverflow)?;
    let tokens =
        i128::try_from(metrics.bpe_tokens).map_err(|_| TokenizerEvaluationError::MetricOverflow)?;
    if baseline == 0 {
        return Err(TokenizerEvaluationError::MetricOverflow);
    }
    let reduction = (baseline - tokens)
        .checked_mul(10_000)
        .ok_or(TokenizerEvaluationError::MetricOverflow)?
        / baseline;
    metrics.token_reduction_basis_points =
        i64::try_from(reduction).map_err(|_| TokenizerEvaluationError::MetricOverflow)?;
    Ok(())
}
