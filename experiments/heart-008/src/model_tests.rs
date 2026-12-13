use super::model::{Heart008Model, INPUT_EMBEDDING, HIDDEN_UNITS};

#[test]
fn model_uses_learned_token_and_task_embeddings_and_has_finite_normalized_outputs() {
    let (data, _) = super::generate_partition(20261213).unwrap();
    let row = &data.train[37];
    let model = Heart008Model::new(17).unwrap();
    assert_eq!(HIDDEN_UNITS, 24);
    assert_eq!(INPUT_EMBEDDING, 7, "the recurrent input includes a fixed timestep-parity feature");
    assert_eq!(model.parameter_count(), 2574);
    let probabilities = model.probabilities(row).unwrap();
    assert!(probabilities.iter().all(|p| p.is_finite() && *p >= 0.0 && *p <= 1.0));
    assert!((probabilities.iter().sum::<f64>() - 1.0).abs() < 1e-12);
    assert_eq!(model.predict(row).unwrap(), model.predict(row).unwrap());
}

#[test]
fn embedding_and_recurrent_gradients_match_central_finite_differences() {
    let (data, _) = super::generate_partition(99).unwrap();
    let row = &data.train[11];
    let model = Heart008Model::new(123).unwrap();
    let (_, gradient) = model.loss_and_gradient(row).unwrap();
    let indexes = [
        0, // token embedding
        16 * 4 + 1, // task embedding
        16 * 4 + 3 * 2 + 2 * HIDDEN_UNITS + 3, // update input gate
        16 * INPUT_EMBEDDING + 3 * 2 + (INPUT_EMBEDDING * HIDDEN_UNITS) + 4 * HIDDEN_UNITS + 2, // update recurrent gate
        16 * INPUT_EMBEDDING + 3 * 2 + 2 * (INPUT_EMBEDDING * HIDDEN_UNITS + HIDDEN_UNITS * HIDDEN_UNITS + HIDDEN_UNITS) + 1, // candidate bias
        16 * 4 + 3 * 2 + (INPUT_EMBEDDING - 1) * HIDDEN_UNITS + 5, // fixed parity input weight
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


#[test]
fn adam_training_is_deterministic_bounded_and_changes_parameters() {
    use super::model::TrainingConfig;
    let (data, _) = super::generate_partition(2026).unwrap();
    let batch = &data.train[..12];
    let config = TrainingConfig::new(0.01, 0.0001, 4).unwrap();
    let mut first = Heart008Model::with_config(55, config).unwrap();
    let mut second = Heart008Model::with_config(55, config).unwrap();
    let initial = first.params.clone();
    first.train_batch(batch).unwrap();
    second.train_batch(batch).unwrap();
    assert_eq!(first.training_steps(), 1);
    assert_ne!(first.params, initial);
    assert_eq!(first.params, second.params);
    assert_eq!(first.evaluate(&data.validation[..24]).unwrap(),
        second.evaluate(&data.validation[..24]).unwrap());
}

#[test]
fn training_rejects_empty_batches_and_does_not_update_after_budget() {
    use super::model::{ModelError, TrainingConfig};
    let (data, _) = super::generate_partition(42).unwrap();
    let config = TrainingConfig::new(0.005, 0.0, 1).unwrap();
    let mut model = Heart008Model::with_config(9, config).unwrap();
    assert_eq!(model.train_batch(&[]), Err(ModelError::EmptyBatch));
    assert_eq!(model.training_steps(), 0);
    model.train_batch(&data.train[..8]).unwrap();
    let frozen = model.params.clone();
    assert_eq!(model.train_batch(&data.train[8..16]), Err(ModelError::StepBudgetExceeded));
    assert_eq!(model.params, frozen);
    assert_eq!(model.training_steps(), 1);
}

#[test]
fn training_configuration_and_evaluation_validate_inputs() {
    use super::model::{ModelError, TrainingConfig};
    assert_eq!(TrainingConfig::new(0.0, 0.0, 10), Err(ModelError::InvalidConfiguration));
    assert_eq!(TrainingConfig::new(0.01, -0.1, 10), Err(ModelError::InvalidConfiguration));
    assert_eq!(TrainingConfig::new(0.01, 0.0, 0), Err(ModelError::InvalidConfiguration));
    let model = Heart008Model::new(2).unwrap();
    assert_eq!(model.evaluate(&[]), Err(ModelError::EmptyBatch));
}
