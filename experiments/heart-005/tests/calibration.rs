use heart005_experiment::{
    fit_temperature, split_dataset, split_validation_for_calibration, Heart005Error, Heart005Model,
    SELECTED_WEIGHT_DECAY,
};

#[test]
fn validation_is_split_into_disjoint_stratified_selection_and_calibration_sets() {
    let split = split_dataset(42).expect("dataset split");
    let partitions = split_validation_for_calibration(&split).expect("validation partitioning");

    assert_eq!(partitions.early_stopping.len(), 48);
    assert_eq!(partitions.calibration.len(), 48);
    for pattern in heart005_experiment::PatternId::ALL {
        assert_eq!(
            partitions
                .early_stopping
                .iter()
                .filter(|row| row.pattern == pattern)
                .count(),
            16
        );
        assert_eq!(
            partitions
                .calibration
                .iter()
                .filter(|row| row.pattern == pattern)
                .count(),
            16
        );
    }
    for row in &partitions.early_stopping {
        assert!(!partitions.calibration.contains(row));
        assert!(!split.held_out.contains(row));
    }
    for row in &partitions.calibration {
        assert!(!split.held_out.contains(row));
    }
}

#[test]
fn temperature_scaling_is_deterministic_bounded_and_does_not_change_accuracy() {
    let split = split_dataset(42).expect("dataset split");
    let partitions = split_validation_for_calibration(&split).expect("validation partitioning");
    let mut selection_split = split.clone();
    selection_split.validation = partitions.early_stopping.clone();

    let mut model = Heart005Model::new(42).expect("model");
    let mut stopping = heart005_experiment::EarlyStopping::new(5, 1e-4).expect("policy");
    for step in (1..=10_000).step_by(1_000) {
        model
            .train_with_weight_decay(&selection_split, 1_000, SELECTED_WEIGHT_DECAY)
            .expect("train");
        let metrics = model.evaluate_validation(&selection_split);
        stopping
            .observe(step, metrics.validation_cross_entropy, model.clone())
            .unwrap();
        if stopping.should_stop() {
            break;
        }
    }
    let selected = stopping.best_value().expect("selected checkpoint");
    let first = fit_temperature(selected, &partitions.calibration).expect("fit temperature");
    let second = fit_temperature(selected, &partitions.calibration).expect("repeat fit");

    assert!(first.temperature.is_finite());
    assert!((0.05..=20.0).contains(&first.temperature));
    assert!((first.temperature - second.temperature).abs() < 1e-12);
    assert!(first.after_cross_entropy <= first.before_cross_entropy + 1e-10);
    assert_eq!(first.accuracy, first.accuracy_after_scaling);
    assert!(first.before_brier_score.is_finite());
    assert!(first.after_brier_score.is_finite());
    assert!(first.before_ece.is_finite());
    assert!(first.after_ece.is_finite());
    for row in &partitions.calibration {
        let probabilities = selected
            .probabilities_at_temperature(*row, first.temperature)
            .unwrap();
        let scaled_prediction = probabilities
            .iter()
            .enumerate()
            .max_by(|a, b| a.1.total_cmp(b.1))
            .map(|(index, _)| index as u8)
            .unwrap();
        assert_eq!(scaled_prediction, selected.predict(*row));
    }
    assert_eq!(
        selected.probabilities_at_temperature(partitions.calibration[0], 0.0),
        Err(Heart005Error::InvalidCalibrationInput)
    );
    assert_eq!(
        fit_temperature(selected, &[]),
        Err(Heart005Error::InvalidCalibrationInput)
    );
}
