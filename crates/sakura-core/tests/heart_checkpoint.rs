use sakura_core::heart::HeartModel;
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT_ID: AtomicU64 = AtomicU64::new(0);

fn checkpoint_path(label: &str) -> PathBuf {
    let id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
    std::env::temp_dir().join(format!(
        "sakura-heart-002-{label}-{}-{id}.json",
        std::process::id()
    ))
}

#[test]
fn checkpoint_round_trip_preserves_prediction_and_loss() {
    let path = checkpoint_path("round-trip");
    let mut original = HeartModel::new(17);
    original.train_steps(37).unwrap();
    let expected_prediction = original.predict(b'a');
    let expected_loss = original.loss();

    original.save_checkpoint(&path).unwrap();
    let restored = HeartModel::load_checkpoint(&path).unwrap();

    assert_eq!(restored.predict(b'a'), expected_prediction);
    assert_eq!(restored.loss(), expected_loss);
    fs::remove_file(path).unwrap();
}

#[test]
fn resumed_training_matches_uninterrupted_training() {
    let path = checkpoint_path("resume");
    let mut uninterrupted = HeartModel::new(23);
    uninterrupted.train_steps(80).unwrap();

    let mut interrupted = HeartModel::new(23);
    interrupted.train_steps(31).unwrap();
    interrupted.save_checkpoint(&path).unwrap();
    let mut restored = HeartModel::load_checkpoint(&path).unwrap();
    restored.train_steps(49).unwrap();

    assert_eq!(restored.predict(b'a'), uninterrupted.predict(b'a'));
    assert_eq!(restored.loss(), uninterrupted.loss());
    fs::remove_file(path).unwrap();
}

#[test]
fn truncated_and_unknown_version_checkpoints_fail_closed() {
    let truncated = checkpoint_path("truncated");
    fs::write(&truncated, br#"{"version":1,"weights":["#).unwrap();
    let error = HeartModel::load_checkpoint(&truncated).unwrap_err();
    assert_eq!(error.code(), "heart.checkpoint_invalid");
    fs::remove_file(&truncated).unwrap();

    let unsupported = checkpoint_path("version");
    fs::write(
        &unsupported,
        br#"{"version":999,"vocabulary_size":256,"training_steps":0,"weights":[],"bias":[]}"#,
    )
    .unwrap();
    let error = HeartModel::load_checkpoint(&unsupported).unwrap_err();
    assert_eq!(error.code(), "heart.checkpoint_version_unsupported");
    fs::remove_file(unsupported).unwrap();
}

#[test]
fn wrong_shape_and_non_finite_parameters_are_rejected() {
    let wrong_shape = checkpoint_path("shape");
    fs::write(
        &wrong_shape,
        br#"{"version":1,"vocabulary_size":256,"training_steps":0,"weights":[1.0],"bias":[]}"#,
    )
    .unwrap();
    assert_eq!(
        HeartModel::load_checkpoint(&wrong_shape)
            .unwrap_err()
            .code(),
        "heart.checkpoint_invalid"
    );
    fs::remove_file(wrong_shape).unwrap();

    let non_finite = checkpoint_path("non-finite");
    fs::write(
        &non_finite,
        br#"{"version":1,"vocabulary_size":256,"training_steps":0,"weights":[NaN],"bias":[]}"#,
    )
    .unwrap();
    assert_eq!(
        HeartModel::load_checkpoint(&non_finite).unwrap_err().code(),
        "heart.checkpoint_invalid"
    );
    fs::remove_file(non_finite).unwrap();
}

#[test]
fn filesystem_failures_return_a_stable_error_code() {
    let missing_parent = checkpoint_path("missing-parent").join("model.json");
    let model = HeartModel::new(5);
    assert_eq!(
        model.save_checkpoint(&missing_parent).unwrap_err().code(),
        "heart.checkpoint_io"
    );
    assert_eq!(
        HeartModel::load_checkpoint(&missing_parent)
            .unwrap_err()
            .code(),
        "heart.checkpoint_io"
    );
}

#[test]
fn oversized_checkpoint_is_rejected_before_full_read() {
    let path = checkpoint_path("oversized");
    let file = fs::File::create(&path).unwrap();
    file.set_len(2 * 1024 * 1024 + 1).unwrap();
    assert_eq!(
        HeartModel::load_checkpoint(&path).unwrap_err().code(),
        "heart.checkpoint_too_large"
    );
    fs::remove_file(path).unwrap();
}

#[test]
fn failed_save_does_not_replace_an_existing_checkpoint() {
    let path = checkpoint_path("atomic");
    let mut model = HeartModel::new(31);
    model.train_steps(12).unwrap();
    model.save_checkpoint(&path).unwrap();
    let before = fs::read(&path).unwrap();

    // A directory at the destination makes the final rename fail on supported
    // platforms; the existing checkpoint file must remain intact.
    let directory = checkpoint_path("destination-directory");
    fs::create_dir(&directory).unwrap();
    let error = model.save_checkpoint(&directory).unwrap_err();
    assert_eq!(error.code(), "heart.checkpoint_io");
    assert_eq!(fs::read(&path).unwrap(), before);

    fs::remove_dir(directory).unwrap();
    fs::remove_file(path).unwrap();
}

#[test]
fn training_step_overflow_does_not_mutate_the_model() {
    let path = checkpoint_path("step-overflow");
    let model = HeartModel::new(41);
    model.save_checkpoint(&path).unwrap();

    let checkpoint = fs::read_to_string(&path).unwrap();
    let checkpoint = checkpoint.replace(
        "\"training_steps\":0",
        "\"training_steps\":18446744073709551615",
    );
    fs::write(&path, checkpoint).unwrap();

    let mut restored = HeartModel::load_checkpoint(&path).unwrap();
    let prediction_before = restored.predict(b'a');
    let loss_before = restored.loss();

    assert_eq!(
        restored.train_steps(1).unwrap_err().code(),
        "heart.checkpoint_invalid"
    );
    assert_eq!(restored.predict(b'a'), prediction_before);
    assert_eq!(restored.loss(), loss_before);

    fs::remove_file(path).unwrap();
}
