use heart011_transformer::{DecoderConfig, DecoderModel, ModelError, BYTE_VOCAB_SIZE};

#[test]
fn model_is_deterministic_for_same_seed() {
    let a = DecoderModel::new(7, DecoderConfig::default()).unwrap();
    let b = DecoderModel::new(7, DecoderConfig::default()).unwrap();
    assert_eq!(
        a.forward(&[65, 66, 67]).unwrap(),
        b.forward(&[65, 66, 67]).unwrap()
    );
}

#[test]
fn output_has_one_256_logit_row_per_input_byte() {
    let model = DecoderModel::new(11, DecoderConfig::default()).unwrap();
    let logits = model.forward(&[0, 1, 255]).unwrap();
    assert_eq!(BYTE_VOCAB_SIZE, 256);
    assert_eq!(logits.len(), 3);
    assert!(logits.iter().all(|row| row.len() == BYTE_VOCAB_SIZE));
    assert!(logits.iter().flatten().all(|value| value.is_finite()));
}

#[test]
fn causal_mask_prevents_future_tokens_affecting_earlier_logits() {
    let model = DecoderModel::new(19, DecoderConfig::default()).unwrap();
    let left = model.forward(&[10, 20, 30, 40]).unwrap();
    let changed_future = model.forward(&[10, 20, 99, 88]).unwrap();
    assert_eq!(left[0], changed_future[0]);
    assert_eq!(left[1], changed_future[1]);
}

#[test]
fn rejects_empty_or_over_context_inputs() {
    let model = DecoderModel::new(23, DecoderConfig::default()).unwrap();
    assert_eq!(model.forward(&[]), Err(ModelError::EmptyInput));
    let too_long = vec![1; DecoderConfig::default().context_length + 1];
    assert_eq!(model.forward(&too_long), Err(ModelError::ContextTooLong));
}

#[test]
fn rejects_out_of_vocabulary_byte_ids() {
    let model = DecoderModel::new(29, DecoderConfig::default()).unwrap();
    assert_eq!(model.forward(&[256]), Err(ModelError::TokenOutOfRange));
}

#[test]
fn next_byte_targets_shift_the_sequence_by_one() {
    use heart011_transformer::next_byte_targets;

    assert_eq!(
        next_byte_targets(&[10, 20, 30, 40]).unwrap(),
        vec![20, 30, 40]
    );
}

#[test]
fn next_byte_targets_reject_sequences_shorter_than_two_bytes() {
    use heart011_transformer::next_byte_targets;

    assert_eq!(next_byte_targets(&[]), Err(ModelError::EmptyInput));
    assert_eq!(
        next_byte_targets(&[7]),
        Err(ModelError::InsufficientSequence)
    );
}

#[test]
fn cross_entropy_is_stable_for_large_finite_logits() {
    use heart011_transformer::next_byte_cross_entropy;

    let mut row = vec![-10_000.0; BYTE_VOCAB_SIZE];
    row[7] = 10_000.0;
    let loss = next_byte_cross_entropy(&[row], &[7]).unwrap();
    assert!(loss.is_finite());
    assert!(loss >= 0.0);
    assert!(loss < 1e-10);
}

#[test]
fn cross_entropy_matches_uniform_distribution() {
    use heart011_transformer::next_byte_cross_entropy;

    let logits = vec![vec![0.0; BYTE_VOCAB_SIZE]];
    let loss = next_byte_cross_entropy(&logits, &[19]).unwrap();
    assert!((loss - (BYTE_VOCAB_SIZE as f64).ln()).abs() < 1e-12);
}

#[test]
fn cross_entropy_rejects_empty_or_mismatched_batches() {
    use heart011_transformer::next_byte_cross_entropy;

    assert_eq!(
        next_byte_cross_entropy(&[], &[]),
        Err(ModelError::EmptyInput)
    );
    assert_eq!(
        next_byte_cross_entropy(&[vec![0.0; BYTE_VOCAB_SIZE]], &[1, 2]),
        Err(ModelError::ShapeMismatch)
    );
}

