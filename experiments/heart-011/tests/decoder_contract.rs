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
            let loss_plus =
                feed_forward_objective(&inputs, &plus_w1, &plus_b1, &plus_w2, &plus_b2, &upstream);
            let loss_minus = feed_forward_objective(
                &inputs, &minus_w1, &minus_b1, &minus_w2, &minus_b2, &upstream,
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

#[test]
fn causal_attention_backward_matches_finite_differences() {
    use heart011_transformer::{
        causal_attention_backward, causal_attention_forward, AttentionConfig, AttentionParameters,
    };

    let inputs = vec![
        vec![0.2, -0.4, 0.7, 1.1],
        vec![-0.3, 0.9, 0.1, -0.8],
        vec![1.0, 0.5, -0.6, 0.2],
    ];
    let wq = vec![
        0.2, -0.1, 0.3, 0.4, -0.5, 0.6, 0.1, -0.2, 0.7, 0.2, -0.3, 0.5, 0.4, -0.6, 0.8, -0.1,
    ];
    let wk = vec![
        -0.2, 0.3, 0.1, -0.4, 0.6, 0.2, -0.5, 0.7, 0.1, -0.3, 0.8, 0.2, -0.4, 0.5, 0.3, 0.6,
    ];
    let wv = vec![
        0.5, 0.1, -0.2, 0.3, -0.4, 0.7, 0.2, -0.1, 0.6, -0.5, 0.4, 0.2, 0.3, 0.8, -0.6, 0.1,
    ];
    let wo = vec![
        0.1, 0.2, -0.3, 0.4, -0.5, 0.6, 0.7, -0.2, 0.3, -0.4, 0.5, 0.1, -0.6, 0.2, 0.8, -0.1,
    ];
    let upstream = vec![
        vec![0.6, -0.2, 0.4, 0.1],
        vec![-0.3, 0.7, 0.2, -0.5],
        vec![0.8, 0.1, -0.4, 0.3],
    ];
    let config = AttentionConfig {
        hidden_size: 4,
        heads: 2,
    };
    let parameters = AttentionParameters {
        wq: &wq,
        wk: &wk,
        wv: &wv,
        wo: &wo,
    };
    let gradients = causal_attention_backward(&inputs, parameters, &upstream, config).unwrap();
    let epsilon = 1e-5;

    for row in 0..inputs.len() {
        for column in 0..4 {
            let mut plus = inputs.clone();
            plus[row][column] += epsilon;
            let mut minus = inputs.clone();
            minus[row][column] -= epsilon;
            let numerical = (attention_objective(&plus, &wq, &wk, &wv, &wo, &upstream, config)
                - attention_objective(&minus, &wq, &wk, &wv, &wo, &upstream, config))
                / (2.0 * epsilon);
            assert!(
                (gradients.inputs[row][column] - numerical).abs() < 3e-6,
                "input gradient mismatch at ({row}, {column}): analytic={}, numerical={numerical}",
                gradients.inputs[row][column]
            );
        }
    }

    for (parameters, analytic, kind) in [
        (&wq, &gradients.wq, "wq"),
        (&wk, &gradients.wk, "wk"),
        (&wv, &gradients.wv, "wv"),
        (&wo, &gradients.wo, "wo"),
    ] {
        for index in 0..parameters.len() {
            let mut q = wq.clone();
            let mut k = wk.clone();
            let mut v = wv.clone();
            let mut o = wo.clone();
            let mut q_minus = wq.clone();
            let mut k_minus = wk.clone();
            let mut v_minus = wv.clone();
            let mut o_minus = wo.clone();
            match kind {
                "wq" => {
                    q[index] += epsilon;
                    q_minus[index] -= epsilon;
                }
                "wk" => {
                    k[index] += epsilon;
                    k_minus[index] -= epsilon;
                }
                "wv" => {
                    v[index] += epsilon;
                    v_minus[index] -= epsilon;
                }
                "wo" => {
                    o[index] += epsilon;
                    o_minus[index] -= epsilon;
                }
                _ => unreachable!(),
            }
            let loss_plus = attention_objective(&inputs, &q, &k, &v, &o, &upstream, config);
            let loss_minus = attention_objective(
                &inputs, &q_minus, &k_minus, &v_minus, &o_minus, &upstream, config,
            );
            let numerical = (loss_plus - loss_minus) / (2.0 * epsilon);
            assert!(
                (analytic[index] - numerical).abs() < 3e-6,
                "{kind} mismatch at {index}"
            );
        }
    }

    // Future rows cannot contribute to gradients of earlier query positions.
    let mut changed_future_upstream = upstream.clone();
    changed_future_upstream[2] = vec![0.0; 4];
    let future_removed =
        causal_attention_backward(&inputs, parameters, &changed_future_upstream, config).unwrap();
    assert!(gradients.inputs[0].iter().all(|value| value.is_finite()));
    assert!(future_removed.inputs[0]
        .iter()
        .all(|value| value.is_finite()));
    // With no loss attached to the final query, its input cannot receive
    // gradients as a future key/value from earlier causal queries.
    assert!(future_removed.inputs[2]
        .iter()
        .all(|value| value.abs() < 1e-12));

    let original_normalized: Vec<Vec<f64>> = inputs
        .iter()
        .map(|row| heart011_transformer::layer_norm(row))
        .collect();
    let mut changed_inputs = inputs.clone();
    changed_inputs[2] = vec![-3.0, 2.0, 1.0, -4.0];
    let changed_normalized: Vec<Vec<f64>> = changed_inputs
        .iter()
        .map(|row| heart011_transformer::layer_norm(row))
        .collect();
    let original_output =
        causal_attention_forward(&original_normalized, parameters, config).unwrap();
    let changed_output = causal_attention_forward(&changed_normalized, parameters, config).unwrap();
    assert_eq!(original_output[0], changed_output[0]);
    assert_eq!(original_output[1], changed_output[1]);
}

#[test]
fn causal_attention_rejects_invalid_shapes_and_non_finite_values() {
    use heart011_transformer::{causal_attention_backward, AttentionConfig, AttentionParameters};

    let weights = vec![1.0; 16];
    let parameters = AttentionParameters {
        wq: &weights,
        wk: &weights,
        wv: &weights,
        wo: &weights,
    };
    let config = AttentionConfig {
        hidden_size: 4,
        heads: 2,
    };
    assert_eq!(
        causal_attention_backward(&[], parameters, &[vec![1.0; 4]], config),
        Err(ModelError::EmptyInput)
    );
    assert_eq!(
        causal_attention_backward(&[vec![1.0; 4]], parameters, &[vec![1.0; 3]], config),
        Err(ModelError::ShapeMismatch)
    );
    assert_eq!(
        causal_attention_backward(&[vec![f64::NAN; 4]], parameters, &[vec![1.0; 4]], config),
        Err(ModelError::InvalidLogits)
    );
    assert_eq!(
        causal_attention_backward(
            &[vec![1.0; 4]],
            parameters,
            &[vec![1.0; 4]],
            AttentionConfig {
                hidden_size: 4,
                heads: 3
            }
        ),
        Err(ModelError::InvalidConfiguration)
    );
}

#[test]
fn embedding_backward_accumulates_repeated_tokens_and_positions() {
    use heart011_transformer::{embedding_backward, EmbeddingConfig};

    let tokens = [2, 1, 2];
    let upstream = vec![vec![1.0, 2.0], vec![3.0, 4.0], vec![5.0, 6.0]];
    let gradients = embedding_backward(
        &tokens,
        &upstream,
        EmbeddingConfig {
            vocab_size: 4,
            hidden_size: 2,
            context_length: 5,
        },
    )
    .unwrap();
    assert_eq!(gradients.token_embeddings[4..6], [6.0, 8.0]);
    assert_eq!(gradients.token_embeddings[2..4], [3.0, 4.0]);
    assert_eq!(
        gradients.position_embeddings[0..6],
        [1.0, 2.0, 3.0, 4.0, 5.0, 6.0]
    );
    assert!(gradients
        .token_embeddings
        .iter()
        .skip(6)
        .all(|value| *value == 0.0));
}

#[test]
fn embedding_backward_rejects_invalid_shapes_and_ids() {
    use heart011_transformer::{embedding_backward, EmbeddingConfig};

    let config = EmbeddingConfig {
        vocab_size: 4,
        hidden_size: 2,
        context_length: 3,
    };
    assert_eq!(
        embedding_backward(&[], &[], config),
        Err(ModelError::EmptyInput)
    );
    assert_eq!(
        embedding_backward(&[1], &[vec![1.0]], config),
        Err(ModelError::ShapeMismatch)
    );
    assert_eq!(
        embedding_backward(&[4], &[vec![1.0, 2.0]], config),
        Err(ModelError::TokenOutOfRange)
    );
    assert_eq!(
        embedding_backward(&[1], &[vec![f64::INFINITY, 0.0]], config),
        Err(ModelError::InvalidLogits)
    );
}

#[test]
fn adamw_updates_parameters_deterministically_and_rejects_invalid_input() {
    use heart011_transformer::{AdamConfig, AdamState};

    let config = AdamConfig::default();
    let mut first = vec![1.0, -2.0];
    let mut second = first.clone();
    let gradients = vec![0.5, -0.25];
    let mut state_a = AdamState::new(2);
    let mut state_b = AdamState::new(2);
    state_a.update(&mut first, &gradients, config).unwrap();
    state_b.update(&mut second, &gradients, config).unwrap();
    assert_eq!(first, second);
    assert_eq!(state_a, state_b);
    assert_ne!(first, vec![1.0, -2.0]);

    assert_eq!(
        state_a.update(&mut first, &[1.0], config),
        Err(ModelError::ShapeMismatch)
    );
    assert_eq!(
        state_a.update(&mut first, &[f64::NAN, 0.0], config),
        Err(ModelError::InvalidLogits)
    );
}

fn attention_objective(
    inputs: &[Vec<f64>],
    wq: &[f64],
    wk: &[f64],
    wv: &[f64],
    wo: &[f64],
    upstream: &[Vec<f64>],
    config: heart011_transformer::AttentionConfig,
) -> f64 {
    let normalized: Vec<Vec<f64>> = inputs
        .iter()
        .map(|row| heart011_transformer::layer_norm(row))
        .collect();
    let output = heart011_transformer::causal_attention_forward(
        &normalized,
        heart011_transformer::AttentionParameters { wq, wk, wv, wo },
        config,
    )
    .unwrap();
    output
        .iter()
        .zip(inputs)
        .zip(upstream)
        .map(|((row, residual), grad)| {
            row.iter()
                .zip(grad)
                .zip(residual)
                .map(|((value, gradient), input)| (value + input) * gradient)
                .sum::<f64>()
        })
        .sum()
}

#[test]
fn decoder_trainer_reduces_loss_on_a_tiny_repeated_byte_corpus() {
    use heart011_transformer::{AdamConfig, DecoderModel, DecoderTrainer};

    let mut model = DecoderModel::new(123, DecoderConfig { context_length: 8 }).unwrap();
    let mut trainer = DecoderTrainer::new(
        &model,
        AdamConfig {
            learning_rate: 1e-3,
            weight_decay: 0.0,
            ..AdamConfig::default()
        },
    );
    let corpus = [97, 98, 97, 98, 97, 98, 97, 98];
    let initial = trainer.loss(&model, &corpus).unwrap();
    for _ in 0..12 {
        trainer.train_step(&mut model, &corpus).unwrap();
    }
    let final_loss = trainer.loss(&model, &corpus).unwrap();
    assert!(final_loss.is_finite());
    assert!(
        final_loss < initial,
        "tiny-corpus loss did not fall: initial={initial}, final={final_loss}"
    );
    assert_eq!(trainer.step(), 12);
}

#[test]
fn decoder_trainer_rejects_invalid_sequences_without_advancing_optimizer() {
    use heart011_transformer::{AdamConfig, DecoderModel, DecoderTrainer};

    let mut model = DecoderModel::new(7, DecoderConfig { context_length: 4 }).unwrap();
    let mut trainer = DecoderTrainer::new(&model, AdamConfig::default());
    assert_eq!(
        trainer.train_step(&mut model, &[42]),
        Err(ModelError::InsufficientSequence)
    );
    assert_eq!(
        trainer.train_step(&mut model, &[42, 256]),
        Err(ModelError::TokenOutOfRange)
    );
    assert_eq!(trainer.step(), 0);
}

#[test]
fn decoder_model_exposes_exact_trainable_parameter_count() {
    let model = DecoderModel::new(1, DecoderConfig::default()).unwrap();
    assert_eq!(model.parameter_count(), 70_080);
}

#[test]
fn seeded_full_decoder_forward_matches_independent_numpy_oracle() {
    // Golden values are generated by oracle/transformer_reference.py, which
    // independently implements the documented SplitMix64 initialization and
    // the complete decoder forward pass in NumPy.
    let model = DecoderModel::new(0x5341_4B55_5241, DecoderConfig::default()).unwrap();
    let tokens: Vec<u16> = (0..32).map(|index| 32 + (index % 90) as u16).collect();
    let logits = model.forward(&tokens).unwrap();

    let mut sum = 0.0;
    let mut weighted_sum = 0.0;
    let mut squared_sum = 0.0;
    for row in &logits {
        for (token, value) in row.iter().enumerate() {
            sum += value;
            weighted_sum += value * token as f64;
            squared_sum += value * value;
        }
    }

    assert!((logits[0][0] - (-0.22532565696006115)).abs() < 1e-5);
    assert!((logits[31][255] - (-0.7228856823133238)).abs() < 1e-5);
    assert!((sum - 107.57818105101273).abs() < 1e-5);
    assert!((weighted_sum - 12151.238180120423).abs() < 1e-5);
    assert!((squared_sum - 3265.25148247833).abs() < 1e-5);
}

#[test]
fn causal_attention_gradients_match_independent_numpy_oracle() {
    use heart011_transformer::{causal_attention_backward, AttentionConfig, AttentionParameters};

    let inputs = vec![
        vec![0.2, -0.4, 0.7, 1.1],
        vec![-0.3, 0.9, 0.1, -0.8],
        vec![1.0, 0.5, -0.6, 0.2],
    ];
    let wq = vec![
        0.2, -0.1, 0.3, 0.4, -0.5, 0.6, 0.1, -0.2, 0.7, 0.2, -0.3, 0.5, 0.4, -0.6, 0.8, -0.1,
    ];
    let wk = vec![
        -0.2, 0.3, 0.1, -0.4, 0.6, 0.2, -0.5, 0.7, 0.1, -0.3, 0.8, 0.2, -0.4, 0.5, 0.3, 0.6,
    ];
    let wv = vec![
        0.5, 0.1, -0.2, 0.3, -0.4, 0.7, 0.2, -0.1, 0.6, -0.5, 0.4, 0.2, 0.3, 0.8, -0.6, 0.1,
    ];
    let wo = vec![
        0.1, 0.2, -0.3, 0.4, -0.5, 0.6, 0.7, -0.2, 0.3, -0.4, 0.5, 0.1, -0.6, 0.2, 0.8, -0.1,
    ];
    let upstream = vec![
        vec![0.6, -0.2, 0.4, 0.1],
        vec![-0.3, 0.7, 0.2, -0.5],
        vec![0.8, 0.1, -0.4, 0.3],
    ];
    let gradients = causal_attention_backward(
        &inputs,
        AttentionParameters {
            wq: &wq,
            wk: &wk,
            wv: &wv,
            wo: &wo,
        },
        &upstream,
        AttentionConfig {
            hidden_size: 4,
            heads: 2,
        },
    )
    .unwrap();

    let input_flat: Vec<f64> = gradients.inputs.iter().flatten().copied().collect();
    assert!((input_flat.iter().sum::<f64>() - 1.8).abs() < 1e-5);
    assert!(
        (input_flat.iter().map(|value| *value * *value).sum::<f64>() - 2.0758068167230737).abs()
            < 1e-5
    );
    assert!((input_flat[0] - 0.279695975196659).abs() < 1e-5);
    assert!((input_flat[input_flat.len() - 1] - (-0.10300274841361773)).abs() < 1e-5);

    for (values, expected_square_sum, expected_first, expected_last) in [
        (
            &gradients.wq,
            0.6711109427036073,
            -0.3636364142812758,
            0.05265573146076495,
        ),
        (
            &gradients.wk,
            0.77532403138434,
            0.3112870092877526,
            -0.010341791129861479,
        ),
        (
            &gradients.wv,
            4.947831421379449,
            0.09635962909242408,
            -1.0765143897086222,
        ),
        (
            &gradients.wo,
            3.515824034863004,
            0.7409618620059584,
            0.1998598737697904,
        ),
    ] {
        assert!(
            (values.iter().map(|value| *value * *value).sum::<f64>() - expected_square_sum).abs()
                < 1e-5
        );
        assert!((values[0] - expected_first).abs() < 1e-5);
        assert!((values[values.len() - 1] - expected_last).abs() < 1e-5);
    }
}

#[test]
fn checkpoint_round_trip_preserves_fixed_input_logits() {
    let model = DecoderModel::new(73, DecoderConfig::default()).unwrap();
    let before = model.forward(&[65, 66, 67]).unwrap();
    let bytes = model.to_checkpoint_bytes().unwrap();
    let restored = DecoderModel::from_checkpoint_bytes(&bytes).unwrap();

    assert_eq!(restored.config(), model.config());
    assert_eq!(restored.forward(&[65, 66, 67]).unwrap(), before);
}

#[test]
fn checkpoint_loader_rejects_truncation_and_trailing_bytes() {
    let model = DecoderModel::new(73, DecoderConfig::default()).unwrap();
    let bytes = model.to_checkpoint_bytes().unwrap();

    assert_eq!(
        DecoderModel::from_checkpoint_bytes(&bytes[..bytes.len() - 1]).unwrap_err(),
        ModelError::InvalidCheckpoint
    );

    let mut trailing = bytes;
    trailing.push(0);
    assert_eq!(
        DecoderModel::from_checkpoint_bytes(&trailing).unwrap_err(),
        ModelError::InvalidCheckpoint
    );
}

#[test]
fn checkpoint_loader_rejects_non_finite_parameters() {
    let model = DecoderModel::new(73, DecoderConfig::default()).unwrap();
    let mut bytes = model.to_checkpoint_bytes().unwrap();
    let last_parameter = bytes.len() - std::mem::size_of::<f64>();
    bytes[last_parameter..].copy_from_slice(&f64::NAN.to_le_bytes());

    assert_eq!(
        DecoderModel::from_checkpoint_bytes(&bytes).unwrap_err(),
        ModelError::InvalidCheckpoint
    );
}

#[test]
fn decoder_trainer_batch_loss_is_token_weighted_and_updates_once() {
    use heart011_transformer::{AdamConfig, DecoderModel, DecoderTrainer};

    let mut model = DecoderModel::new(211, DecoderConfig { context_length: 8 }).unwrap();
    let trainer = DecoderTrainer::new(&model, AdamConfig::default());
    let first = vec![97, 98, 99, 97];
    let second = vec![32, 33, 34, 35, 36, 37];
    let first_loss = trainer.loss(&model, &first).unwrap();
    let second_loss = trainer.loss(&model, &second).unwrap();
    let expected = (first_loss * (first.len() - 1) as f64
        + second_loss * (second.len() - 1) as f64)
        / ((first.len() + second.len() - 2) as f64);

    let batch = [first.as_slice(), second.as_slice()];
    let mut trainer = trainer;
    let before = model.to_checkpoint_bytes().unwrap();
    let actual = trainer.train_batch(&mut model, &batch).unwrap();

    assert!((actual - expected).abs() < 1e-12);
    assert_eq!(trainer.step(), 1);
    assert_ne!(model.to_checkpoint_bytes().unwrap(), before);
}

#[test]
fn duplicate_sequence_batch_matches_one_train_step() {
    use heart011_transformer::{AdamConfig, DecoderModel, DecoderTrainer};

    let sequence = vec![97, 98, 97, 98, 97, 98];
    let mut single_model = DecoderModel::new(307, DecoderConfig { context_length: 8 }).unwrap();
    let mut batch_model = single_model.clone();
    let mut single_trainer = DecoderTrainer::new(&single_model, AdamConfig::default());
    let mut batch_trainer = DecoderTrainer::new(&batch_model, AdamConfig::default());

    let single_loss = single_trainer
        .train_step(&mut single_model, &sequence)
        .unwrap();
    let batch = [sequence.as_slice(), sequence.as_slice()];
    let batch_loss = batch_trainer.train_batch(&mut batch_model, &batch).unwrap();

    assert!((single_loss - batch_loss).abs() < 1e-12);
    assert_eq!(
        single_model.to_checkpoint_bytes().unwrap(),
        batch_model.to_checkpoint_bytes().unwrap()
    );
    assert_eq!(single_trainer.step(), 1);
    assert_eq!(batch_trainer.step(), 1);
}

#[test]
fn decoder_trainer_batch_failure_is_transactional() {
    use heart011_transformer::{AdamConfig, DecoderModel, DecoderTrainer};

    let mut model = DecoderModel::new(401, DecoderConfig { context_length: 4 }).unwrap();
    let mut trainer = DecoderTrainer::new(&model, AdamConfig::default());
    let before = model.to_checkpoint_bytes().unwrap();
    let valid = [1_u16, 2, 3, 4];
    let over_context = [5_u16, 6, 7, 8, 9, 10];
    let batch = [valid.as_slice(), over_context.as_slice()];

    assert_eq!(
        trainer.train_batch(&mut model, &batch),
        Err(ModelError::ContextTooLong)
    );
    assert_eq!(model.to_checkpoint_bytes().unwrap(), before);
    assert_eq!(trainer.step(), 0);

    let empty: [&[u16]; 0] = [];
    assert_eq!(
        trainer.train_batch(&mut model, &empty),
        Err(ModelError::EmptyInput)
    );
    assert_eq!(model.to_checkpoint_bytes().unwrap(), before);
    assert_eq!(trainer.step(), 0);
}

fn test_embedding_lookup(
    tokens: &[u16],
    token_embeddings: &[f64],
    position_embeddings: &[f64],
    hidden_size: usize,
) -> Vec<Vec<f64>> {
    tokens
        .iter()
        .enumerate()
        .map(|(position, token)| {
            let token_start = usize::from(*token) * hidden_size;
            let position_start = position * hidden_size;
            (0..hidden_size)
                .map(|dimension| {
                    token_embeddings[token_start + dimension]
                        + position_embeddings[position_start + dimension]
                })
                .collect()
        })
        .collect()
}

fn test_feed_forward_forward(
    inputs: &[Vec<f64>],
    w1: &[f64],
    b1: &[f64],
    w2: &[f64],
    b2: &[f64],
) -> Vec<Vec<f64>> {
    let hidden_size = inputs[0].len();
    let ffn_size = b1.len();
    inputs
        .iter()
        .map(|input| {
            let normalized = heart011_transformer::layer_norm(input);
            let activated: Vec<f64> = (0..ffn_size)
                .map(|output_dimension| {
                    let value = b1[output_dimension]
                        + (0..hidden_size)
                            .map(|input_dimension| {
                                normalized[input_dimension]
                                    * w1[input_dimension * ffn_size + output_dimension]
                            })
                            .sum::<f64>();
                    let scaled = 0.797_884_560_8 * (value + 0.044_715 * value.powi(3));
                    0.5 * value * (1.0 + scaled.tanh())
                })
                .collect();
            (0..hidden_size)
                .map(|output_dimension| {
                    input[output_dimension]
                        + b2[output_dimension]
                        + (0..ffn_size)
                            .map(|input_dimension| {
                                activated[input_dimension]
                                    * w2[input_dimension * hidden_size + output_dimension]
                            })
                            .sum::<f64>()
                })
                .collect()
        })
        .collect()
}

#[derive(Clone, Copy)]
struct ComposedTestParameters<'a> {
    tokens: &'a [u16],
    token_embeddings: &'a [f64],
    position_embeddings: &'a [f64],
    w1: &'a [f64],
    b1: &'a [f64],
    w2: &'a [f64],
    b2: &'a [f64],
    output_weights: &'a [f64],
    output_bias: &'a [f64],
    upstream: &'a [Vec<f64>],
    hidden_size: usize,
    output_size: usize,
}

