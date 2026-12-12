use heart004_experiment::{Heart004Error, Heart004Model, MAX_TRAINING_STEPS};
use tempfile::tempdir;

const VOCABULARY: &[u8] = b"abcdef";

#[test]
fn training_reduces_loss_and_generalizes_to_unseen_second_characters() {
    let mut model = Heart004Model::new(42).expect("valid model");
    let before = model.evaluate();
    model.train(4_000).expect("bounded training should succeed");
    let after = model.evaluate();

    assert!(after.training_cross_entropy < before.training_cross_entropy);
    assert!(
        after.held_out_cross_entropy < after.unigram_baseline_cross_entropy,
        "held-out model loss {} should beat train-only unigram baseline {}",
        after.held_out_cross_entropy,
        after.unigram_baseline_cross_entropy
    );
    assert!(
        after.held_out_accuracy >= 0.95,
        "held-out exact-match accuracy was {}",
        after.held_out_accuracy
    );
    assert_eq!(model.training_steps(), 4_000);
}

#[test]
fn all_held_out_context_combinations_predict_the_first_character() {
    let mut model = Heart004Model::new(2026).expect("valid model");
    model.train(4_000).expect("training succeeds");

    for (first_index, first) in VOCABULARY.iter().copied().enumerate() {
        let unseen_second = VOCABULARY[(first_index + 1) % VOCABULARY.len()];
        let expected = char::from(first);
        let actual = model
            .predict_next_context(char::from(first), char::from(unseen_second))
            .expect("valid vocabulary characters");
        assert_eq!(actual, expected, "unseen context {first}{unseen_second}");
    }
}

#[test]
fn fixed_seed_and_training_budget_are_reproducible() {
    let mut first = Heart004Model::new(7).expect("valid model");
    let mut second = Heart004Model::new(7).expect("valid model");
    first.train(1_500).expect("training succeeds");
    second.train(1_500).expect("training succeeds");

    assert_eq!(first.evaluate(), second.evaluate());
    assert_eq!(
        first.predict_next_context('a', 'f'),
        second.predict_next_context('a', 'f')
    );
}

#[test]
fn save_load_preserves_predictions_evaluation_and_training_continuation() {
    let mut model = Heart004Model::new(123).expect("valid model");
    model.train(900).expect("training succeeds");
    let expected_metrics = model.evaluate();
    let expected_prediction = model.predict_next_context('c', 'f');
    let directory = tempdir().expect("temporary directory");
    let checkpoint = directory.path().join("heart004.json");

    model.save_checkpoint(&checkpoint).expect("save succeeds");
    let loaded = Heart004Model::load_checkpoint(&checkpoint).expect("load succeeds");

    assert_eq!(loaded.evaluate(), expected_metrics);
    assert_eq!(loaded.predict_next_context('c', 'f'), expected_prediction);
    assert_eq!(loaded.training_steps(), model.training_steps());

    model
        .train(250)
        .expect("uninterrupted continuation succeeds");
    let mut resumed = loaded;
    resumed
        .train(250)
        .expect("checkpoint continuation succeeds");
    assert_eq!(resumed.evaluate(), model.evaluate());
    assert_eq!(
        resumed.predict_next_context('c', 'f'),
        model.predict_next_context('c', 'f')
    );
}

