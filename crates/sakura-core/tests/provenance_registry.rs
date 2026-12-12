use std::fs;
use std::io::Cursor;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

use rusqlite::Connection;
use sakura_core::{
    training_payload_sha256, DatasetConfig, DatasetImportOptions, DatasetImporter, DatasetStore,
    GovernanceAssessment, GovernanceStatus, ProvenanceRegistry, ProvenanceRegistryError,
    PublishedTrajectory, PublishedTrajectoryResolver, QualityStatus, TrajectoryCandidate,
};

static NEXT_DIR: AtomicU64 = AtomicU64::new(0);

fn temp_root(label: &str) -> PathBuf {
    std::env::temp_dir().join(format!(
        "sakura-provenance-registry-{label}-{}-{}",
        std::process::id(),
        NEXT_DIR.fetch_add(1, Ordering::Relaxed)
    ))
}

fn published_trajectory(
    id: &str,
    source_ref: &str,
    group_id: &str,
    event_start: u64,
    event_end: u64,
    input: &str,
    target: &str,
) -> PublishedTrajectory {
    let mut candidate =
        TrajectoryCandidate::new(id, "coding", "code.generate", event_start, event_end).unwrap();
    candidate.mark_redacted().unwrap();
    candidate
        .validate(
            GovernanceAssessment {
                authorization: GovernanceStatus::Approved,
                consent: GovernanceStatus::Approved,
                license: GovernanceStatus::Approved,
                privacy: GovernanceStatus::Approved,
            },
            QualityStatus::Passed,
        )
        .unwrap();
    candidate.mark_reviewed().unwrap();
    candidate.publish().unwrap();

    PublishedTrajectory::new(
        candidate,
        source_ref,
        group_id,
        training_payload_sha256(input, target),
    )
    .unwrap()
}

fn input_record(
    trajectory_id: &str,
    source_ref: &str,
    group_id: &str,
    event_start: u64,
    event_end: u64,
    input: &str,
    target: &str,
) -> String {
    serde_json::json!({
        "schema_version": "sakura.learning-import.v1",
        "trajectory_id": trajectory_id,
        "group_id": group_id,
        "task_type": "coding",
        "requested_capability": "code.generate",
        "source_ref": source_ref,
        "event_sequence_start": event_start,
        "event_sequence_end": event_end,
        "input": input,
        "target": target
    })
    .to_string()
}

#[test]
fn registry_reopens_and_resolves_published_metadata_without_storing_payload_text() {
    let root = temp_root("reopen");
    fs::create_dir_all(&root).unwrap();
    let database = root.join("provenance.sqlite3");
    let trajectory = published_trajectory(
        "trajectory-1",
        "event-store:primary",
        "conversation-1",
        u64::MAX - 1,
        u64::MAX,
        "reviewed input",
        "reviewed target",
    );

    {
        let registry = ProvenanceRegistry::open(&database).unwrap();
        registry.register_published(&trajectory).unwrap();
    }

    let mut registry = ProvenanceRegistry::open(&database).unwrap();
    let resolved = registry.resolve_published("trajectory-1").unwrap().unwrap();

    assert_eq!(resolved, trajectory);
    let connection = Connection::open(&database).unwrap();
    let columns = connection
        .prepare("PRAGMA table_info(published_trajectories)")
        .unwrap()
        .query_map([], |row| row.get::<_, String>(1))
        .unwrap()
        .collect::<Result<Vec<_>, _>>()
        .unwrap();
    assert!(!columns.iter().any(|column| column == "input"));
    assert!(!columns.iter().any(|column| column == "target"));

    fs::remove_dir_all(root).unwrap();
}

