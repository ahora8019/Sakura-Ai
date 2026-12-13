use heart005_experiment::{
    encode_features, generate_dataset, split_dataset, BaselineMetrics, Heart005Error,
    Heart005Model, PatternId, ACTIVATION_NAME, LEARNING_RATE, MAX_TRAINING_STEPS, OPTIMIZER_NAME,
    PARAMETER_COUNT, WEIGHT_DECAY,
};
use std::collections::HashSet;
use tempfile::tempdir;

const SEEDS: [u64; 6] = [0, 1, 7, 42, 2026, u64::MAX];

#[test]
fn one_hot_encoding_has_exact_pattern_and_symbol_positions() {
    let example = generate_dataset()
        .into_iter()
        .find(|row| {
            row.pattern == PatternId::ModularProductOffset && row.x == 2 && row.y == 4 && row.z == 1
        })
        .expect("example exists");
    let features = encode_features(example);
    assert_eq!(features.len(), 21);
    assert_eq!(features.iter().filter(|value| **value == 1.0).count(), 4);
    assert_eq!(
        features
            .iter()
            .filter(|value| **value != 0.0 && **value != 1.0)
            .count(),
        0
    );
    assert_eq!(features[PatternId::ModularProductOffset.index()], 1.0);
    assert_eq!(features[3 + 2], 1.0);
    assert_eq!(features[3 + 6 + 4], 1.0);
    assert_eq!(features[3 + 12 + 1], 1.0);
}

#[test]
fn all_three_rule_families_match_independent_reference_examples() {
    let examples = generate_dataset();
    assert_eq!(examples.len(), 648);
    for example in examples {
        let expected = match example.pattern {
            PatternId::ModularSum => (example.x + example.y + example.z) % 6,
            PatternId::ModularProductOffset => (example.x * example.y + example.z) % 6,
            PatternId::FoldedXor => (example.x ^ example.y ^ example.z) % 6,
        };
        assert_eq!(example.target, expected);
    }
}

#[test]
fn split_is_stratified_deterministic_disjoint_and_complete() {
    let first = split_dataset(42).expect("valid split");
    let second = split_dataset(42).expect("same deterministic split");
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
    assert_eq!(train.len(), first.train.len());
    assert!(first.validation.iter().all(|row| !train.contains(row)));
    assert!(first.held_out.iter().all(|row| !train.contains(row)));
    assert!(first.held_out.iter().all(|row| !first.validation.contains(row)));
    for symbol in 0..6 {
        assert!(first.train.iter().any(|row| row.x == symbol));
        assert!(first.train.iter().any(|row| row.y == symbol));
        assert!(first.train.iter().any(|row| row.z == symbol));
    }
}

#[test]
fn train_iterator_never_contains_held_out_examples() {
    let split = split_dataset(7).expect("valid split");
    let held_out: HashSet<_> = split.held_out.iter().copied().collect();
    assert!(split
        .training_batches()
        .flatten()
        .all(|row| !held_out.contains(row)));
    let validation: HashSet<_> = split.validation.iter().copied().collect();
    assert!(split
        .training_batches()
        .flatten()
        .all(|row| !validation.contains(row)));
}

#[test]
fn baseline_is_computed_from_training_targets_only_and_per_pattern() {
    let split = split_dataset(1).expect("valid split");
    let baseline = BaselineMetrics::from_training(&split);
    assert_eq!(baseline.per_pattern.len(), 3);
    assert!(baseline.overall_cross_entropy.is_finite());
    assert!(baseline.overall_cross_entropy > 0.0);
}

#[test]
fn model_has_documented_parameter_count_and_learns_training_data() {
    assert_eq!(PARAMETER_COUNT, 1_350);
    assert_eq!(MAX_TRAINING_STEPS, 100_000);
    assert_eq!(ACTIVATION_NAME, "tanh");
    assert_eq!(OPTIMIZER_NAME, "adam");
    assert_eq!(LEARNING_RATE, 0.01);
    assert_eq!(WEIGHT_DECAY, 0.0);
    let split = split_dataset(42).expect("valid split");
    let mut model = Heart005Model::new(42).expect("valid model");
    assert_eq!(model.parameter_count(), PARAMETER_COUNT);
    let before = model.evaluate(&split);
    model.train(&split, 2_000).expect("within step budget");
    let after = model.evaluate(&split);
    assert!(after.training_cross_entropy < before.training_cross_entropy);
    assert_eq!(model.training_steps(), 2_000);
    assert_eq!(after.per_pattern.len(), 3);
    assert_eq!(after.confusion_matrix.len(), 6);
}

