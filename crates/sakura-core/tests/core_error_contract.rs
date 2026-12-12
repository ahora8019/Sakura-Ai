use std::error::Error;
use std::fmt::Display;
use std::time::{SystemTime, UNIX_EPOCH};

use sakura_core::{
    AuthorityStoreError, ConfigError, DatasetError, DatasetImportError, DatasetQualityError,
    DatasetStoreError, EventStoreError, FileEventStore, PermissionScope, ProvenanceRegistryError,
    ProvenanceResolutionError, PublishedTrajectoryError, ReviewerAuthError, SchedulerError,
    SourceAuthorityError, TaskError, ToolError, TrustedPublicationError, WorkerFailure,
    WorkerRegistryError,
};
use sakura_core::learning::LearningError;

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
    assert_eq!(task_error.source().unwrap().to_string(), "task.not_running");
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

#[test]
fn remaining_core_errors_implement_display_codes_and_source_chains() {
    let reviewer = ReviewerAuthError::UnknownKey;
    assert_standard_error(&reviewer, "reviewer_auth.unknown_key");
    assert_eq!(reviewer.code(), "reviewer_auth.unknown_key");

    let authority = AuthorityStoreError::Authentication(reviewer);
    assert_standard_error(&authority, "authority_store.authentication_failed");
    assert_eq!(
        authority.source().unwrap().to_string(),
        "reviewer_auth.unknown_key"
    );

    let import = DatasetImportError::InvalidConfiguration(DatasetError::EmptyDataset);
    assert_standard_error(&import, "dataset.empty_dataset");
    assert_eq!(
        import.source().unwrap().to_string(),
        "dataset.empty_dataset"
    );

    let quality = DatasetQualityError::DatasetStore(DatasetStoreError::ManifestMismatch);
    assert_standard_error(&quality, "dataset_store.manifest_mismatch");
    assert_eq!(
        quality.source().unwrap().to_string(),
        "dataset_store.manifest_mismatch"
    );

    let learning = LearningError::RedactionRequired;
    assert_standard_error(&learning, "learning.redaction_required");
    assert_eq!(learning.code(), "learning.redaction_required");

    let provenance = ProvenanceResolutionError::IntegrityFailure;
    assert_standard_error(&provenance, "provenance_resolution.integrity_failure");
    assert_eq!(
        provenance.code(),
        "provenance_resolution.integrity_failure"
    );

    let source = SourceAuthorityError::Unavailable;
    assert_standard_error(&source, "source_authority.unavailable");
    assert_eq!(source.code(), "source_authority.unavailable");

    let publication =
        TrustedPublicationError::Registry(ProvenanceRegistryError::InvalidPath);
    assert_standard_error(&publication, "provenance_registry.invalid_path");
    assert_eq!(
        publication.source().unwrap().to_string(),
        "provenance_registry.invalid_path"
    );

    let worker = WorkerFailure::new("worker.example", "sensitive diagnostic");
    assert_standard_error(&worker, "worker.example");
    assert_eq!(worker.code(), "worker.example");

    let tool = ToolError::PermissionDenied {
        missing: PermissionScope::ExecuteProcess,
    };
    assert_standard_error(&tool, "tool.permission_denied");
    assert_eq!(tool.code(), "tool.permission_denied");
}
