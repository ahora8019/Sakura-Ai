use heart005_experiment::{EarlyStopping, Heart005Error};

#[test]
fn early_stopping_keeps_the_best_snapshot_and_stops_after_patience() {
    let mut stopping = EarlyStopping::new(3, 0.0005).expect("valid policy");

    assert!(stopping.observe(5_000, 1.2, "step-5000").unwrap());
    assert!(stopping.observe(10_000, 0.9, "step-10000").unwrap());
    assert!(!stopping.observe(15_000, 0.8998, "step-15000").unwrap());
    assert!(!stopping.should_stop());
    assert!(!stopping.observe(20_000, 0.8997, "step-20000").unwrap());
    assert!(!stopping.should_stop());
    assert!(!stopping.observe(25_000, 0.8996, "step-25000").unwrap());
    assert!(stopping.should_stop());

    assert_eq!(stopping.best_step(), Some(10_000));
    assert_eq!(stopping.best_loss(), Some(0.9));
    assert_eq!(stopping.best_value(), Some(&"step-10000"));
}

#[test]
fn early_stopping_resets_patience_only_for_a_real_min_delta_improvement() {
    let mut stopping = EarlyStopping::new(2, 0.01).expect("valid policy");
    stopping.observe(1, 1.0, 10).unwrap();
    stopping.observe(2, 0.995, 20).unwrap();
    assert_eq!(stopping.stale_evaluations(), 1);
    stopping.observe(3, 0.98, 30).unwrap();
    assert_eq!(stopping.stale_evaluations(), 0);
    assert_eq!(stopping.best_value(), Some(&30));
}

#[test]
fn early_stopping_rejects_invalid_policy_metrics_and_non_monotonic_steps() {
    assert_eq!(
        EarlyStopping::<u8>::new(0, 0.0).unwrap_err(),
        Heart005Error::InvalidEarlyStoppingConfiguration
    );
    assert_eq!(
        EarlyStopping::<u8>::new(2, f64::NAN).unwrap_err(),
        Heart005Error::InvalidEarlyStoppingConfiguration
    );

    let mut stopping = EarlyStopping::new(2, 0.0).expect("valid policy");
    assert_eq!(
        stopping.observe(0, 1.0, 1),
        Err(Heart005Error::InvalidEarlyStoppingObservation)
    );
    assert_eq!(
        stopping.observe(1, f64::INFINITY, 1),
        Err(Heart005Error::InvalidEarlyStoppingObservation)
    );
    stopping.observe(5, 1.0, 1).unwrap();
    assert_eq!(
        stopping.observe(5, 0.9, 2),
        Err(Heart005Error::InvalidEarlyStoppingObservation)
    );
}
