use heart011_transformer::sfl001::{
    CheckpointSelectionError, ValidationCheckpointSelector,
};

#[test]
fn selector_keeps_the_best_validation_epoch_and_ignores_regressions() {
    let mut selector = ValidationCheckpointSelector::new(5.0, 3).unwrap();

    assert!(selector.observe(1, 4.0).unwrap());
    assert_eq!(selector.best_epoch(), 1);
    assert_eq!(selector.best_loss(), 4.0);

    assert!(!selector.observe(2, 4.5).unwrap());
    assert_eq!(selector.best_epoch(), 1);
    assert_eq!(selector.best_loss(), 4.0);
}

#[test]
fn selector_stops_only_after_patience_without_improvement() {
    let mut selector = ValidationCheckpointSelector::new(5.0, 2).unwrap();

    assert!(!selector.observe(1, 5.1).unwrap());
    assert!(!selector.should_stop());

    assert!(!selector.observe(2, 5.2).unwrap());
    assert!(selector.should_stop());
}

#[test]
fn selector_resets_patience_when_a_new_best_arrives() {
    let mut selector = ValidationCheckpointSelector::new(5.0, 2).unwrap();

    assert!(!selector.observe(1, 5.1).unwrap());
    assert!(selector.observe(2, 4.8).unwrap());
    assert!(!selector.should_stop());
    assert_eq!(selector.best_epoch(), 2);
}

#[test]
fn selector_rejects_invalid_patience_and_non_finite_losses() {
    assert_eq!(
        ValidationCheckpointSelector::new(5.0, 0).unwrap_err(),
        CheckpointSelectionError::InvalidPatience
    );
    assert_eq!(
        ValidationCheckpointSelector::new(f64::NAN, 2).unwrap_err(),
        CheckpointSelectionError::InvalidLoss
    );

    let mut selector = ValidationCheckpointSelector::new(5.0, 2).unwrap();
    assert_eq!(
        selector.observe(1, f64::INFINITY).unwrap_err(),
        CheckpointSelectionError::InvalidLoss
    );
}
