use super::model::{Heart008Model, INPUT_EMBEDDING, HIDDEN_UNITS};

#[test]
fn model_uses_learned_token_and_task_embeddings_and_has_finite_normalized_outputs() {
    let (data, _) = super::generate_partition(20261213).unwrap();
    let row = &data.train[37];
    let model = Heart008Model::new(17).unwrap();
    assert_eq!(model.parameter_count(), 16 * INPUT_EMBEDDING + 3 * 2 + 3 * (INPUT_EMBEDDING + 2) * HIDDEN_UNITS + 3 * HIDDEN_UNITS * HIDDEN_UNITS + 3 * HIDDEN_UNITS + HIDDEN_UNITS * 8 + 8);
    let probabilities = model.probabilities(&row).unwrap();
    assert!(probabilities.iter().all(|p| p.is_finite() && *p >= 0.0 && *p <= 1.0));
    assert!((probabilities.iter().sum::<f64>() - 1.0).abs() < 1e-12);
    assert_eq!(model.predict(&row).unwrap(), model.predict(&row).unwrap());
}

#[test]
fn embedding_and_recurrent_gradients_match_central_finite_differences() {
    let (data, _) = super::generate_partition(99).unwrap();
    let row = &data.train[11];
    let model = Heart008Model::new(123).unwrap();
    let (_, gradient) = model.loss_and_gradient(row).unwrap();
    let indexes = [
        0, // token embedding
        16 * INPUT_EMBEDDING + 1, // task embedding
        16 * INPUT_EMBEDDING + 3 * 2 + 2 * HIDDEN_UNITS + 3, // update input gate
        16 * INPUT_EMBEDDING + 3 * 2 + (INPUT_EMBEDDING * HIDDEN_UNITS) + 4 * HIDDEN_UNITS + 2, // update recurrent gate
        16 * INPUT_EMBEDDING + 3 * 2 + 2 * (INPUT_EMBEDDING * HIDDEN_UNITS + HIDDEN_UNITS * HIDDEN_UNITS + HIDDEN_UNITS) + 1, // candidate bias
        model.parameter_count() - 1, // output bias
    ];
    let epsilon = 1e-6;
    for index in indexes {
        let mut plus = model.clone();
        plus.params[index] += epsilon;
        let mut minus = model.clone();
        minus.params[index] -= epsilon;
        let numerical = (plus.loss(row).unwrap() - minus.loss(row).unwrap()) / (2.0 * epsilon);
        let error = (gradient[index] - numerical).abs();
        let scale = gradient[index].abs().max(numerical.abs()).max(1e-7);
        assert!(error / scale < 3e-4 || error < 3e-7,
            "gradient mismatch at {index}: analytical={} numerical={}", gradient[index], numerical);
    }
}

#[test]
fn model_rejects_out_of_range_tokens_and_is_deterministic_for_same_seed() {
    let (data, _) = super::generate_partition(7).unwrap();
    let row = &data.train[0];
    let first = Heart008Model::new(2026).unwrap();
    let second = Heart008Model::new(2026).unwrap();
    assert_eq!(first.probabilities(row).unwrap(), second.probabilities(row).unwrap());
    let mut invalid = row.clone();
    invalid.symbols[0] = 16;
    assert!(first.probabilities(&invalid).is_err());
}
