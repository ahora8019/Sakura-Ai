use heart005_experiment::{
    split_dataset, Heart005Error, Heart005Model, PatternId, MAX_TRAINING_STEPS,
};
use std::collections::HashSet;
use tempfile::tempdir;

#[test]
fn split_has_train_validation_and_untouched_test_partitions() {
    let first = split_dataset(42).expect("deterministic split");
    let second = split_dataset(42).expect("same split");
    assert_eq!(first, second);
    assert_eq!(first.train.len(), 390);
    assert_eq!(first.validation.len(), 96);
    assert_eq!(first.held_out.len(), 162);

    for pattern in PatternId::ALL {
        assert_eq!(
            first
                .train
                .iter()
                .filter(|row| row.pattern == pattern)
                .count(),
            130
        );
        assert_eq!(
            first
                .validation
                .iter()
                .filter(|row| row.pattern == pattern)
                .count(),
            32
        );
        assert_eq!(
            first
                .held_out
                .iter()
                .filter(|row| row.pattern == pattern)
                .count(),
            54
        );
    }

    let train: HashSet<_> = first.train.iter().copied().collect();
    let validation: HashSet<_> = first.validation.iter().copied().collect();
    let held_out: HashSet<_> = first.held_out.iter().copied().collect();
    assert!(train.is_disjoint(&validation));
    assert!(train.is_disjoint(&held_out));
    assert!(validation.is_disjoint(&held_out));
    assert_eq!(train.len() + validation.len() + held_out.len(), 648);
}

#[test]
fn validation_evaluation_uses_validation_partition_and_reports_accuracy() {
    let split = split_dataset(7).expect("valid split");
    let model = Heart005Model::new(7).expect("valid model");
    let metrics = model.evaluate_validation(&split);
    assert!(metrics.validation_cross_entropy.is_finite());
    assert!((0.0..=1.0).contains(&metrics.validation_accuracy));
    assert_eq!(
        metrics.confusion_matrix.iter().flatten().sum::<usize>(),
        split.validation.len()
    );

    let mut altered_test_targets = split.clone();
    for row in &mut altered_test_targets.held_out {
        row.target = (row.target + 1) % 6;
    }
    assert_eq!(
        metrics,
        model.evaluate_validation(&altered_test_targets),
        "validation evaluation must not inspect final test targets"
    );
}

#[test]
fn weight_decay_is_validated_and_applied_as_a_training_configuration() {
    let split = split_dataset(42).expect("valid split");
    let mut model = Heart005Model::new(42).expect("valid model");
    assert_eq!(
        model.train_with_weight_decay(&split, 10, f64::NAN),
        Err(Heart005Error::InvalidInput)
    );
    assert_eq!(model.training_steps(), 0);
    model
        .train_with_weight_decay(&split, 10, 1e-4)
        .expect("valid decay");
    assert_eq!(model.weight_decay(), 1e-4);
    assert_eq!(
        model.train_with_weight_decay(&split, 1, 0.0),
        Err(Heart005Error::InvalidInput),
        "a resumed run cannot silently change its regularization contract"
    );
    assert_eq!(model.training_steps(), 10);
}

#[test]
fn checkpoint_preserves_weight_decay_and_adam_resume_parity() {
    let split = split_dataset(42).expect("valid split");
    let mut uninterrupted = Heart005Model::new(42).expect("valid model");
    uninterrupted
        .train_with_weight_decay(&split, 200, 1e-4)
        .expect("train");

    let directory = tempdir().expect("temporary directory");
    let path = directory.path().join("validation-wd.json");
    let mut partial = Heart005Model::new(42).expect("valid model");
    partial
        .train_with_weight_decay(&split, 100, 1e-4)
        .expect("partial train");
    partial.save_checkpoint(&path).expect("save checkpoint");

    let mut resumed = Heart005Model::load_checkpoint(&path).expect("load checkpoint");
    assert_eq!(resumed.weight_decay(), 1e-4);
    resumed
        .train_with_weight_decay(&split, 100, 1e-4)
        .expect("resume");
    assert_eq!(
        uninterrupted.evaluate_validation(&split),
        resumed.evaluate_validation(&split)
    );
}

#[test]
fn validation_training_respects_existing_hard_step_budget() {
    let split = split_dataset(42).expect("valid split");
    let mut model = Heart005Model::new(42).expect("valid model");
    assert_eq!(
        model.train_with_weight_decay(&split, MAX_TRAINING_STEPS + 1, 0.0),
        Err(Heart005Error::StepBudgetExceeded)
    );
    assert_eq!(model.training_steps(), 0);
}