fn composed_embedding_ffn_output_objective(parameters: ComposedTestParameters<'_>) -> f64 {
    let embeddings = test_embedding_lookup(
        parameters.tokens,
        parameters.token_embeddings,
        parameters.position_embeddings,
        parameters.hidden_size,
    );
    let feed_forward = test_feed_forward_forward(
        &embeddings,
        parameters.w1,
        parameters.b1,
        parameters.w2,
        parameters.b2,
    );
    output_head_objective_with_bias(
        &feed_forward,
        parameters.output_weights,
        parameters.upstream,
        parameters.output_bias,
        parameters.output_size,
    )
}

fn assert_gradient_matches_finite_differences<F>(
    name: &str,
    parameters: &[f64],
    analytic: &[f64],
    mut objective: F,
) where
    F: FnMut(&[f64]) -> f64,
{
    assert_eq!(parameters.len(), analytic.len(), "{name} gradient shape");
    let epsilon = 1e-5;
    for index in 0..parameters.len() {
        let mut plus = parameters.to_vec();
        let mut minus = parameters.to_vec();
        plus[index] += epsilon;
        minus[index] -= epsilon;
        let numerical = (objective(&plus) - objective(&minus)) / (2.0 * epsilon);
        assert!(
            (analytic[index] - numerical).abs() < 2e-5,
            "{name} gradient mismatch at {index}: analytic={}, numerical={numerical}",
            analytic[index]
        );
    }
}

