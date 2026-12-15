use heart006_experiment::{
    split_dataset, Heart006Model, ModelError, TrainingConfig, LEARNING_RATE, WEIGHT_DECAY,
};

#[test]
fn default_configuration_preserves_the_original_heart006_protocol() {
    let model = Heart006Model::new(42).unwrap();
    assert_eq!(
        model.config(),
        TrainingConfig {
            learning_rate: LEARNING_RATE,
            weight_decay: WEIGHT_DECAY,
        }
    );
}

#[test]
fn custom_learning_rate_and_weight_decay_are_used_reproducibly() {
    let config = TrainingConfig::new(0.001, 0.01).unwrap();
    let split = split_dataset(42).unwrap();
    let mut first = Heart006Model::with_config(7, config).unwrap();
    let mut second = Heart006Model::with_config(7, config).unwrap();

    first.train(&split, 500).unwrap();
    second.train(&split, 500).unwrap();

    assert_eq!(first.config(), config);
    assert_eq!(first.evaluate(&split.validation), second.evaluate(&split.validation));
}

#[test]
fn invalid_optimizer_hyperparameters_are_rejected() {
    assert_eq!(
        TrainingConfig::new(0.0, 0.001),
        Err(ModelError::InvalidConfiguration)
    );
    assert_eq!(
        TrainingConfig::new(f64::NAN, 0.001),
        Err(ModelError::InvalidConfiguration)
    );
    assert_eq!(
        TrainingConfig::new(0.001, -0.1),
        Err(ModelError::InvalidConfiguration)
    );
    assert_eq!(
        TrainingConfig::new(0.001, f64::INFINITY),
        Err(ModelError::InvalidConfiguration)
    );
    assert_eq!(
        TrainingConfig::new(2.0, 0.5),
        Err(ModelError::InvalidConfiguration)
    );
    assert_eq!(
        TrainingConfig::new(f64::MAX, 2.0),
        Err(ModelError::InvalidConfiguration)
    );
}