#[test]
fn held_out_metrics_are_reported_against_train_only_baseline_for_each_pattern() {
    let split = split_dataset(42).expect("valid split");
    let mut model = Heart005Model::new(42).expect("valid model");
    model
        .train(&split, MAX_TRAINING_STEPS)
        .expect("training succeeds");
    let evaluation = model.evaluate(&split);
    let baseline = BaselineMetrics::from_training(&split);

    assert!(
        evaluation.held_out_cross_entropy < baseline.overall_cross_entropy,
        "held-out model CE {:.6} must beat train-only baseline {:.6}; per-pattern: {:?}",
        evaluation.held_out_cross_entropy,
        baseline.overall_cross_entropy,
        evaluation.per_pattern
    );
    for pattern in PatternId::ALL {
        assert!(evaluation.per_pattern[pattern.index()]
            .held_out_cross_entropy
            .is_finite());
        assert!(baseline.per_pattern[pattern.index()]
            .cross_entropy
            .is_finite());
    }
    assert!(evaluation.incorrect_examples.len() <= split.held_out.len());
    assert_eq!(
        evaluation.confusion_matrix.iter().flatten().sum::<usize>(),
        split.held_out.len()
    );
    assert_eq!(
        evaluation.incorrect_examples.len(),
        (split.held_out.len() as f64 * (1.0 - evaluation.held_out_accuracy)).round() as usize
    );
    assert!(evaluation
        .incorrect_examples
        .iter()
        .all(|example| example.expected != example.predicted));
}

#[test]
fn six_fixed_seeds_produce_repeatable_metrics_and_predictions() {
    let split = split_dataset(42).expect("valid split");
    let baseline = BaselineMetrics::from_training(&split);
    for seed in SEEDS {
        let mut first = Heart005Model::new(seed).expect("valid model");
        let mut second = Heart005Model::new(seed).expect("valid model");
        first
            .train(&split, MAX_TRAINING_STEPS)
            .expect("training succeeds");
        second
            .train(&split, MAX_TRAINING_STEPS)
            .expect("training succeeds");
        let evaluation = first.evaluate(&split);
        assert!(
            evaluation.held_out_cross_entropy < baseline.overall_cross_entropy,
            "seed {seed} held-out CE {:.6} did not beat baseline {:.6}",
            evaluation.held_out_cross_entropy,
            baseline.overall_cross_entropy
        );
        for pattern in PatternId::ALL {
            assert!(
                evaluation.per_pattern[pattern.index()].held_out_cross_entropy
                    < baseline.per_pattern[pattern.index()].cross_entropy,
                "seed {seed} pattern {:?} held-out CE {:.6} did not beat baseline {:.6}",
                pattern,
                evaluation.per_pattern[pattern.index()].held_out_cross_entropy,
                baseline.per_pattern[pattern.index()].cross_entropy
            );
        }
        assert_eq!(evaluation, second.evaluate(&split));
        for row in &split.held_out {
            assert_eq!(first.predict(*row), second.predict(*row));
        }
    }
}

#[test]
fn checkpoint_roundtrip_and_resumed_training_match_uninterrupted_training() {
    let split = split_dataset(42).expect("valid split");
    let mut uninterrupted = Heart005Model::new(42).expect("valid model");
    uninterrupted
        .train(&split, 8_000)
        .expect("training succeeds");

    let directory = tempdir().expect("temporary directory");
    let checkpoint = directory.path().join("heart005.json");
    let mut partial = Heart005Model::new(42).expect("valid model");
    partial.train(&split, 3_000).expect("partial training");
    partial
        .save_checkpoint(&checkpoint)
        .expect("checkpoint save");

    let mut loaded = Heart005Model::load_checkpoint(&checkpoint).expect("checkpoint load");
    assert_eq!(partial.evaluate(&split), loaded.evaluate(&split));
    loaded.train(&split, 5_000).expect("resumed training");
    assert_eq!(uninterrupted.evaluate(&split), loaded.evaluate(&split));
}