#[test]
fn composed_embedding_feed_forward_and_output_gradients_match_finite_differences() {
    use heart011_transformer::{
        embedding_backward, feed_forward_backward, output_head_backward, EmbeddingConfig,
        FeedForwardConfig,
    };

    let tokens = [1_u16, 2_u16];
    let hidden_size = 3;
    let ffn_size = 2;
    let output_size = 4;
    let token_embeddings = vec![
        0.1, -0.2, 0.3, 0.4, 0.2, -0.1, -0.3, 0.5, 0.2, 0.7, -0.4, 0.1,
    ];
    let position_embeddings = vec![0.01, 0.02, -0.03, -0.02, 0.04, 0.01, 0.05, -0.01, 0.02];
    let w1 = vec![0.2, -0.3, 0.1, 0.4, -0.2, 0.5];
    let b1 = vec![0.05, -0.03];
    let w2 = vec![0.4, -0.2, 0.3, -0.6, 0.7, 0.1];
    let b2 = vec![0.02, -0.04, 0.06];
    let output_weights = vec![
        0.2, -0.1, 0.3, 0.4, -0.5, 0.6, 0.1, -0.2, 0.7, 0.2, -0.3, 0.5,
    ];
    let output_bias = vec![0.01, -0.02, 0.03, -0.01];
    let upstream = vec![vec![0.6, -0.2, 0.4, 0.1], vec![-0.3, 0.7, 0.2, -0.5]];

    let embeddings = test_embedding_lookup(
        &tokens,
        &token_embeddings,
        &position_embeddings,
        hidden_size,
    );
    let feed_forward_states = test_feed_forward_forward(&embeddings, &w1, &b1, &w2, &b2);
    let output_gradients = output_head_backward(
        &feed_forward_states,
        &output_weights,
        &upstream,
        output_size,
    )
    .unwrap();
    let feed_forward_gradients = feed_forward_backward(
        &embeddings,
        &w1,
        &b1,
        &w2,
        &b2,
        &output_gradients.hidden_states,
        FeedForwardConfig {
            hidden_size,
            ffn_size,
        },
    )
    .unwrap();
    let embedding_gradients = embedding_backward(
        &tokens,
        &feed_forward_gradients.inputs,
        EmbeddingConfig {
            vocab_size: 4,
            hidden_size,
            context_length: 3,
        },
    )
    .unwrap();

    let base_parameters = ComposedTestParameters {
        tokens: &tokens,
        token_embeddings: &token_embeddings,
        position_embeddings: &position_embeddings,
        w1: &w1,
        b1: &b1,
        w2: &w2,
        b2: &b2,
        output_weights: &output_weights,
        output_bias: &output_bias,
        upstream: &upstream,
        hidden_size,
        output_size,
    };
    let objective = |parameters: ComposedTestParameters<'_>| {
        composed_embedding_ffn_output_objective(parameters)
    };

    assert_gradient_matches_finite_differences(
        "token embeddings",
        &token_embeddings,
        &embedding_gradients.token_embeddings,
        |values| {
            let mut parameters = base_parameters;
            parameters.token_embeddings = values;
            objective(parameters)
        },
    );
    assert_gradient_matches_finite_differences(
        "position embeddings",
        &position_embeddings,
        &embedding_gradients.position_embeddings,
        |values| {
            let mut parameters = base_parameters;
            parameters.position_embeddings = values;
            objective(parameters)
        },
    );
    assert_gradient_matches_finite_differences(
        "FFN W1",
        &w1,
        &feed_forward_gradients.w1,
        |values| {
            let mut parameters = base_parameters;
            parameters.w1 = values;
            objective(parameters)
        },
    );
    assert_gradient_matches_finite_differences(
        "FFN b1",
        &b1,
        &feed_forward_gradients.b1,
        |values| {
            let mut parameters = base_parameters;
            parameters.b1 = values;
            objective(parameters)
        },
    );
    assert_gradient_matches_finite_differences(
        "FFN W2",
        &w2,
        &feed_forward_gradients.w2,
        |values| {
            let mut parameters = base_parameters;
            parameters.w2 = values;
            objective(parameters)
        },
    );
    assert_gradient_matches_finite_differences(
        "FFN b2",
        &b2,
        &feed_forward_gradients.b2,
        |values| {
            let mut parameters = base_parameters;
            parameters.b2 = values;
            objective(parameters)
        },
    );
    assert_gradient_matches_finite_differences(
        "output weights",
        &output_weights,
        &output_gradients.output_weights,
        |values| {
            let mut parameters = base_parameters;
            parameters.output_weights = values;
            objective(parameters)
        },
    );
    assert_gradient_matches_finite_differences(
        "output bias",
        &output_bias,
        &output_gradients.output_bias,
        |values| {
            let mut parameters = base_parameters;
            parameters.output_bias = values;
            objective(parameters)
        },
    );
}

