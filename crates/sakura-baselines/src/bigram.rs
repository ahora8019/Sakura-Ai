use crate::metrics::{evaluate_probabilities, BaselineError, BaselineMetrics};
use crate::{transitions, validate_samples};
use sakura_data::data::TrainingSample;

/// Additively-smoothed conditional byte model, fitted exclusively from Train transitions.
#[derive(Debug, Clone)]
pub struct BigramBaseline {
    counts: Box<[[u64; 256]; 256]>,
    context_counts: [u64; 256],
    alpha: f64,
}

impl BigramBaseline {
    pub fn fit(train: &[TrainingSample], alpha: f64) -> Result<Self, BaselineError> {
        validate_samples(train)?;
        if !alpha.is_finite() || alpha <= 0.0 {
            return Err(BaselineError::InvalidSmoothing);
        }
        let mut counts = Box::new([[0_u64; 256]; 256]);
        let mut context_counts = [0_u64; 256];
        for (context, target) in transitions(train) {
            counts[context as usize][target as usize] += 1;
            context_counts[context as usize] += 1;
        }
        Ok(Self {
            counts,
            context_counts,
            alpha,
        })
    }

    pub fn probability(&self, context: u8, target: u8) -> f64 {
        (self.counts[context as usize][target as usize] as f64 + self.alpha)
            / (self.context_counts[context as usize] as f64 + self.alpha * 256.0)
    }

    pub fn probabilities_for_context(&self, context: u8) -> [f64; 256] {
        std::array::from_fn(|index| self.probability(context, index as u8))
    }

    pub fn evaluate(&self, samples: &[TrainingSample]) -> Result<BaselineMetrics, BaselineError> {
        validate_samples(samples)?;
        evaluate_probabilities(
            transitions(samples).map(|(context, target)| self.probability(context, target)),
        )
    }

    pub fn counts(&self) -> &[[u64; 256]; 256] {
        &self.counts
    }

    pub fn alpha(&self) -> f64 {
        self.alpha
    }
}