#[test]
fn cross_entropy_rejects_bad_rows_and_targets() {
    use heart011_transformer::next_byte_cross_entropy;

    assert_eq!(
        next_byte_cross_entropy(&[vec![0.0; BYTE_VOCAB_SIZE - 1]], &[1]),
        Err(ModelError::ShapeMismatch)
    );
    assert_eq!(
        next_byte_cross_entropy(&[vec![0.0; BYTE_VOCAB_SIZE]], &[256]),
        Err(ModelError::TargetOutOfRange)
    );
    let mut non_finite = vec![0.0; BYTE_VOCAB_SIZE];
    non_finite[3] = f64::NAN;
    assert_eq!(
        next_byte_cross_entropy(&[non_finite], &[3]),
        Err(ModelError::InvalidLogits)
    );
}

#[test]
fn softmax_gradient_matches_finite_differences() {
    use heart011_transformer::{next_byte_cross_entropy, softmax_cross_entropy_gradient};

    let mut logits = vec![0.0; BYTE_VOCAB_SIZE];
    logits[0] = -0.7;
    logits[5] = 1.2;
    logits[255] = 0.3;
    let target = 5;
    let gradient = softmax_cross_entropy_gradient(&logits, target).unwrap();
    let epsilon = 1e-5;

    for index in [0, 5, 17, 255] {
        let mut plus = logits.clone();
        plus[index] += epsilon;
        let mut minus = logits.clone();
        minus[index] -= epsilon;
        let loss_plus = next_byte_cross_entropy(&[plus], &[target]).unwrap();
        let loss_minus = next_byte_cross_entropy(&[minus], &[target]).unwrap();
        let numerical = (loss_plus - loss_minus) / (2.0 * epsilon);
        assert!(
            (gradient[index] - numerical).abs() < 1e-7,
            "gradient mismatch at {index}: analytic={}, numerical={numerical}",
            gradient[index]
        );
    }
}

#[test]
fn softmax_gradient_is_finite_and_sums_to_zero() {
    use heart011_transformer::softmax_cross_entropy_gradient;

    let logits = vec![10_000.0; BYTE_VOCAB_SIZE];
    let gradient = softmax_cross_entropy_gradient(&logits, 42).unwrap();
    assert!(gradient.iter().all(|value| value.is_finite()));
    assert!(gradient.iter().sum::<f64>().abs() < 1e-12);
}

#[test]
fn softmax_gradient_rejects_invalid_input() {
    use heart011_transformer::softmax_cross_entropy_gradient;

    assert_eq!(
        softmax_cross_entropy_gradient(&[0.0; 3], 0),
        Err(ModelError::ShapeMismatch)
    );
    let mut logits = vec![0.0; BYTE_VOCAB_SIZE];
    logits[9] = f64::INFINITY;
    assert_eq!(
        softmax_cross_entropy_gradient(&logits, 9),
        Err(ModelError::InvalidLogits)
    );
    assert_eq!(
        softmax_cross_entropy_gradient(&vec![0.0; BYTE_VOCAB_SIZE], 256),
        Err(ModelError::TargetOutOfRange)
    );
}

#[test]
fn layer_norm_backward_matches_finite_differences() {
    use heart011_transformer::layer_norm_backward;

    let input = vec![-1.2, 0.3, 2.1, 0.7, -0.4];
    let upstream = vec![0.2, -0.7, 1.1, 0.4, -0.3];
    let gradient = layer_norm_backward(&input, &upstream).unwrap();
    let epsilon = 1e-5;

    for index in 0..input.len() {
        let mut plus = input.clone();
        plus[index] += epsilon;
        let mut minus = input.clone();
        minus[index] -= epsilon;
        let loss_plus: f64 = heart011_transformer::layer_norm(&plus)
            .iter()
            .zip(&upstream)
            .map(|(value, grad)| value * grad)
            .sum();
        let loss_minus: f64 = heart011_transformer::layer_norm(&minus)
            .iter()
            .zip(&upstream)
            .map(|(value, grad)| value * grad)
            .sum();
        let numerical = (loss_plus - loss_minus) / (2.0 * epsilon);
        assert!(
            (gradient[index] - numerical).abs() < 1e-7,
            "LayerNorm gradient mismatch at {index}: analytic={}, numerical={numerical}",
            gradient[index]
        );
    }
}

#[test]
fn layer_norm_backward_is_finite_for_constant_input() {
    use heart011_transformer::layer_norm_backward;

    let gradient = layer_norm_backward(&[4.0, 4.0, 4.0], &[1.0, -2.0, 1.0]).unwrap();
    assert!(gradient.iter().all(|value| value.is_finite()));
}