#[test]
fn decoder_training_checkpoint_round_trip_resumes_identically() {
    use heart011_transformer::{AdamConfig, DecoderModel, DecoderTrainer};

    let config = DecoderConfig { context_length: 8 };
    let optimizer = AdamConfig {
        learning_rate: 7e-4,
        weight_decay: 1e-3,
        ..AdamConfig::default()
    };
    let mut model = DecoderModel::new(613, config).unwrap();
    let mut trainer = DecoderTrainer::new(&model, optimizer);
    let first_batch = [vec![65_u16, 66, 67, 68], vec![70_u16, 71, 72]];
    trainer.train_batch(&mut model, &first_batch).unwrap();

    let checkpoint = trainer.to_training_checkpoint_bytes(&model).unwrap();
    let (mut restored_model, mut restored_trainer) =
        DecoderTrainer::from_training_checkpoint_bytes(&checkpoint).unwrap();

    assert_eq!(trainer.step(), restored_trainer.step());
    assert_eq!(
        model.to_checkpoint_bytes().unwrap(),
        restored_model.to_checkpoint_bytes().unwrap()
    );

    let next_batch = [vec![68_u16, 69, 70, 71], vec![80_u16, 81, 82, 83]];
    let original_loss = trainer.train_batch(&mut model, &next_batch).unwrap();
    let restored_loss = restored_trainer
        .train_batch(&mut restored_model, &next_batch)
        .unwrap();

    assert!((original_loss - restored_loss).abs() < 1e-12);
    assert_eq!(trainer.step(), restored_trainer.step());
    assert_eq!(
        model.to_checkpoint_bytes().unwrap(),
        restored_model.to_checkpoint_bytes().unwrap()
    );
    assert_eq!(
        trainer.to_training_checkpoint_bytes(&model).unwrap(),
        restored_trainer
            .to_training_checkpoint_bytes(&restored_model)
            .unwrap()
    );
}