#[test]
fn checkpoint_loader_rejects_truncated_and_unknown_version_files() {
    let directory = tempdir().expect("temporary directory");
    let truncated = directory.path().join("truncated.json");
    std::fs::write(&truncated, br#"{ "version": 2, "weights":["#).expect("write fixture");
    assert!(Heart004Model::load_checkpoint(&truncated).is_err());

    let unknown = directory.path().join("unknown.json");
    std::fs::write(&unknown, br#"{"version":999}"#).expect("write fixture");
    assert!(Heart004Model::load_checkpoint(&unknown).is_err());
}

#[test]
fn resource_limits_are_enforced_before_parameter_mutation() {
    let mut model = Heart004Model::new(99).expect("valid model");
    assert!(model.parameter_count() <= 256);
    model
        .train(MAX_TRAINING_STEPS)
        .expect("maximum budget accepted");
    let metrics_before = model.evaluate();
    assert!(model.train(1).is_err());
    assert_eq!(model.evaluate(), metrics_before);
    assert_eq!(model.training_steps(), u64::from(MAX_TRAINING_STEPS));
}

#[test]
fn checkpoint_loader_rejects_incompatible_parameter_shapes() {
    let directory = tempdir().expect("temporary directory");
    let path = directory.path().join("wrong-shape.json");
    std::fs::write(
        &path,
        br#"{"version":2,"vocabulary":"abcdef","context_length":2,"embedding_dim":4,"seed":1,"training_steps":0,"embeddings":[],"output_weights":[],"output_bias":[]}"#,
    )
    .expect("write fixture");

    assert!(Heart004Model::load_checkpoint(&path).is_err());
}

#[test]
fn checkpoint_loader_rejects_oversized_files() {
    let directory = tempdir().expect("temporary directory");
    let path = directory.path().join("oversized.json");
    std::fs::write(&path, vec![b' '; 65_537]).expect("write oversized fixture");

    assert!(matches!(
        Heart004Model::load_checkpoint(&path),
        Err(Heart004Error::CheckpointTooLarge)
    ));
}

#[test]
fn failed_atomic_checkpoint_write_cleans_up_temporary_files() {
    let model = Heart004Model::new(5).expect("valid model");
    let directory = tempdir().expect("temporary directory");
    let target_directory = directory.path().join("checkpoint-target");
    std::fs::create_dir(&target_directory).expect("create conflicting target directory");

    assert_eq!(
        model.save_checkpoint(&target_directory),
        Err(Heart004Error::Io)
    );

    let remaining: Vec<_> = std::fs::read_dir(directory.path())
        .expect("read temporary directory")
        .map(|entry| entry.expect("directory entry").file_name())
        .collect();
    assert_eq!(
        remaining,
        vec![std::ffi::OsString::from("checkpoint-target")]
    );
}

#[test]
fn autoregressive_generation_uses_the_previous_two_characters() {
    let mut model = Heart004Model::new(2026).expect("valid model");
    model.train(4_000).expect("training succeeds");

    assert_eq!(
        model
            .generate("ab", 12)
            .expect("bounded generation succeeds"),
        "abababababab"
    );
}

#[test]
fn generation_rejects_invalid_context_and_excessive_length() {
    let model = Heart004Model::new(8).expect("valid model");

    assert_eq!(
        model.generate("ax", 1),
        Err(Heart004Error::InvalidCharacter)
    );
    assert_eq!(
        model.generate("ab", 129),
        Err(Heart004Error::GenerationTooLong)
    );
}


#[test]
fn full_context_grid_generalizes_across_independent_initialization_seeds() {
    let seeds = [0, 1, 7, 42, 2026, u64::MAX];

    for seed in seeds {
        let mut model = Heart004Model::new(seed).expect("valid model");
        model.train(6_000).expect("training succeeds within budget");

        for first in VOCABULARY.iter().copied() {
            for second in VOCABULARY.iter().copied() {
                let first_char = char::from(first);
                let second_char = char::from(second);
                let prediction = model
                    .predict_next_context(first_char, second_char)
                    .expect("valid context");
                assert_eq!(
                    prediction, first_char,
                    "seed {seed} failed on context {first_char}{second_char}"
                );

                let expected = format!("{first_char}{second_char}{first_char}{second_char}{first_char}{second_char}");
                let generated = model
                    .generate(&format!("{first_char}{second_char}"), 4)
                    .expect("generation succeeds");
                assert_eq!(
                    generated, expected,
                    "seed {seed} generated incorrectly from context {first_char}{second_char}"
                );
            }
        }
    }
}
