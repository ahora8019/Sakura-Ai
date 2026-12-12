use std::error::Error;
use std::fmt::Display;
use std::time::{SystemTime, UNIX_EPOCH};

use sakura_core::{
    ConfigError, DatasetError, DatasetStoreError, EventStoreError, FileEventStore,
    PublishedTrajectoryError, SchedulerError, TaskError, WorkerRegistryError,
};

fn assert_standard_error<E: Error + Display>(error: &E, expected_code: &str) {
    assert_eq!(error.to_string(), expected_code);
}

#[test]
fn foundational_errors_implement_display_and_std_error_with_stable_codes() {
    assert_standard_error(&ConfigError::ZeroConcurrency, "config.zero_concurrency");
    assert_standard_error(&TaskError::NotRunning, "task.not_running");
    assert_standard_error(&DatasetError::EmptyDataset, "dataset.empty_dataset");
    assert_standard_error(
        &DatasetStoreError::ManifestMismatch,
        "dataset_store.manifest_mismatch",
    );
    assert_standard_error(
        &WorkerRegistryError::EmptyWorkerId,
        "executor.empty_worker_id",
    );
    assert_standard_error(
        &PublishedTrajectoryError::EmptySourceRef,
        "published_trajectory.empty_source_ref",
    );
}

#[test]
fn scheduler_error_exposes_nested_config_and_task_errors_as_sources() {
    let config_error = SchedulerError::InvalidConfig(ConfigError::ZeroConcurrency);
    assert_standard_error(&config_error, "config.zero_concurrency");
    assert_eq!(
        config_error.source().unwrap().to_string(),
        "config.zero_concurrency"
    );

    let task_error = SchedulerError::Task(TaskError::NotRunning);
    assert_standard_error(&task_error, "task.not_running");
    assert_eq!(
        task_error.source().unwrap().to_string(),
        "task.not_running"
    );
}

#[test]
fn event_store_io_error_implements_standard_error_without_exposing_os_details() {
    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let path = std::env::temp_dir()
        .join(format!("sakura-missing-parent-{nonce}"))
        .join("events.log");

    let error: EventStoreError = FileEventStore::open(path).unwrap_err();
    assert_standard_error(&error, "event_store.io");
}