#[test]
fn decoder_training_checkpoint_rejects_truncation_trailing_bytes_and_bad_moments() {
    use heart011_transformer::{AdamConfig, DecoderModel, DecoderTrainer};

    let mut model = DecoderModel::new(617, DecoderConfig { context_length: 8 }).unwrap();
    let mut trainer = DecoderTrainer::new(&model, AdamConfig::default());
    trainer
        .train_step(&mut model, &[65_u16, 66, 67, 68])
        .unwrap();
    let checkpoint = trainer.to_training_checkpoint_bytes(&model).unwrap();

    assert!(matches!(
        DecoderTrainer::from_training_checkpoint_bytes(&checkpoint[..checkpoint.len() - 1]),
        Err(ModelError::InvalidCheckpoint)
    ));
    let mut trailing = checkpoint.clone();
    trailing.push(0);
    assert!(matches!(
        DecoderTrainer::from_training_checkpoint_bytes(&trailing),
        Err(ModelError::InvalidCheckpoint)
    ));
    let mut bad_magic = checkpoint.clone();
    bad_magic[0] ^= 0xff;
    assert!(matches!(
        DecoderTrainer::from_training_checkpoint_bytes(&bad_magic),
        Err(ModelError::InvalidCheckpoint)
    ));

    let model_length = u64::from_le_bytes(checkpoint[8..16].try_into().unwrap()) as usize;
    let first_moment_offset = 16 + model_length + 8 + 5 * 8 + 8 + 8;
    let mut non_finite_moment = checkpoint;
    non_finite_moment[first_moment_offset..first_moment_offset + 8]
        .copy_from_slice(&f64::NAN.to_le_bytes());
    assert!(matches!(
        DecoderTrainer::from_training_checkpoint_bytes(&non_finite_moment),
        Err(ModelError::InvalidCheckpoint)
    ));
}