#[test]
fn duplicate_trajectory_id_is_rejected_without_overwriting_the_published_record() {
    let root = temp_root("duplicate");
    fs::create_dir_all(&root).unwrap();
    let database = root.join("provenance.sqlite3");
    let first = published_trajectory(
        "trajectory-1",
        "event-store:first",
        "conversation-1",
        1,
        2,
        "input one",
        "target one",
    );
    let second = published_trajectory(
        "trajectory-1",
        "event-store:second",
        "conversation-2",
        3,
        4,
        "input two",
        "target two",
    );
    let mut registry = ProvenanceRegistry::open(&database).unwrap();

    registry.register_published(&first).unwrap();
    assert_eq!(
        registry.register_published(&second),
        Err(ProvenanceRegistryError::DuplicateTrajectoryId)
    );
    assert_eq!(
        registry.resolve_published("trajectory-1").unwrap(),
        Some(first)
    );

    fs::remove_dir_all(root).unwrap();
}

#[test]
fn missing_trajectory_resolves_to_none_without_creating_a_record() {
    let root = temp_root("missing");
    fs::create_dir_all(&root).unwrap();
    let database = root.join("provenance.sqlite3");
    let mut registry = ProvenanceRegistry::open(&database).unwrap();

    assert_eq!(registry.resolve_published("not-published"), Ok(None));

    fs::remove_dir_all(root).unwrap();
}

#[test]
fn registry_database_is_append_only_through_sqlite_guards() {
    let root = temp_root("append-only");
    fs::create_dir_all(&root).unwrap();
    let database = root.join("provenance.sqlite3");
    let trajectory = published_trajectory(
        "trajectory-1",
        "event-store:primary",
        "conversation-1",
        1,
        1,
        "input",
        "target",
    );
    let registry = ProvenanceRegistry::open(&database).unwrap();
    registry.register_published(&trajectory).unwrap();
    drop(registry);

    let connection = Connection::open(&database).unwrap();
    assert!(connection
        .execute(
            "UPDATE published_trajectories SET source_ref = 'forged' WHERE trajectory_id = 'trajectory-1'",
            [],
        )
        .is_err());
    assert!(connection
        .execute(
            "DELETE FROM published_trajectories WHERE trajectory_id = 'trajectory-1'",
            [],
        )
        .is_err());

    fs::remove_dir_all(root).unwrap();
}

#[cfg(unix)]
#[test]
fn registry_rejects_a_symlinked_database_path() {
    use std::os::unix::fs::symlink;

    let root = temp_root("symlink");
    fs::create_dir_all(&root).unwrap();
    let target = root.join("real.sqlite3");
    let link = root.join("linked.sqlite3");
    drop(ProvenanceRegistry::open(&target).unwrap());
    symlink(&target, &link).unwrap();

    assert_eq!(
        ProvenanceRegistry::open(&link).unwrap_err(),
        ProvenanceRegistryError::InvalidPath
    );

    fs::remove_dir_all(root).unwrap();
}

#[test]
fn registry_integrity_failure_maps_to_fail_closed_resolver_error() {
    let root = temp_root("corrupt-record");
    fs::create_dir_all(&root).unwrap();
    let database = root.join("provenance.sqlite3");
    let trajectory = published_trajectory(
        "trajectory-1",
        "event-store:primary",
        "conversation-1",
        1,
        2,
        "input",
        "target",
    );
    let mut registry = ProvenanceRegistry::open(&database).unwrap();
    registry.register_published(&trajectory).unwrap();

    let connection = Connection::open(&database).unwrap();
    connection
        .pragma_update(None, "ignore_check_constraints", 1_i64)
        .unwrap();
    connection
        .execute_batch(
            "DROP TRIGGER published_trajectories_no_update;
             UPDATE published_trajectories SET payload_sha256 = 'invalid'
             WHERE trajectory_id = 'trajectory-1';",
        )
        .unwrap();
    drop(connection);

    assert_eq!(
        registry.resolve_published("trajectory-1"),
        Err(sakura_core::ProvenanceResolutionError::IntegrityFailure)
    );

    fs::remove_dir_all(root).unwrap();
}

