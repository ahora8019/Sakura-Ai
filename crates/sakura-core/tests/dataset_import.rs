use std::collections::BTreeMap;
use std::fs;
use std::io::Cursor;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

use sakura_core::{
    training_payload_sha256, DatasetConfig, DatasetImportError, DatasetImportOptions,
    DatasetImporter, DatasetStore, GovernanceAssessment, GovernanceStatus,
    ProvenanceResolutionError, PublishedTrajectory, PublishedTrajectoryError,
    PublishedTrajectoryResolver, QualityStatus, TrajectoryCandidate, DatasetStoreError,
};

static NEXT_DIR: AtomicU64 = AtomicU64::new(0);

fn temp_root(label: &str) -> PathBuf {
    std::env::temp_dir().join(format!(
        "sakura-dataset-import-{label}-{}-{}",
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
    trusted_input: &str,
    trusted_target: &str,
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
        training_payload_sha256(trusted_input, trusted_target),
    )
    .unwrap()
}

#[derive(Default)]
struct Resolver {
    trajectories: BTreeMap<String, PublishedTrajectory>,
}

impl Resolver {
    fn insert(&mut self, trajectory: PublishedTrajectory) {
        self.trajectories.insert(
            trajectory.candidate().trajectory_id().to_owned(),
            trajectory,
        );
    }
}

impl PublishedTrajectoryResolver for Resolver {
    fn resolve_published(
        &mut self,
        trajectory_id: &str,
    ) -> Result<Option<PublishedTrajectory>, ProvenanceResolutionError> {
        Ok(self.trajectories.get(trajectory_id).cloned())
    }
}

fn config(dataset_id: &str, version: &str) -> DatasetConfig {
    DatasetConfig {
        dataset_id: dataset_id.to_owned(),
        version: version.to_owned(),
        preprocessing_revision: "import-test-v1".to_owned(),
        seed: 11,
        train_basis_points: 8_000,
        validation_basis_points: 1_000,
        test_basis_points: 1_000,
    }
}

fn input_record(
    trajectory_id: &str,
    group_id: &str,
    source_ref: &str,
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
fn imports_only_resolver_verified_published_trajectories_and_persists_provenance() {
    let root = temp_root("valid");
    let store = DatasetStore::new(&root);
    let mut resolver = Resolver::default();
    resolver.insert(published_trajectory(
        "trajectory-1",
        "event-store:primary",
        "conversation-1",
        12,
        15,
        "write a parser",
        "implement parser",
    ));
    let source = format!(
        "{}\n",
        input_record(
            "trajectory-1",
            "conversation-1",
            "event-store:primary",
            12,
            15,
            "write a parser",
            "implement parser"
        )
    );

    let (published_path, manifest) = DatasetImporter::new(
        store.clone(),
        config("training-set", "1.0.0"),
        DatasetImportOptions::default(),
    )
    .import(Cursor::new(source), &mut resolver)
    .unwrap();

    assert_eq!(manifest.input_examples, 1);
    assert_eq!(manifest.unique_examples, 1);
    assert_eq!(manifest.duplicate_examples_removed, 0);
    assert_eq!(manifest.schema_version, "sakura.dataset-example.v2");

    let record_path = ["train.jsonl", "validation.jsonl", "test.jsonl"]
        .into_iter()
        .map(|name| published_path.join(name))
        .find(|path| fs::metadata(path).unwrap().len() > 0)
        .unwrap();
    let value: serde_json::Value = serde_json::from_slice(&fs::read(record_path).unwrap()).unwrap();
    assert_eq!(value["trajectory_id"], "trajectory-1");
    assert_eq!(value["provenance"]["source_ref"], "event-store:primary");
    assert_eq!(
        value["provenance"]["payload_sha256"],
        training_payload_sha256("write a parser", "implement parser")
    );
    assert_eq!(value["provenance"]["event_sequence_start"], 12);
    assert_eq!(value["provenance"]["event_sequence_end"], 15);
    assert_eq!(store.verify("training-set", "1.0.0").unwrap(), manifest);

    fs::remove_dir_all(root).unwrap();
}

#[test]
fn rejects_claimed_provenance_that_does_not_match_the_authoritative_resolver() {
    let root = temp_root("mismatch");
    let store = DatasetStore::new(&root);
    let mut resolver = Resolver::default();
    resolver.insert(published_trajectory(
        "trajectory-1",
        "event-store:authoritative",
        "conversation-1",
        12,
        15,
        "question",
        "answer",
    ));
    let source = format!(
        "{}\n",
        input_record(
            "trajectory-1",
            "conversation-1",
            "event-store:forged",
            12,
            15,
            "question",
            "answer"
        )
    );

    let error = DatasetImporter::new(
        store,
        config("training-set", "1.0.0"),
        DatasetImportOptions::default(),
    )
    .import(Cursor::new(source), &mut resolver)
    .unwrap_err();

    assert_eq!(
        error,
        DatasetImportError::ProvenanceMismatch {
            field: "source_ref"
        }
    );
    assert!(!root.join("training-set").join("1.0.0").exists());
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn disk_backed_deduplication_is_order_independent_and_keeps_lowest_trajectory_id() {
    let root = temp_root("dedup");
    let store = DatasetStore::new(&root);
    let mut resolver = Resolver::default();
    resolver.insert(published_trajectory(
        "trajectory-z",
        "event-store:z",
        "conversation-z",
        20,
        22,
        "same question",
        "same answer",
    ));
    resolver.insert(published_trajectory(
        "trajectory-a",
        "event-store:a",
        "conversation-a",
        10,
        12,
        "same question",
        "same answer",
    ));

    let source = [
        input_record(
            "trajectory-z",
            "conversation-z",
            "event-store:z",
            20,
            22,
            "same question",
            "same answer",
        ),
        input_record(
            "trajectory-a",
            "conversation-a",
            "event-store:a",
            10,
            12,
            "same question",
            "same answer",
        ),
    ]
    .join("\n")
        + "\n";

    let (published_path, manifest) = DatasetImporter::new(
        store,
        config("training-set", "1.0.0"),
        DatasetImportOptions::default(),
    )
    .import(Cursor::new(source), &mut resolver)
    .unwrap();

    assert_eq!(manifest.input_examples, 2);
    assert_eq!(manifest.duplicate_examples_removed, 1);
    assert_eq!(manifest.unique_examples, 1);

    let record_path = ["train.jsonl", "validation.jsonl", "test.jsonl"]
        .into_iter()
        .map(|name| published_path.join(name))
        .find(|path| fs::metadata(path).unwrap().len() > 0)
        .unwrap();
    let value: serde_json::Value = serde_json::from_slice(&fs::read(record_path).unwrap()).unwrap();
    assert_eq!(value["trajectory_id"], "trajectory-a");
    assert_eq!(value["provenance"]["source_ref"], "event-store:a");

    fs::remove_dir_all(root).unwrap();
}

#[test]
fn duplicate_trajectory_ids_are_rejected_even_when_payloads_differ() {
    let root = temp_root("duplicate-id");
    let store = DatasetStore::new(&root);
    let mut resolver = Resolver::default();
    resolver.insert(published_trajectory(
        "trajectory-1",
        "event-store:primary",
        "conversation-1",
        12,
        15,
        "question one",
        "answer one",
    ));
    let source = [
        input_record(
            "trajectory-1",
            "conversation-1",
            "event-store:primary",
            12,
            15,
            "question one",
            "answer one",
        ),
        input_record(
            "trajectory-1",
            "conversation-1",
            "event-store:primary",
            12,
            15,
            "question two",
            "answer two",
        ),
    ]
    .join("\n")
        + "\n";

    let error = DatasetImporter::new(
        store,
        config("training-set", "1.0.0"),
        DatasetImportOptions::default(),
    )
    .import(Cursor::new(source), &mut resolver)
    .unwrap_err();

    assert_eq!(error, DatasetImportError::DuplicateTrajectoryId);
    assert!(!root.join("training-set").join("1.0.0").exists());
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn rejects_records_that_exceed_the_configured_limit_without_publishing() {
    let root = temp_root("record-limit");
    let store = DatasetStore::new(&root);
    let mut resolver = Resolver::default();
    let source = format!("{}\n", "x".repeat(256));
    let options = DatasetImportOptions {
        max_record_bytes: 64,
        ..DatasetImportOptions::default()
    };

    let error = DatasetImporter::new(store, config("training-set", "1.0.0"), options)
        .import(Cursor::new(source), &mut resolver)
        .unwrap_err();

    assert_eq!(error, DatasetImportError::RecordTooLarge { line: 1 });
    assert!(!root.join("training-set").join("1.0.0").exists());
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn refuses_to_wrap_an_unpublished_candidate_as_a_published_trajectory() {
    let candidate =
        TrajectoryCandidate::new("trajectory-1", "coding", "code.generate", 1, 2).unwrap();

    assert_eq!(
        PublishedTrajectory::new(
            candidate,
            "event-store:primary",
            "conversation-1",
            training_payload_sha256("question", "answer"),
        ),
        Err(PublishedTrajectoryError::CandidateNotPublished)
    );
}

#[test]
fn fails_closed_when_the_resolver_cannot_find_a_trajectory() {
    let root = temp_root("not-found");
    let store = DatasetStore::new(&root);
    let mut resolver = Resolver::default();
    let source = format!(
        "{}\n",
        input_record(
            "missing-trajectory",
            "conversation-1",
            "event-store:primary",
            12,
            15,
            "question",
            "answer"
        )
    );

    let error = DatasetImporter::new(
        store,
        config("training-set", "1.0.0"),
        DatasetImportOptions::default(),
    )
    .import(Cursor::new(source), &mut resolver)
    .unwrap_err();

    assert_eq!(error, DatasetImportError::CandidateNotFound);
    assert!(!root.join("training-set").join("1.0.0").exists());
    fs::remove_dir_all(root).unwrap();
}


#[cfg(unix)]
#[test]
fn streaming_import_rejects_symlinked_dataset_parent_before_reading_input() {
    use std::os::unix::fs::symlink;

    let root = temp_root("symlink-parent");
    fs::create_dir_all(&root).unwrap();
    let real_parent = root.join("real-parent");
    fs::create_dir_all(&real_parent).unwrap();
    symlink(&real_parent, root.join("training-set")).unwrap();
    let mut resolver = Resolver::default();

    let error = DatasetImporter::new(
        DatasetStore::new(&root),
        config("training-set", "1.0.0"),
        DatasetImportOptions::default(),
    )
    .import(Cursor::new(Vec::<u8>::new()), &mut resolver)
    .unwrap_err();

    assert_eq!(
        error,
        DatasetImportError::Store(DatasetStoreError::InvalidPathComponent)
    );
    assert!(!real_parent.join("1.0.0").exists());
    fs::remove_dir_all(root).unwrap();
}