#[derive(Clone, Copy)]
struct FullDecoderTestParameters<'a> {
    tokens: &'a [u16],
    token_embeddings: &'a [f64],
    position_embeddings: &'a [f64],
    wq: &'a [f64],
    wk: &'a [f64],
    wv: &'a [f64],
    wo: &'a [f64],
    w1: &'a [f64],
    b1: &'a [f64],
    w2: &'a [f64],
    b2: &'a [f64],
    output_weights: &'a [f64],
    output_bias: &'a [f64],
    upstream: &'a [Vec<f64>],
    hidden_size: usize,
    heads: usize,
    vocab_size: usize,
    context_length: usize,
}

fn test_linear_projection(rows: &[Vec<f64>], weights: &[f64], output_size: usize) -> Vec<Vec<f64>> {
    let input_size = rows[0].len();
    rows.iter()
        .map(|row| {
            (0..output_size)
                .map(|output| {
                    (0..input_size)
                        .map(|input| row[input] * weights[input * output_size + output])
                        .sum()
                })
                .collect()
        })
        .collect()
}

fn test_full_attention_forward(
    normalized_inputs: &[Vec<f64>],
    parameters: &FullDecoderTestParameters<'_>,
) -> Vec<Vec<f64>> {
    let hidden_size = parameters.hidden_size;
    let head_dim = hidden_size / parameters.heads;
    let query = test_linear_projection(normalized_inputs, parameters.wq, hidden_size);
    let key = test_linear_projection(normalized_inputs, parameters.wk, hidden_size);
    let value = test_linear_projection(normalized_inputs, parameters.wv, hidden_size);
    let mut attended = vec![vec![0.0; hidden_size]; normalized_inputs.len()];

    for position in 0..normalized_inputs.len() {
        for head in 0..parameters.heads {
            let start = head * head_dim;
            let mut scores = (0..=position)
                .map(|prior| {
                    (0..head_dim)
                        .map(|dimension| {
                            query[position][start + dimension]
                                * key[prior][start + dimension]
                        })
                        .sum::<f64>()
                        / (head_dim as f64).sqrt()
                })
                .collect::<Vec<_>>();
            let maximum = scores.iter().copied().fold(f64::NEG_INFINITY, f64::max);
            let denominator = scores
                .iter()
                .map(|score| (score - maximum).exp())
                .sum::<f64>();
            for score in &mut scores {
                *score = (*score - maximum).exp() / denominator;
            }
            for dimension in 0..head_dim {
                attended[position][start + dimension] = scores
                    .iter()
                    .enumerate()
                    .map(|(prior, weight)| weight * value[prior][start + dimension])
                    .sum();
            }
        }
    }

    test_linear_projection(&attended, parameters.wo, hidden_size)
}

