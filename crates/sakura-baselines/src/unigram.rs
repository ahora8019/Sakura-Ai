use crate::metrics::{evaluate_probabilities, BaselineError, BaselineMetrics};
use crate::{targets, validate_samples};
use sakura_data::data::TrainingSample;

/// Additively-smoothed byte-frequency model, fitted exclusively from Train samples.
#[derive(Debug, Clone)]
pub struct UnigramBaseline {
    counts: [u64; 256],
    total: u64,
    alpha: f64,
}

impl UnigramBaseline {
    pub fn fit(train: &[TrainingSample], alpha: f64) -> Result<Self, BaselineError> {
        validate_samples(train)?;
        if !alpha.is_finite() || alpha <= 0.0 {
            return Err(BaselineError::InvalidSmoothing);
        }
        let mut counts = [0_u64; 256];
        let mut total = 0_u64;
        for byte in targets(train) {
            counts[byte as usize] += 1;
            total += 1;
        }
        Ok(Self {\n            counts,\n            total,\n            alpha,\n        })
    }

    pub fn probability(&self, target: u8) -> f64 {
        (self.counts[target as usize] as f64 + self.alpha)
            / (self.total as f64 + self.alpha * 256.0)
    }

    pub fn probabilities(&self) -> [f64; 256] {
        std::array::from_fn(|index| self.probability(index as u8))
    }

    pub fn evaluate(&self, samples: &[TrainingSample]) -> Result<BaselineMetrics, BaselineError> {
        validate_samples(samples)?;
        evaluate_probabilities(targets(samples).map(|byte| self.probability(byte)))
    }

    pub fn counts(&self) -> &[u64; 256] {
        &self.counts
    }

    pub fn alpha(&self) -> f64 {
        self.alpha
    }
}
