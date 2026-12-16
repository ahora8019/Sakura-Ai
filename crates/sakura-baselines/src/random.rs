use crate::metrics::{evaluate_probabilities, BaselineError, BaselineMetrics};
use crate::validate_samples;
use sakura_data::data::TrainingSample;

/// Uniform byte predictor. It has no fitted state and always assigns 1/256.
#[derive(Debug, Clone, Copy, Default)]
pub struct RandomBaseline;

impl RandomBaseline {
    pub const fn probability(&self, _context: u8, _target: u8) -> f64 {
        1.0 / 256.0
    }

    pub fn evaluate(&self, samples: &[TrainingSample]) -> Result<BaselineMetrics, BaselineError> {
        validate_samples(samples)?;
        evaluate_probabilities(
            samples
                .iter()
                .flat_map(|sample| sample.tokens.iter().skip(1))
                .map(|_| 1.0 / 256.0),
        )
    }
}
