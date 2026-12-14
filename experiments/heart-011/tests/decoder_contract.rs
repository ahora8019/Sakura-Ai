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