fn full_decoder_test_objective(parameters: FullDecoderTestParameters<'_>) -> f64 {
    let embeddings = test_embedding_lookup(
        parameters.tokens,
        parameters.token_embeddings,
        parameters.position_embeddings,
        parameters.hidden_size,
    );
    let normalized = embeddings
        .iter()
        .map(|row| heart011_transformer::layer_norm(row))
        .collect::<Vec<_>>();
    let attention = test_full_attention_forward(&normalized, &parameters);
    let attention_states = embeddings
        .iter()
        .zip(attention)
        .map(|(residual, branch)| {
            residual
                .iter()
                .zip(branch)
                .map(|(left, right)| left + right)
                .collect::<Vec<_>>()
        })
        .collect::<Vec<_>>();
    let final_hidden = test_feed_forward_forward(
        &attention_states,
        parameters.w1,
        parameters.b1,
        parameters.w2,
        parameters.b2,
    );
    output_head_objective_with_bias(
        &final_hidden,
        parameters.output_weights,
        parameters.upstream,
        parameters.output_bias,
        parameters.vocab_size,
    )
}

#[test]
fn full_decoder_embedding_attention_ffn_and_output_gradients_match_finite_differences() {
    use heart011_transformer::{
        causal_attention_backward, embedding_backward, feed_forward_backward,
        output_head_backward, AttentionConfig, AttentionParameters, EmbeddingConfig,
        FeedForwardConfig,
    };

    let tokens = [1_u16, 2, 3];
    let hidden_size = 4;
    let heads = 2;
    let ffn_size = 3;
    let vocab_size = 8;
    let context_length = 3;
    let token_embeddings = vec![
        0.1, -0.2, 0.3, 0.4, 0.4, 0.2, -0.1, -0.3, -0.3, 0.5, 0.2, 0.1, 0.7,
        -0.4, 0.1, 0.2, -0.2, 0.1, 0.3, -0.5, 0.6, 0.2, -0.1, 0.4, 0.05, -0.2,
        0.15, 0.3, -0.1, 0.25, 0.4, -0.05,
    ];
    let position_embeddings = vec![
        0.01, 0.02, -0.03, 0.04, -0.02, 0.04, 0.01, -0.03, 0.05, -0.01, 0.02,
        0.03,
    ];
    let wq = vec![
        0.2, -0.1, 0.3, 0.4, -0.5, 0.6, 0.1, -0.2, 0.7, 0.2, -0.3, 0.5, 0.4,
        -0.6, 0.8, -0.1,
    ];
    let wk = vec![
        -0.2, 0.3, 0.1, -0.4, 0.6, 0.2, -0.5, 0.7, 0.1, -0.3, 0.8, 0.2, -0.4,
        0.5, 0.3, 0.6,
    ];
    let wv = vec![
        0.5, 0.1, -0.2, 0.3, -0.4, 0.7, 0.2, -0.1, 0.6, -0.5, 0.4, 0.2, 0.3,
        0.8, -0.6, 0.1,
    ];
    let wo = vec![
        0.1, 0.2, -0.3, 0.4, -0.5, 0.6, 0.7, -0.2, 0.3, -0.4, 0.5, 0.1, -0.6,
        0.2, 0.8, -0.1,
    ];
    let w1 = vec![
        0.2, -0.3, 0.1, 0.4, -0.2, 0.5, -0.1, 0.3, 0.2, 0.15, -0.25, 0.35,
    ];
    let b1 = vec![0.05, -0.03, 0.02];
    let w2 = vec![
        0.4, -0.2, 0.3, -0.6, 0.7, 0.1, -0.3, 0.2, 0.5, 0.15, -0.1, 0.25,
    ];
    let b2 = vec![0.02, -0.04, 0.06, -0.01];
    let output_weights = vec![
        0.2, -0.1, 0.3, 0.4, -0.5, 0.6, 0.1, -0.2, 0.7, 0.2, -0.3, 0.5, 0.4,
        -0.6, 0.8, -0.1, -0.2, 0.3, 0.1, -0.4, 0.6, 0.2, -0.5, 0.7, 0.1, -0.3,
        0.8, 0.2, -0.4, 0.5, 0.3, 0.6,
    ];
    let output_bias = vec![0.01, -0.02, 0.03, -0.01, 0.025, -0.015, 0.005, -0.03];
    let upstream = vec![
        vec![0.6, -0.2, 0.4, 0.1, -0.3, 0.7, 0.2, -0.5],
        vec![-0.3, 0.7, 0.2, -0.5, 0.4, 0.1, -0.2, 0.6],
        vec![0.8, 0.1, -0.4, 0.3, -0.6, 0.2, 0.5, -0.1],
    ];

    let base = FullDecoderTestParameters {
        tokens: &tokens,
        token_embeddings: &token_embeddings,
        position_embeddings: &position_embeddings,
        wq: &wq,
        wk: &wk,
        wv: &wv,
        wo: &wo,
        w1: &w1,
        b1: &b1,
        w2: &w2,
        b2: &b2,
        output_weights: &output_weights,
        output_bias: &output_bias,
        upstream: &upstream,
        hidden_size,
        heads,
        vocab_size,
        context_length,
    };

    let embeddings = test_embedding_lookup(
        &tokens,
        &token_embeddings,
        &position_embeddings,
        hidden_size,
    );
    let normalized = embeddings
        .iter()
        .map(|row| heart011_transformer::layer_norm(row))
        .collect::<Vec<_>>();
    let attention_output = test_full_attention_forward(&normalized, &base);
    let attention_states = embeddings
        .iter()
        .zip(attention_output)
        .map(|(residual, branch)| {
            residual
                .iter()
                .zip(branch)
                .map(|(left, right)| left + right)
                .collect::<Vec<_>>()
        })
        .collect::<Vec<_>>();
    let final_hidden = test_feed_forward_forward(&attention_states, &w1, &b1, &w2, &b2);
    let output_gradients =
        output_head_backward(&final_hidden, &output_weights, &upstream, vocab_size).unwrap();
    let feed_forward_gradients = feed_forward_backward(
        &attention_states,
        &w1,
        &b1,
        &w2,
        &b2,
        &output_gradients.hidden_states,
        FeedForwardConfig {
            hidden_size,
            ffn_size,
        },
    )
    .unwrap();
    let attention_gradients = causal_attention_backward(
        &embeddings,
        AttentionParameters {
            wq: &wq,
            wk: &wk,
            wv: &wv,
            wo: &wo,
        },
        &feed_forward_gradients.inputs,
        AttentionConfig {
            hidden_size,
            heads,
        },
    )
    .unwrap();
    let embedding_gradients = embedding_backward(
        &tokens,
        &attention_gradients.inputs,
        EmbeddingConfig {
            vocab_size,
            hidden_size,
            context_length,
        },
    )
    .unwrap();

    assert_gradient_matches_finite_differences(
        "full decoder token embeddings",
        &token_embeddings,
        &embedding_gradients.token_embeddings,
        |values| {
            let mut parameters = base;
            parameters.token_embeddings = values;
            full_decoder_test_objective(parameters)
        },
    );
    assert_gradient_matches_finite_differences(
        "full decoder position embeddings",
        &position_embeddings,
        &embedding_gradients.position_embeddings,
        |values| {
            let mut parameters = base;
            parameters.position_embeddings = values;
            full_decoder_test_objective(parameters)
        },
    );
    for (name, parameters, gradients, select) in [
        ("full decoder WQ", &wq, &attention_gradients.wq, 0),
        ("full decoder WK", &wk, &attention_gradients.wk, 1),
        ("full decoder WV", &wv, &attention_gradients.wv, 2),
        ("full decoder WO", &wo, &attention_gradients.wo, 3),
    ] {
        assert_gradient_matches_finite_differences(name, parameters, gradients, |values| {
            let mut candidate = base;
            match select {
                0 => candidate.wq = values,
                1 => candidate.wk = values,
                2 => candidate.wv = values,
                _ => candidate.wo = values,
            }
            full_decoder_test_objective(candidate)
        });
    }
    for (name, parameters, gradients, select) in [
        ("full decoder FFN W1", &w1, &feed_forward_gradients.w1, 0),
        ("full decoder FFN b1", &b1, &feed_forward_gradients.b1, 1),
        ("full decoder FFN W2", &w2, &feed_forward_gradients.w2, 2),
        ("full decoder FFN b2", &b2, &feed_forward_gradients.b2, 3),
    ] {
        assert_gradient_matches_finite_differences(name, parameters, gradients, |values| {
            let mut candidate = base;
            match select {
                0 => candidate.w1 = values,
                1 => candidate.b1 = values,
                2 => candidate.w2 = values,
                _ => candidate.b2 = values,
            }
            full_decoder_test_objective(candidate)
        });
    }
    assert_gradient_matches_finite_differences(
        "full decoder output weights",
        &output_weights,
        &output_gradients.output_weights,
        |values| {
            let mut parameters = base;
            parameters.output_weights = values;
            full_decoder_test_objective(parameters)
        },
    );
    assert_gradient_matches_finite_differences(
        "full decoder output bias",
        &output_bias,
        &output_gradients.output_bias,
        |values| {
            let mut parameters = base;
            parameters.output_bias = values;
            full_decoder_test_objective(parameters)
        },
    );
}
