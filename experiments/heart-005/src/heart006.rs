//! HEART-006 numerical components: circular input features and stable MLP primitives.

use std::f64::consts::TAU;

const GELU_A: f64 = 0.797_884_560_802_865_4;
const GELU_C: f64 = 0.044_715;
const GELU_TAIL: f64 = 10.0;

/// Encode one modulo-6 symbol as two circular frequencies.
pub fn sinusoidal_embedding(symbol: u8) -> Result<[f64; 4], &'static str> {
    if symbol >= 6 { return Err("symbol must be in 0..=5"); }
    let theta = TAU * f64::from(symbol) / 6.0;
    Ok([theta.sin(), theta.cos(), (2.0 * theta).sin(), (2.0 * theta).cos()])
}

/// Flatten a sequence while preserving symbol order.
pub fn encode_symbols(symbols: &[u8]) -> Result<Vec<f64>, &'static str> {
    let mut features = Vec::with_capacity(symbols.len().saturating_mul(4));
    for &symbol in symbols { features.extend_from_slice(&sinusoidal_embedding(symbol)?); }
    Ok(features)
}

/// tanh-approximate GELU with stable asymptotic handling for large magnitudes.
pub fn gelu(x: f64) -> f64 {
    if x.is_nan() { return f64::NAN; }
    if x >= GELU_TAIL { return x; }
    if x <= -GELU_TAIL { return 0.0; }
    let x2 = x * x;
    let u = GELU_A * (x + GELU_C * x * x2);
    0.5 * x * (1.0 + u.tanh())
}

/// Derivative of the same tanh approximation used by gelu.
pub fn gelu_derivative(x: f64) -> f64 {
    if x.is_nan() { return f64::NAN; }
    if x >= GELU_TAIL { return 1.0; }
    if x <= -GELU_TAIL { return 0.0; }
    let x2 = x * x;
    let u = GELU_A * (x + GELU_C * x * x2);
    let tangent = u.tanh();
    let du_dx = GELU_A * (1.0 + 3.0 * GELU_C * x2);
    0.5 * (1.0 + tangent) + 0.5 * x * (1.0 - tangent * tangent) * du_dx
}

/// Xavier Normal initialization using Box-Muller over a caller-provided RNG.
/// The callback must return finite values in [0, 1). The caller owns the RNG.
pub fn xavier_normal(
    fan_in: usize,
    fan_out: usize,
    count: usize,
    uniform01: &mut impl FnMut() -> f64,
) -> Result<Vec<f64>, &'static str> {
    if fan_in == 0 || fan_out == 0 { return Err("fan_in and fan_out must be positive"); }
    let denominator = fan_in.checked_add(fan_out).ok_or("fan dimensions overflow")?;
    let std_dev = (2.0 / denominator as f64).sqrt();
    let mut weights = Vec::with_capacity(count);

    while weights.len() < count {
        let raw_u1 = uniform01();
        let raw_u2 = uniform01();
        if !raw_u1.is_finite() || !raw_u2.is_finite()
            || !(0.0..1.0).contains(&raw_u1) || !(0.0..1.0).contains(&raw_u2) {
            return Err("RNG must return finite values in [0, 1)");
        }
        let u1 = raw_u1.max(f64::MIN_POSITIVE);
        let radius = (-2.0 * u1.ln()).sqrt();
        let angle = TAU * raw_u2;
        let first = radius * angle.cos() * std_dev;
        let second = radius * angle.sin() * std_dev;
        if !first.is_finite() || !second.is_finite() { return Err("non-finite Xavier sample"); }
        weights.push(first);
        if weights.len() < count { weights.push(second); }
    }
    Ok(weights)
}

/// Stable softmax: subtract max(logits) before exponentiation.
pub fn stable_softmax(logits: &[f64]) -> Result<Vec<f64>, &'static str> {
    if logits.is_empty() { return Err("logits cannot be empty"); }
    if logits.iter().any(|value| !value.is_finite()) { return Err("logits must be finite"); }
    let maximum = logits.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    let mut probabilities: Vec<f64> = logits.iter().map(|value| (value - maximum).exp()).collect();
    let normalizer: f64 = probabilities.iter().sum();
    if !normalizer.is_finite() || normalizer <= 0.0 {
        return Err("invalid softmax normalization");
    }
    for probability in &mut probabilities { *probability /= normalizer; }
    Ok(probabilities)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn large_finite_inputs_use_gelu_asymptotes_without_nan() {
        assert_eq!(gelu(1.0e200), 1.0e200);
        assert_eq!(gelu(-1.0e200), 0.0);
        assert_eq!(gelu_derivative(1.0e200), 1.0);
        assert_eq!(gelu_derivative(-1.0e200), 0.0);
    }
}
