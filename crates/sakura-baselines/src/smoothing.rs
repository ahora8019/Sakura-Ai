use crate::bigram::BigramBaseline;
use crate::metrics::{BaselineError, BaselineMetrics};
use crate::unigram::UnigramBaseline;
use sakura_data::data::TrainingSample;

/// Which statistical model receives additive smoothing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BaselineKind {
    Unigram,
    Bigram,
}

/// Validation-selected smoothing value and its validation metrics.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SmoothingSelection {
    pub alpha: f64,
    pub validation: BaselineMetrics,
}

/// Select alpha by validation cross entropy. Ties are resolved by choosing the
/// numerically smaller alpha; Test samples are deliberately not accepted here.
pub fn select_smoothing(
    train: &[TrainingSample],
    validation: &[TrainingSample],
    kind: BaselineKind,
    candidates: &[f64],
) -> Result<SmoothingSelection, BaselineError> {
    if candidates.is_empty() {
        return Err(BaselineError::NoSmoothingCandidates);
    }
    let mut alphas = candidates.to_vec();
    if alphas\n        .iter()\n        .any(|alpha| !alpha.is_finite() || *alpha <= 0.0)\n    {
        return Err(BaselineError::InvalidSmoothing);
    }
    alphas.sort_by(f64::total_cmp);
    alphas.dedup_by(|left, right| left.to_bits() == right.to_bits());

    let mut best: Option<SmoothingSelection> = None;
    for alpha in alphas {
        let validation_metrics = match kind {
            BaselineKind::Unigram => UnigramBaseline::fit(train, alpha)?.evaluate(validation)?,
            BaselineKind::Bigram => BigramBaseline::fit(train, alpha)?.evaluate(validation)?,
        };
        let candidate = SmoothingSelection {\n            alpha,\n            validation: validation_metrics,\n        };
        let replace = best.is_none_or(|current| {
            candidate.validation.loss_nats_per_byte < current.validation.loss_nats_per_byte
                || (candidate.validation.loss_nats_per_byte
                    == current.validation.loss_nats_per_byte
                    && candidate.alpha < current.alpha)
        });
        if replace {
            best = Some(candidate);
        }
    }
    best.ok_or(BaselineError::NoSmoothingCandidates)
}
