use heart006_experiment::{
    encode_example, encode_symbols, gelu, gelu_derivative, sinusoidal_embedding, stable_softmax,
    xavier_normal, INPUT_FEATURES, PARAMETER_COUNT,
};

#[test]
fn sinusoidal_embedding_encodes_circular_distance() {
    let zero = sinusoidal_embedding(0).unwrap();
    assert_eq!(zero, [0.0, 1.0, 0.0, 1.0]);
    let five = sinusoidal_embedding(5).unwrap();
    let three = sinusoidal_embedding(3).unwrap();
    let distance = |a: [f64; 4], b: [f64; 4]| (a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2);
    assert!(distance(five, zero) < distance(three, zero));
}

#[test]
fn encoding_preserves_order_and_rejects_invalid_symbols() {
    let encoded = encode_symbols(&[0, 1, 5]).unwrap();
    assert_eq!(encoded.len(), 12);
    assert_eq!(&encoded[..4], &sinusoidal_embedding(0).unwrap());
    assert_eq!(&encoded[4..8], &sinusoidal_embedding(1).unwrap());
    assert_eq!(&encoded[8..], &sinusoidal_embedding(5).unwrap());
    assert!(sinusoidal_embedding(6).is_err());
    assert!(encode_symbols(&[0, 6]).is_err());
}

#[test]
fn full_input_preserves_pattern_identity_and_encodes_three_symbols() {
    let features = encode_example(2, [5, 0, 1]).unwrap();
    assert_eq!(INPUT_FEATURES, 15);
    assert_eq!(features.len(), 15);
    assert_eq!(&features[..3], &[0.0, 0.0, 1.0]);
    assert_eq!(&features[3..7], &sinusoidal_embedding(5).unwrap());
    assert_eq!(&features[7..11], &sinusoidal_embedding(0).unwrap());
    assert_eq!(&features[11..15], &sinusoidal_embedding(1).unwrap());
    assert!(encode_example(3, [0, 1, 2]).is_err());
    assert!(encode_example(0, [0, 1, 6]).is_err());
    assert_eq!(PARAMETER_COUNT, 1_062);
}

#[test]
fn gelu_and_derivative_are_finite_and_nonzero_on_negative_inputs() {
    for step in -100..=100 {
        let x = step as f64 / 10.0;
        assert!(gelu(x).is_finite());
        assert!(gelu_derivative(x).is_finite());
    }
    assert!(gelu(-1.0) < 0.0);
    assert!(gelu_derivative(-1.0).abs() > 1e-6);
    assert!(gelu_derivative(-0.5) > 0.0);
}

#[test]
fn gelu_derivative_matches_finite_difference() {
    for x in [-4.0, -2.0, -0.5, 0.0, 0.5, 2.0, 4.0] {
        let epsilon = 1e-6;
        let numerical = (gelu(x + epsilon) - gelu(x - epsilon)) / (2.0 * epsilon);
        assert!((numerical - gelu_derivative(x)).abs() < 2e-6, "x={x}");
    }
}

#[test]
fn xavier_normal_is_seed_reproducible_finite_and_correctly_scaled() {
    let mut state_a = 0x1234_5678_u64;
    let mut state_b = 0x1234_5678_u64;
    let mut rng_a = || {
        state_a = state_a.wrapping_mul(6364136223846793005).wrapping_add(1);
        ((state_a >> 11) as f64 + 0.5) / ((1u64 << 53) as f64)
    };
    let mut rng_b = || {
        state_b = state_b.wrapping_mul(6364136223846793005).wrapping_add(1);
        ((state_b >> 11) as f64 + 0.5) / ((1u64 << 53) as f64)
    };
    let first = xavier_normal(15, 48, 15 * 48, &mut rng_a).unwrap();
    let second = xavier_normal(15, 48, 15 * 48, &mut rng_b).unwrap();
    assert_eq!(first, second);
    assert!(first.iter().all(|value| value.is_finite()));
    let mean = first.iter().sum::<f64>() / first.len() as f64;
    let variance = first
        .iter()
        .map(|value| (value - mean).powi(2))
        .sum::<f64>()
        / first.len() as f64;
    let expected_std = (2.0_f64 / 63.0).sqrt();
    assert!(mean.abs() < expected_std * 0.12);
    assert!((variance.sqrt() - expected_std).abs() < expected_std * 0.18);
}

#[test]
fn xavier_rejects_invalid_dimensions_and_rng_values() {
    let mut rng = || 0.5;
    assert!(xavier_normal(0, 48, 48, &mut rng).is_err());
    assert!(xavier_normal(12, 0, 12, &mut rng).is_err());
    let mut invalid_rng = || f64::NAN;
    assert!(xavier_normal(12, 48, 4, &mut invalid_rng).is_err());
}

#[test]
fn softmax_is_stable_for_large_logits() {
    let probabilities = stable_softmax(&[10_000.0, 9_999.0, -10_000.0]).unwrap();
    assert!(probabilities.iter().all(|value| value.is_finite()));
    assert!((probabilities.iter().sum::<f64>() - 1.0).abs() < 1e-12);
    assert!(probabilities[0] > probabilities[1]);
}

#[test]
fn softmax_rejects_empty_or_non_finite_logits() {
    assert!(stable_softmax(&[]).is_err());
    assert!(stable_softmax(&[0.0, f64::INFINITY]).is_err());
}