#[test]
fn persistent_registry_is_a_real_resolver_for_streaming_dataset_import() {
    let root = temp_root("import");
    let registry_dir = root.join("registry");
    let dataset_dir = root.join("datasets");
    fs::create_dir_all(&registry_dir).unwrap();
    fs::create_dir_all(&dataset_dir).unwrap();
    let database = registry_dir.join("provenance.sqlite3");
    let trajectory = published_trajectory(
        "trajectory-1",
        "event-store:primary",
        "conversation-1",
        12,
        15,
        "write a parser",
        "implement parser",
    );

    {
        let registry = ProvenanceRegistry::open(&database).unwrap();
        registry.register_published(&trajectory).unwrap();
    }

    let mut registry = ProvenanceRegistry::open(&database).unwrap();
    let source = format!(
        "{}\n",
        input_record(
            "trajectory-1",
            "event-store:primary",
            "conversation-1",
            12,
            15,
            "write a parser",
            "implement parser"
        )
    );
    let config = DatasetConfig {
        dataset_id: "training-set".to_owned(),
        version: "1.0.0".to_owned(),
        preprocessing_revision: "registry-import-v1".to_owned(),
        seed: 11,
        train_basis_points: 8_000,
        validation_basis_points: 1_000,
        test_basis_points: 1_000,
    };

    let (published_path, manifest) = DatasetImporter::new(
        DatasetStore::new(&dataset_dir),
        config,
        DatasetImportOptions::default(),
    )
    .import(Cursor::new(source), &mut registry)
    .unwrap();

    assert_eq!(manifest.input_examples, 1);
    assert_eq!(manifest.unique_examples, 1);
    assert!(published_path.join("manifest.json").is_file());
    assert!(DatasetStore::new(&dataset_dir)
        .verify("training-set", "1.0.0")
        .is_ok());

    fs::remove_dir_all(root).unwrap();
}

#[test]
fn missing_registry_file_fails_closed_as_unavailable() {
    let root = temp_root("missing-file");
    fs::create_dir_all(&root).unwrap();
    let database = root.join("provenance.sqlite3");
    let mut registry = ProvenanceRegistry::open(&database).unwrap();
    fs::remove_file(&database).unwrap();

    assert_eq!(
        registry.resolve_published("trajectory-1"),
        Err(sakura_core::ProvenanceResolutionError::Unavailable)
    );

    fs::remove_dir_all(root).unwrap();
}

#[test]
fn registry_rejects_unknown_schema_versions_instead_of_reinitializing() {
    let root = temp_root("schema-version");
    fs::create_dir_all(&root).unwrap();
    let database = root.join("provenance.sqlite3");
    drop(ProvenanceRegistry::open(&database).unwrap());

    let connection = Connection::open(&database).unwrap();
    connection
        .pragma_update(None, "user_version", 999_i64)
        .unwrap();
    drop(connection);

    assert_eq!(
        ProvenanceRegistry::open(&database).unwrap_err(),
        ProvenanceRegistryError::UnsupportedSchemaVersion { found: 999 }
    );

    fs::remove_dir_all(root).unwrap();
}


#[test]
fn missing_registry_table_is_reported_as_integrity_failure() {
    let root = temp_root("missing-table");
    fs::create_dir_all(&root).unwrap();
    let database = root.join("provenance.sqlite3");
    let mut registry = ProvenanceRegistry::open(&database).unwrap();

    let connection = Connection::open(&database).unwrap();
    connection
        .execute_batch(
            "DROP TRIGGER published_trajectories_no_update;
             DROP TRIGGER published_trajectories_no_delete;
             DROP TABLE published_trajectories;",
        )
        .unwrap();
    drop(connection);

    assert_eq!(
        registry.resolve_published("trajectory-1"),
        Err(sakura_core::ProvenanceResolutionError::IntegrityFailure)
    );

    fs::remove_dir_all(root).unwrap();
}
