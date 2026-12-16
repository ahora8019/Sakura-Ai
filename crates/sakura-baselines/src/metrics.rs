use std::fmt;

/// Errors shared by baseline fitting and evaluation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BaselineError {
    EmptyTargets,
    InvalidByteToken,
    InvalidProbability,
    InvalidSmoothing,
    NoSmoothingCandidates,
}

impl fmt::Display for BaselineError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let message = match self {
            Self::EmptyTargets => "at least one next-byte target is required",
            Self::InvalidByteToken => "byte token IDs must be in 0..=255",
            Self::InvalidProbability => "predicted probabilities must be finite and in (0, 1]",
            Self::InvalidSmoothing => "smoothing alpha must be finite and greater than zero",
            Self::NoSmoothingCandidates => "at least one smoothing candidate is required",
        };
        formatter.write_str(message)
    }
}

impl std::error::Error for BaselineError {}

/// Aggregated next-byte metrics, weighted by the number of targets.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BaselineMetrics {
    pub target_bytes: usize,
    pub loss_nats_per_byte: f64,
    pub bits_per_byte: f64,
    pub perplexity: f64,
}

/// Evaluate one probability per next-byte target using natural-log cross entropy.
pub fn evaluate_probabilities(
    probabilities: impl IntoIterator<Item = f64>,
) -> Result<BaselineMetrics, BaselineError> {
    let mut count = 0usize;
    let mut negative_log_sum = 0.0;
    for probability in probabilities {
        if !probability.is_finite() || probability <= 0.0 || probability > 1.0 {
            return Err(BaselineError::InvalidProbability);
        }
        negative_log_sum -= probability.ln();
        count += 1;
    }
    if count == 0 {
        return Err(BaselineError::EmptyTargets);
    }
    let loss_nats_per_byte = negative_log_sum / count as f64;
    let perplexity = loss_nats_per_byte.exp();
    let metrics = BaselineMetrics {
        target_bytes: count,
        loss_nats_per_byte,
        bits_per_byte: loss_nats_per_byte / std::f64::consts::LN_2,
        perplexity,
    };
    if !metrics.loss_nats_per_byte.is_finite()
        || !metrics.bits_per_byte.is_finite()
        || !metrics.perplexity.is_finite()
    {
        return Err(BaselineError::InvalidProbability);
    }
    Ok(metrics)
}