#[test]
fn checkpoint_rejects_truncated_unknown_version_and_non_finite_parameters() {
    let directory = tempdir().expect("temporary directory");
    let path = directory.path().join("checkpoint.json");
    std::fs::write(&path, b"{").expect("write truncated checkpoint");
    assert_eq!(
        Heart005Model::load_checkpoint(&path).unwrap_err(),
        Heart005Error::InvalidCheckpoint
    );

    let model = Heart005Model::new(7).expect("valid model");
    model.save_checkpoint(&path).expect("save valid checkpoint");
    let mut value: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&path).expect("read checkpoint"))
            .expect("valid JSON");
    value["version"] = serde_json::json!(999);
    std::fs::write(&path, serde_json::to_vec(&value).unwrap()).unwrap();
    assert_eq!(
        Heart005Model::load_checkpoint(&path).unwrap_err(),
        Heart005Error::UnsupportedCheckpointVersion
    );

    model
        .save_checkpoint(&path)
        .expect("rewrite valid checkpoint");
    let mut value: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
    value["hidden_bias"][0] = serde_json::json!(f64::INFINITY);
    std::fs::write(&path, serde_json::to_vec(&value).unwrap()).unwrap();
    assert_eq!(
        Heart005Model::load_checkpoint(&path).unwrap_err(),
        Heart005Error::InvalidCheckpoint
    );
}

#[test]
fn checkpoint_size_limit_and_atomic_write_failure_are_safe() {
    let directory = tempdir().expect("temporary directory");
    let oversized = directory.path().join("oversized.json");
    std::fs::write(&oversized, vec![b'x'; 2 * 1024 * 1024 + 1]).unwrap();
    assert_eq!(
        Heart005Model::load_checkpoint(&oversized).unwrap_err(),
        Heart005Error::CheckpointTooLarge
    );

    let missing_parent = directory.path().join("missing").join("checkpoint.json");
    let model = Heart005Model::new(9).expect("valid model");
    assert_eq!(
        model.save_checkpoint(&missing_parent).unwrap_err(),
        Heart005Error::Io
    );
    assert!(!missing_parent.exists());

    let blocked_target = directory.path().join("existing-directory");
    std::fs::create_dir(&blocked_target).unwrap();
    assert_eq!(
        model.save_checkpoint(&blocked_target).unwrap_err(),
        Heart005Error::Io
    );
    let leftover_temps = std::fs::read_dir(directory.path())
        .unwrap()
        .filter_map(Result::ok)
        .filter(|entry| entry.file_name().to_string_lossy().ends_with(".tmp"))
        .count();
    assert_eq!(leftover_temps, 0);
}

#[test]
fn hard_step_budget_rejects_overflow_before_mutating_model() {
    let split = split_dataset(42).expect("valid split");
    let mut model = Heart005Model::new(42).expect("valid model");
    let before = model.evaluate(&split);
    assert_eq!(
        model.train(&split, MAX_TRAINING_STEPS + 1).unwrap_err(),
        Heart005Error::StepBudgetExceeded
    );
    assert_eq!(before, model.evaluate(&split));
    assert_eq!(model.training_steps(), 0);

    let mut nearly_exhausted = Heart005Model::new(42).expect("valid model");
    nearly_exhausted
        .train(&split, MAX_TRAINING_STEPS - 1)
        .expect("all but one step");
    let before = nearly_exhausted.evaluate(&split);
    assert_eq!(
        nearly_exhausted.train(&split, 2).unwrap_err(),
        Heart005Error::StepBudgetExceeded
    );
    assert_eq!(before, nearly_exhausted.evaluate(&split));
    assert_eq!(
        nearly_exhausted.training_steps(),
        u64::from(MAX_TRAINING_STEPS - 1)
    );
}