#[test]
fn layer_norm_backward_rejects_invalid_shapes_and_values() {
    use heart011_transformer::layer_norm_backward;

    assert_eq!(layer_norm_backward(&[], &[]), Err(ModelError::EmptyInput));
    assert_eq!(
        layer_norm_backward(&[1.0, 2.0], &[1.0]),
        Err(ModelError::ShapeMismatch)
    );
    assert_eq!(
        layer_norm_backward(&[1.0, f64::NAN], &[1.0, 0.0]),
        Err(ModelError::InvalidLogits)
    );
    assert_eq!(
        layer_norm_backward(&[1.0, 2.0], &[1.0, f64::INFINITY]),
        Err(ModelError::InvalidLogits)
    );
}

#[test]
fn output_projection_backward_matches_finite_differences() {
    use heart011_transformer::linear_projection_backward;

    let input = vec![-0.4, 0.8, 1.3];
    let weights = vec![0.2, -0.5, 0.7, 0.1, -0.3, 0.9];
    let upstream = vec![0.6, -1.1];
    let gradients = linear_projection_backward(&input, &weights, &upstream, 2).unwrap();
    let epsilon = 1e-5;

    for index in 0..input.len() {
        let mut plus = input.clone();
        plus[index] += epsilon;
        let mut minus = input.clone();
        minus[index] -= epsilon;
        let loss_plus = projection_objective(&plus, &weights, &upstream, 2);
        let loss_minus = projection_objective(&minus, &weights, &upstream, 2);
        let numerical = (loss_plus - loss_minus) / (2.0 * epsilon);
        assert!((gradients.input[index] - numerical).abs() < 1e-8);
    }

    for index in 0..weights.len() {
        let mut plus = weights.clone();
        plus[index] += epsilon;
        let mut minus = weights.clone();
        minus[index] -= epsilon;
        let loss_plus = projection_objective(&input, &plus, &upstream, 2);
        let loss_minus = projection_objective(&input, &minus, &upstream, 2);
        let numerical = (loss_plus - loss_minus) / (2.0 * epsilon);
        assert!((gradients.weights[index] - numerical).abs() < 1e-8);
    }

    assert_eq!(gradients.bias, upstream);
}

#[test]
fn output_projection_backward_rejects_invalid_shapes_and_values() {
    use heart011_transformer::linear_projection_backward;

    assert_eq!(
        linear_projection_backward(&[], &[1.0], &[1.0], 1),
        Err(ModelError::EmptyInput)
    );
    assert_eq!(
        linear_projection_backward(&[1.0, 2.0], &[1.0], &[1.0], 1),
        Err(ModelError::ShapeMismatch)
    );
    assert_eq!(
        linear_projection_backward(&[1.0], &[1.0], &[1.0], 0),
        Err(ModelError::InvalidConfiguration)
    );
    assert_eq!(
        linear_projection_backward(&[f64::NAN], &[1.0], &[1.0], 1),
        Err(ModelError::InvalidLogits)
    );
}

#[test]
fn output_head_backward_matches_finite_differences() {
    use heart011_transformer::output_head_backward;

    let hidden = vec![vec![-0.4, 0.8], vec![1.3, -0.2]];
    let weights = vec![0.2, -0.5, 0.7, 0.1, -0.3, 0.9];
    let upstream = vec![vec![0.6, -1.1, 0.4], vec![-0.2, 0.3, 0.8]];
    let gradients = output_head_backward(&hidden, &weights, &upstream, 3).unwrap();
    let epsilon = 1e-5;

    for row in 0..hidden.len() {
        for column in 0..hidden[row].len() {
            let mut plus = hidden.clone();
            plus[row][column] += epsilon;
            let mut minus = hidden.clone();
            minus[row][column] -= epsilon;
            let numerical = (output_head_objective(&plus, &weights, &upstream, 3)
                - output_head_objective(&minus, &weights, &upstream, 3))
                / (2.0 * epsilon);
            assert!(
                (gradients.hidden_states[row][column] - numerical).abs() < 1e-7,
                "hidden gradient mismatch at ({row}, {column})"
            );
        }
    }

    for index in 0..weights.len() {
        let mut plus = weights.clone();
        plus[index] += epsilon;
        let mut minus = weights.clone();
        minus[index] -= epsilon;
        let numerical = (output_head_objective(&hidden, &plus, &upstream, 3)
            - output_head_objective(&hidden, &minus, &upstream, 3))
            / (2.0 * epsilon);
        assert!(
            (gradients.output_weights[index] - numerical).abs() < 1e-7,
            "output weight gradient mismatch at {index}"
        );
    }

    for index in 0..3 {
        let mut plus = vec![0.0; 3];
        plus[index] += epsilon;
        let mut minus = vec![0.0; 3];
        minus[index] -= epsilon;
        let numerical = (output_head_objective_with_bias(&hidden, &weights, &upstream, &plus, 3)
            - output_head_objective_with_bias(&hidden, &weights, &upstream, &minus, 3))
            / (2.0 * epsilon);
        assert!((gradients.output_bias[index] - numerical).abs() < 1e-7);
    }
}

