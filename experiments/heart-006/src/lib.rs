//! HEART-006 numerical primitives for modulo-6 multi-pattern learning.

use std::f64::consts::TAU;

pub const PATTERN_COUNT: usize = 3;
pub const SYMBOLS_PER_EXAMPLE: usize = 3;
pub const FEATURES_PER_SYMBOL: usize = 4;
pub const INPUT_FEATURES: usize = PATTERN_COUNT + SYMBOLS_PER_EXAMPLE * FEATURES_PER_SYMBOL;
pub const HIDDEN_UNITS: usize = 48;
pub const OUTPUT_CLASSES: usize = 6;
pub const PARAMETER_COUNT: usize =
    INPUT_FEATURES * HIDDEN_UNITS + HIDDEN_UNITS + HIDDEN_UNITS * OUTPUT_CLASSES + OUTPUT_CLASSES;

const GELU_A: f64 = 0.797_884_560_802_865_4;
const GELU_C: f64 = 0.044_715;
const GELU_TAIL: f64 = 10.0;

/// Encode one symbol in Z/6Z using two sinusoidal frequencies.
pub fn sinusoidal_embedding(symbol: u8) -> Result<[f64; 4], &'static str> {
    if symbol >= 6 {
        return Err("symbol must be in 0..=5");
    }
    let theta = TAU * f64::from(symbol) / 6.0;
    Ok([
        theta.sin(),
        theta.cos(),
        (2.0 * theta).sin(),
        (2.0 * theta).cos(),
    ])
}

/// Flatten symbol embeddings in input order.
pub fn encode_symbols(symbols: &[u8]) -> Result<Vec<f64>, &'static str> {
    let mut features = Vec::with_capacity(symbols.len().saturating_mul(4));
    for &symbol in symbols {
        features.extend_from_slice(&sinusoidal_embedding(symbol)?);
    }
    Ok(features)
}

/// Preserve the three-way pattern identity as one-hot, then encode x/y/z circularly.
pub fn encode_example(
    pattern: u8,
    symbols: [u8; 3],
) -> Result<[f64; INPUT_FEATURES], &'static str> {
    if usize::from(pattern) >= PATTERN_COUNT {
        return Err("pattern must be in 0..=2");
    }
    let mut features = [0.0; INPUT_FEATURES];
    features[usize::from(pattern)] = 1.0;
    for (index, symbol) in symbols.into_iter().enumerate() {
        let embedding = sinusoidal_embedding(symbol)?;
        let start = PATTERN_COUNT + index * FEATURES_PER_SYMBOL;
        features[start..start + FEATURES_PER_SYMBOL].copy_from_slice(&embedding);
    }
    Ok(features)
}

/// tanh approximation of GELU, with asymptotic branches for extreme finite inputs.
pub fn gelu(x: f64) -> f64 {
    if x.is_nan() {
        return f64::NAN;
    }
    if x >= GELU_TAIL {
        return x;
    }
    if x <= -GELU_TAIL {
        return 0.0;
    }
    let x2 = x * x;
    let u = GELU_A * (x + GELU_C * x * x2);
    0.5 * x * (1.0 + u.tanh())
}

/// Derivative of the exact tanh approximation implemented by gelu().
pub fn gelu_derivative(x: f64) -> f64 {
    if x.is_nan() {
        return f64::NAN;
    }
    if x >= GELU_TAIL {
        return 1.0;
    }
    if x <= -GELU_TAIL {
        return 0.0;
    }
    let x2 = x * x;
    let u = GELU_A * (x + GELU_C * x * x2);
    let tangent = u.tanh();
    let du_dx = GELU_A * (1.0 + 3.0 * GELU_C * x2);
    0.5 * (1.0 + tangent) + 0.5 * x * (1.0 - tangent * tangent) * du_dx
}

/// Xavier Normal initialization via Box-Muller. The caller supplies a seeded RNG
/// callback returning finite values in [0, 1), ensuring reproducible experiments.
pub fn xavier_normal(
    fan_in: usize,
    fan_out: usize,
    count: usize,
    uniform01: &mut impl FnMut() -> f64,
) -> Result<Vec<f64>, &'static str> {
    if fan_in == 0 || fan_out == 0 {
        return Err("fan_in and fan_out must be positive");
    }
    let denominator = fan_in
        .checked_add(fan_out)
        .ok_or("fan dimensions overflow")?;
    let std_dev = (2.0 / denominator as f64).sqrt();
    let mut weights = Vec::with_capacity(count);
    while weights.len() < count {
        let u1 = uniform01();
        let u2 = uniform01();
        if !u1.is_finite()
            || !u2.is_finite()
            || !(0.0..1.0).contains(&u1)
            || !(0.0..1.0).contains(&u2)
        {
            return Err("RNG must return finite values in [0, 1)");
        }
        let radius = (-2.0 * u1.max(f64::MIN_POSITIVE).ln()).sqrt();
        let angle = TAU * u2;
        let z0 = radius * angle.cos();
        let z1 = radius * angle.sin();
        let first = z0 * std_dev;
        let second = z1 * std_dev;
        if !first.is_finite() || !second.is_finite() {
            return Err("non-finite Xavier sample");
        }
        weights.push(first);
        if weights.len() < count {
            weights.push(second);
        }
    }
    Ok(weights)
}

/// Stable softmax using max-logit subtraction.
pub fn stable_softmax(logits: &[f64]) -> Result<Vec<f64>, &'static str> {
    if logits.is_empty() {
        return Err("logits cannot be empty");
    }
    if logits.iter().any(|value| !value.is_finite()) {
        return Err("logits must be finite");
    }
    let maximum = logits.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    let mut probabilities: Vec<f64> = logits.iter().map(|value| (value - maximum).exp()).collect();
    let normalizer: f64 = probabilities.iter().sum();
    if !normalizer.is_finite() || normalizer <= 0.0 {
        return Err("invalid softmax normalization");
    }
    for probability in &mut probabilities {
        *probability /= normalizer;
    }
    Ok(probabilities)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extreme_finite_values_follow_gelu_asymptotes() {
        assert_eq!(gelu(1.0e200), 1.0e200);
        assert_eq!(gelu(-1.0e200), 0.0);
        assert_eq!(gelu_derivative(1.0e200), 1.0);
        assert_eq!(gelu_derivative(-1.0e200), 0.0);
    }
}


#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum PatternId {
    ModularSum = 0,
    ModularProductOffset = 1,
    FoldedXor = 2,
}

impl PatternId {
    pub const ALL: [Self; 3] = [Self::ModularSum, Self::ModularProductOffset, Self::FoldedXor];
}

mod model;
pub use model::{
    generate_dataset, split_dataset, DatasetSplit, Example, Heart006Model, Metrics, ModelError,
    MAX_TRAINING_STEPS, BATCH_SIZE, LEARNING_RATE, WEIGHT_DECAY,
};
