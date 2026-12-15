use heart006_experiment::{
    generate_dataset, split_dataset, Heart006Model, PatternId, INPUT_FEATURES, MAX_TRAINING_STEPS,
    PARAMETER_COUNT,
};

#[test]
fn dataset_has_three_balanced_rule_families_and_valid_targets() {
    let rows = generate_dataset();
    assert_eq!(rows.len(), 648);
    for pattern in PatternId::ALL {
        let family: Vec<_> = rows.iter().filter(|row| row.pattern == pattern).collect();
        assert_eq!(family.len(), 216);
        assert!(family.iter().all(|row| row.target < 6));
    }
}

#[test]
fn split_is_deterministic_stratified_and_disjoint() {
    let a = split_dataset(42).unwrap();
    let b = split_dataset(42).unwrap();
    assert_eq!(a, b);
    assert_eq!(
        (a.train.len(), a.validation.len(), a.held_out.len()),
        (390, 96, 162)
    );
    for pattern in PatternId::ALL {
        assert_eq!(
            a.train.iter().filter(|row| row.pattern == pattern).count(),
            130
        );
        assert_eq!(
            a.validation
                .iter()
                .filter(|row| row.pattern == pattern)
                .count(),
            32
        );
        assert_eq!(
            a.held_out
                .iter()
                .filter(|row| row.pattern == pattern)
                .count(),
            54
        );
    }
    for train in &a.train {
        assert!(!a.validation.contains(train));
        assert!(!a.held_out.contains(train));
    }
    for validation in &a.validation {
        assert!(!a.held_out.contains(validation));
    }
}

#[test]
fn model_uses_expected_dimensions_and_finite_probabilities() {
    assert_eq!(INPUT_FEATURES, 15);
    assert_eq!(PARAMETER_COUNT, 1_062);
    let model = Heart006Model::new(42).unwrap();
    let example = generate_dataset()[0];
    let probabilities = model.probabilities(example);
    assert_eq!(probabilities.len(), 6);
    assert!(probabilities.iter().all(|p| p.is_finite() && *p >= 0.0));
    assert!((probabilities.iter().sum::<f64>() - 1.0).abs() < 1e-12);
}

#[test]
fn one_adam_step_changes_parameters_and_training_loss_falls() {
    let split = split_dataset(42).unwrap();
    let mut model = Heart006Model::new(42).unwrap();
    let before = model.evaluate(&split.train);
    model.train(&split, 1).unwrap();
    assert_eq!(model.training_steps(), 1);
    let after_one = model.evaluate(&split.train);
    assert_ne!(before.cross_entropy, after_one.cross_entropy);
    model.train(&split, 1_999).unwrap();
    let after = model.evaluate(&split.train);
    assert!(after.cross_entropy < before.cross_entropy);
}

#[test]
fn model_rejects_step_budget_overflow_without_mutation() {
    let split = split_dataset(42).unwrap();
    let mut model = Heart006Model::new(42).unwrap();
    assert!(model.train(&split, MAX_TRAINING_STEPS + 1).is_err());
    assert_eq!(model.training_steps(), 0);
}

#[test]
fn six_seeds_are_deterministic() {
    let split = split_dataset(42).unwrap();
    for seed in [0, 1, 7, 42, 2026, u64::MAX] {
        let mut a = Heart006Model::new(seed).unwrap();
        let mut b = Heart006Model::new(seed).unwrap();
        a.train(&split, 200).unwrap();
        b.train(&split, 200).unwrap();
        assert_eq!(a.evaluate(&split.validation), b.evaluate(&split.validation));
    }
}

#[test]
fn validation_evaluation_does_not_depend_on_held_out_labels() {
    let mut split = split_dataset(42).unwrap();
    let model = Heart006Model::new(42).unwrap();
    let before = model.evaluate(&split.validation);
    for row in &mut split.held_out {
        row.target = (row.target + 1) % 6;
    }
    let after = model.evaluate(&split.validation);
    assert_eq!(before, after);
}