#[test]
fn output_head_backward_rejects_invalid_shapes_and_values() {
    use heart011_transformer::output_head_backward;

    assert_eq!(
        output_head_backward(&[], &[1.0], &[vec![1.0]], 1),
        Err(ModelError::EmptyInput)
    );
    assert_eq!(
        output_head_backward(&[vec![1.0, 2.0]], &[1.0], &[vec![1.0]], 1),
        Err(ModelError::ShapeMismatch)
    );
    assert_eq!(
        output_head_backward(&[vec![1.0, 2.0]], &[1.0, 2.0], &[vec![1.0]], 0),
        Err(ModelError::InvalidConfiguration)
    );
    assert_eq!(
        output_head_backward(&[vec![f64::NAN, 1.0]], &[1.0, 2.0], &[vec![1.0]], 1),
        Err(ModelError::InvalidLogits)
    );
}

fn output_head_objective(
    hidden: &[Vec<f64>],
    weights: &[f64],
    upstream: &[Vec<f64>],
    output_size: usize,
) -> f64 {
    output_head_objective_with_bias(
        hidden,
        weights,
        upstream,
        &vec![0.0; output_size],
        output_size,
    )
}

fn output_head_objective_with_bias(
    hidden: &[Vec<f64>],
    weights: &[f64],
    upstream: &[Vec<f64>],
    bias: &[f64],
    output_size: usize,
) -> f64 {
    hidden
        .iter()
        .zip(upstream)
        .map(|(row, grad)| {
            let normalized = heart011_transformer::layer_norm(row);
            (0..output_size)
                .map(|column| {
                    let value: f64 = normalized
                        .iter()
                        .enumerate()
                        .map(|(index, item)| item * weights[index * output_size + column])
                        .sum::<f64>()
                        + bias[column];
                    value * grad[column]
                })
                .sum::<f64>()
        })
        .sum()
}

#[test]
fn feed_forward_backward_matches_finite_differences() {
    use heart011_transformer::{feed_forward_backward, FeedForwardConfig};

    let inputs = vec![vec![-0.4, 0.8, 1.3], vec![0.2, -0.7, 0.9]];
    let w1 = vec![0.2, -0.5, 0.7, 0.1, -0.3, 0.9];
    let b1 = vec![0.05, -0.08];
    let w2 = vec![0.4, -0.2, 0.3, -0.6, 0.7, 0.1];
    let b2 = vec![0.02, -0.04, 0.06];
    let upstream = vec![vec![0.6, -1.1, 0.4], vec![-0.2, 0.3, 0.8]];
    let gradients = feed_forward_backward(
        &inputs,
        &w1,
        &b1,
        &w2,
        &b2,
        &upstream,
        FeedForwardConfig {
            hidden_size: 3,
            ffn_size: 2,
        },
    )
    .unwrap();
    let epsilon = 1e-5;

    for row in 0..inputs.len() {
        for column in 0..3 {
            let mut plus = inputs.clone();
            plus[row][column] += epsilon;
            let mut minus = inputs.clone();
            minus[row][column] -= epsilon;
            let numerical = (feed_forward_objective(&plus, &w1, &b1, &w2, &b2, &upstream)
                - feed_forward_objective(&minus, &w1, &b1, &w2, &b2, &upstream))
                / (2.0 * epsilon);
            assert!((gradients.inputs[row][column] - numerical).abs() < 2e-6);
        }
    }

    for (parameters, analytic, parameter_kind) in [
        (&w1, &gradients.w1, "w1"),
        (&b1, &gradients.b1, "b1"),
        (&w2, &gradients.w2, "w2"),
        (&b2, &gradients.b2, "b2"),
    ] {
        for index in 0..parameters.len() {
            let mut plus_w1 = w1.clone();
            let mut minus_w1 = w1.clone();
            let mut plus_b1 = b1.clone();
            let mut minus_b1 = b1.clone();
            let mut plus_w2 = w2.clone();
            let mut minus_w2 = w2.clone();
            let mut plus_b2 = b2.clone();
            let mut minus_b2 = b2.clone();
            match parameter_kind {
                "w1" => {
                    plus_w1[index] += epsilon;
                    minus_w1[index] -= epsilon;
                }
                "b1" => {
                    plus_b1[index] += epsilon;
                    minus_b1[index] -= epsilon;
                }
                "w2" => {
                    plus_w2[index] += epsilon;
                    minus_w2[index] -= epsilon;
                }
                "b2" => {
                    plus_b2[index] += epsilon;
                    minus_b2[index] -= epsilon;
                }
                _ => unreachable!(),
            }
            let loss_plus = feed_forward_objective(
                &inputs, &plus_w1, &plus_b1, &plus_w2, &plus_b2, &upstream, 3, 2,
            );
            let loss_minus = feed_forward_objective(
                &inputs, &minus_w1, &minus_b1, &minus_w2, &minus_b2, &upstream, 3, 2,
            );
            let numerical = (loss_plus - loss_minus) / (2.0 * epsilon);
            assert!(
                (analytic[index] - numerical).abs() < 2e-6,
                "{parameter_kind} gradient mismatch at {index}: analytic={}, numerical={numerical}",
                analytic[index]
            );
        }
    }
}

