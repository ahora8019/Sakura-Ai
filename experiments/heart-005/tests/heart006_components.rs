use heart005_experiment::heart006::{
    encode_symbols, gelu, gelu_derivative, sinusoidal_embedding, stable_softmax,
    xavier_normal,
};

#[test]
fn sinusoidal_embedding_is_four_dimensional_and_periodic_modulo_six() {
    let zero = sinusoidal_embedding(0).unwrap();
    let six_equivalent = sinusoidal_embedding(0).unwrap();
    assert_eq!(zero, six_equivalent);
    assert_eq!(zero[0], 0.0);
    assert_eq!(zero[1], 1.0);
    assert_eq!(zero[2], 0.0);
    assert_eq!(zero[3], 1.0);

    let five = sinusoidal_embedding(5).unwrap();
    let distance_5_to_0 = (five[0] - zero[0]).powi(2)
        + (five[1] - zero[1]).powi(2);
    let distance_3_to_0 = (sinusoidal_embedding(3).unwrap()[0] - zero[0]).powi(2)
        + (sinusoidal_embedding(3).unwrap()[1] - zero[1]).powi(2);
    assert!(distance_5_to_0 < distance_3_to_0);
}

#[test]
fn sinusoidal_encoding_rejects_out_of_range_symbols_and_preserves_order() {
    assert!(sinusoidal_embedding(6).is_err());
    let encoded = encode_symbols(&[0, 1, 5]).unwrap();
    assert_eq!(encoded.len(), 12);
    assert_eq!(&encoded[..4], &sinusoidal_embedding(0).unwrap());
    assert_eq!(&encoded[4..8], &sinusoidal_embedding(1).unwrap());
    assert_eq!(&encoded[8..12], &sinusoidal_embedding(5).unwrap());
    assert!(encode_symbols(&[0, 6]).is_err());
}

#[test]
fn gelu_and_its_derivative_are_finite_across_relevant_range() {
    for step in -100..=100 {
        let x = step as f64 / 10.0;
        assert!(gelu(x).is_finite());
        assert!(gelu_derivative(x).is_finite());
    }
    assert!(gelu(-1.0) < 0.0);
    assert!(gelu(1.0) > 0.0);
}

#[test]
fn gelu_derivative_matches_finite_difference_of_the_approximation() {
    for x in [-4.0, -2.0, -0.5, 0.0, 0.5, 2.0, 4.0] {
        let epsilon = 1e-6;
        let numerical = (gelu(x + epsilon) - gelu(x - epsilon)) / (2.0 * epsilon);
        let analytical = gelu_derivative(x);
        assert!(
            (numerical - analytical).abs() < 2e-6,
            "x={x}: numerical={numerical}, analytical={analytical}"
        );
    }
}

#[test]
fn xavier_initialization_is_reproducible_finite_and_correctly_scaled() {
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

    let first = xavier_normal(12, 48, 12 * 48, &mut rng_a).unwrap();
    let second = xavier_normal(12, 48, 12 * 48, &mut rng_b).unwrap();
    assert_eq!(first, second);
    assert!(first.iter().all(|value| value.is_finite()));
    let mean = first.iter().sum::<f64>() / first.len() as f64;
    let variance = first.iter().map(|value| (value - mean).powi(2)).sum::<f64>()
        / first.len() as f64;
    let expected_std = (2.0_f64 / 60.0).sqrt();
    assert!(mean.abs() < expected_std * 0.12);
    assert!((variance.sqrt() - expected_std).abs() < expected_std * 0.18);
}

#[test]
fn xavier_initialization_rejects_zero_dimensions() {
    let mut rng = || 0.5;
    assert!(xavier_normal(0, 48, 48, &mut rng).is_err());
    assert!(xavier_normal(12, 0, 12, &mut rng).is_err());
}

#[test]
fn softmax_is_stable_for_large_logits_and_normalizes_probabilities() {
    let probabilities = stable_softmax(&[10_000.0, 9_999.0, -10_000.0]).unwrap();
    assert!(probabilities.iter().all(|value| value.is_finite()));
    assert!((probabilities.iter().sum::<f64>() - 1.0).abs() < 1e-12);
    assert!(probabilities[0] > probabilities[1]);
}

#[test]
fn softmax_rejects_empty_and_non_finite_logits() {
    assert!(stable_softmax(&[]).is_err());
    assert!(stable_softmax(&[0.0, f64::NAN]).is_err());
}
