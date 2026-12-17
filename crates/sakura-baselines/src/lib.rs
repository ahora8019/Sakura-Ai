//! Byte-level statistical baselines and experiment training harness.
pub mod bigram;
pub mod config;
pub mod manifest;
pub mod metrics;
pub mod random;
pub mod smoothing;
pub mod training;
pub mod unigram;

pub use bigram::BigramBaseline;
pub use metrics::{evaluate_probabilities, BaselineError, BaselineMetrics};
pub use random::RandomBaseline;
pub use smoothing::{select_smoothing, BaselineKind, SmoothingSelection};
pub use unigram::UnigramBaseline;

use sakura_data::data::TrainingSample;

/// Return all next-byte targets. The first byte in each sample is context, not a target.
pub(crate) fn targets(samples: &[TrainingSample]) -> impl Iterator<Item = u8> + '_ {
    samples
        .iter()
        .flat_map(|sample| sample.tokens.iter().skip(1).map(|token| *token as u8))
}

/// Return consecutive (context, target) pairs for the same byte-level target convention.
pub(crate) fn transitions(samples: &[TrainingSample]) -> impl Iterator<Item = (u8, u8)> + '_ {
    samples.iter().flat_map(|sample| {
        sample
            .tokens
            .windows(2)
            .map(|pair| (pair[0] as u8, pair[1] as u8))
    })
}

/// Reject token IDs outside the byte vocabulary rather than silently truncating them.
pub(crate) fn validate_samples(samples: &[TrainingSample]) -> Result<(), BaselineError> {
    if samples
        .iter()
        .any(|sample| sample.tokens.iter().any(|token| *token > 255))
    {
        return Err(BaselineError::InvalidByteToken);
    }
    if samples.iter().all(|sample| sample.tokens.len() < 2) {
        return Err(BaselineError::EmptyTargets);
    }
    Ok(())
}