#[test]
fn feed_forward_backward_rejects_invalid_shapes_and_values() {
    use heart011_transformer::{feed_forward_backward, FeedForwardConfig};

    assert_eq!(
        feed_forward_backward(
            &[],
            &[1.0],
            &[0.0],
            &[1.0],
            &[0.0],
            &[vec![1.0]],
            FeedForwardConfig {
                hidden_size: 1,
                ffn_size: 1
            }
        ),
        Err(ModelError::EmptyInput)
    );
    assert_eq!(
        feed_forward_backward(
            &[vec![1.0, 2.0]],
            &[1.0],
            &[0.0],
            &[1.0, 2.0],
            &[0.0, 0.0],
            &[vec![1.0, 1.0]],
            FeedForwardConfig {
                hidden_size: 2,
                ffn_size: 1
            }
        ),
        Err(ModelError::ShapeMismatch)
    );
    assert_eq!(
        feed_forward_backward(
            &[vec![f64::NAN]],
            &[1.0],
            &[0.0],
            &[1.0],
            &[0.0],
            &[vec![1.0]],
            FeedForwardConfig {
                hidden_size: 1,
                ffn_size: 1
            }
        ),
        Err(ModelError::InvalidLogits)
    );
}

fn feed_forward_objective(
    inputs: &[Vec<f64>],
    w1: &[f64],
    b1: &[f64],
    w2: &[f64],
    b2: &[f64],
    upstream: &[Vec<f64>],
) -> f64 {
    let hidden_size = inputs[0].len();
    let ffn_size = b1.len();
    inputs
        .iter()
        .zip(upstream)
        .map(|(input, grad)| {
            let normalized = heart011_transformer::layer_norm(input);
            let activated: Vec<f64> = (0..ffn_size)
                .map(|j| {
                    let value = b1[j]
                        + (0..hidden_size)
                            .map(|i| normalized[i] * w1[i * ffn_size + j])
                            .sum::<f64>();
                    let scaled = 0.797_884_560_8 * (value + 0.044_715 * value.powi(3));
                    0.5 * value * (1.0 + scaled.tanh())
                })
                .collect();
            (0..hidden_size)
                .map(|d| {
                    let residual = input[d]
                        + b2[d]
                        + (0..ffn_size)
                            .map(|j| activated[j] * w2[j * hidden_size + d])
                            .sum::<f64>();
                    residual * grad[d]
                })
                .sum::<f64>()
        })
        .sum()
}

fn projection_objective(
    input: &[f64],
    weights: &[f64],
    upstream: &[f64],
    output_size: usize,
) -> f64 {
    let output: Vec<f64> = (0..output_size)
        .map(|column| {
            input
                .iter()
                .enumerate()
                .map(|(row, value)| value * weights[row * output_size + column])
                .sum()
        })
        .collect();
    output
        .iter()
        .zip(upstream)
        .map(|(value, grad)| value * grad)
        .sum()
}
