use heart006_experiment::split_dataset;
use heart007_gru_experiment::{Heart007Model, TrainingConfig, HIDDEN_UNITS, PARAMETER_COUNT};

#[test]
fn compact_gru_has_declared_parameter_budget() {
    assert_eq!(HIDDEN_UNITS, 12);
    assert_eq!(PARAMETER_COUNT, 870);
    assert_eq!(Heart007Model::new(42).unwrap().parameter_count(), PARAMETER_COUNT);
}

#[test]
fn same_seed_produces_identical_initial_predictions() {
    let split = split_dataset(42).unwrap();
    let left = Heart007Model::new(42).unwrap();
    let right = Heart007Model::new(42).unwrap();
    for row in split.validation.iter().take(12) {
        assert_eq!(left.probabilities(*row), right.probabilities(*row));
    }
}

#[test]
fn recurrent_forward_returns_finite_normalized_probabilities() {
    let split = split_dataset(42).unwrap();
    let model = Heart007Model::new(7).unwrap();
    for row in split.validation.iter().take(24) {
        let probabilities = model.probabilities(*row);
        assert!(probabilities.iter().all(|value| value.is_finite() && *value >= 0.0));
        assert!((probabilities.iter().sum::<f64>() - 1.0).abs() < 1e-10);
        assert!(model.predict(*row) < 6);
    }
}

#[test]
fn one_training_update_changes_predictions_deterministically() {
    let split = split_dataset(42).unwrap();
    let config = TrainingConfig::default();
    let mut left = Heart007Model::with_config(42, config).unwrap();
    let mut right = Heart007Model::with_config(42, config).unwrap();
    let before = left.probabilities(split.validation[0]);
    left.train(&split, 1).unwrap();
    right.train(&split, 1).unwrap();
    assert_ne!(before, left.probabilities(split.validation[0]));
    assert_eq!(left.probabilities(split.validation[0]), right.probabilities(split.validation[0]));
    assert_eq!(left.training_steps(), 1);
}

#[test]
fn invalid_optimizer_configuration_is_rejected() {
    assert!(TrainingConfig::new(0.0, 0.0).is_err());
    assert!(TrainingConfig::new(1e-3, -1.0).is_err());
    assert!(TrainingConfig::new(f64::NAN, 0.0).is_err());
}


#[test]
fn training_budget_is_checked_before_any_parameter_update() {
    use heart007_gru_experiment::MAX_TRAINING_STEPS;
    let split = split_dataset(42).unwrap();
    let mut model = Heart007Model::new(9).unwrap();
    let result = model.train(&split, MAX_TRAINING_STEPS + 1);
    assert_eq!(result, Err(heart007_gru_experiment::ModelError::StepBudgetExceeded));
    assert_eq!(model.training_steps(), 0);
}

#[test]
fn empty_training_partition_is_rejected_without_advancing_steps() {
    let split = split_dataset(42).unwrap();
    let invalid = heart006_experiment::DatasetSplit {
        train: Vec::new(),
        validation: split.validation,
        held_out: split.held_out,
    };
    let mut model = Heart007Model::new(9).unwrap();
    assert_eq!(model.train(&invalid, 1), Err(heart007_gru_experiment::ModelError::InvalidInput));
    assert_eq!(model.training_steps(), 0);
}
