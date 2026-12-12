use std::collections::BTreeMap;
use std::fs;
use std::io::Cursor;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

use sakura_core::{
    training_payload_sha256, DatasetConfig, DatasetImportError, DatasetImportOptions,
    DatasetImporter, DatasetStore, GovernanceAssessment, GovernanceStatus,
    ProvenanceResolutionError, PublishedTrajectory, PublishedTrajectoryError,\n    PublishedTrajectoryResolver, QualityStatus,
    TrajectoryCandidate,
};

static NEXT_DIR: AtomicU64 = AtomicU64::new(0);

fn temp_root() -> PathBuf {
    std::env::temp_dir().join(format!(
        "sakura-dataset-import-payload-{}-{}",
        std::process::id(),
        NEXT_DIR.fetch_add(1, Ordering::Relaxed)
    ))
}

fn published(input: &str, target: &str) -> PublishedTrajectory {
    let mut candidate =
        TrajectoryCandidate::new("trajectory-1", "coding", "code.generate", 4, 8).unwrap();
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
        "event-store:primary",
        "conversation-1",
        training_payload_sha256(input, target),
    )
    .unwrap()
}

#[derive(Default)]
struct Resolver(Option<PublishedTrajectory>);

impl PublishedTrajectoryResolver for Resolver {
    fn resolve_published(
        &mut self,
        trajectory_id: &str,
    ) -> Result<Option<PublishedTrajectory>, ProvenanceResolutionError> {
        Ok(self
            .0
            .as_ref()
            .filter(|value| value.candidate().trajectory_id() == trajectory_id)
            .cloned())
    }
}

fn input_record(input: &str, target: &str) -> String {
    serde_json::json!({
        "schema_version": "sakura.learning-import.v1",
        "trajectory_id": "trajectory-1",
        "group_id": "conversation-1",
        "task_type": "coding",
        "requested_capability": "code.generate",
        "source_ref": "event-store:primary",
        "event_sequence_start": 4,
        "event_sequence_end": 8,
        "input": input,
        "target": target
    })
    .to_string()
}

fn config() -> DatasetConfig {
    DatasetConfig {
        dataset_id: "payload-check".to_owned(),
        version: "1.0.0".to_owned(),
        preprocessing_revision: "test-v1".to_owned(),
        seed: 1,
        train_basis_points: 8_000,
        validation_basis_points: 1_000,
        test_basis_points: 1_000,
    }
}

#[test]
fn digest_is_unambiguous_for_different_input_target_boundaries() {
    assert_ne!(
        training_payload_sha256("ab", "c"),
        training_payload_sha256("a", "bc")
    );
}

#[test]
fn payload_tampering_is_rejected_before_publication() {
    let root = temp_root();
    let mut resolver = Resolver(Some(published("approved input", "approved target")));
    let source = format!("{}\n", input_record("altered input", "altered target"));

    let error = DatasetImporter::new(
        DatasetStore::new(&root),
        config(),
        DatasetImportOptions::default(),
    )
    .import(Cursor::new(source), &mut resolver)
    .unwrap_err();

    assert_eq!(
        error,
        DatasetImportError::ProvenanceMismatch {
            field: "payload_sha256"
        }
    );
    assert!(!root.join("payload-check").join("1.0.0").exists());
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn verified_payload_digest_is_persisted_in_dataset_provenance() {
    let root = temp_root();
    let input = "approved input";
    let target = "approved target";
    let mut resolver = Resolver(Some(published(input, target)));
    let source = format!("{}\n", input_record(input, target));

    let (path, manifest) = DatasetImporter::new(
        DatasetStore::new(&root),
        config(),
        DatasetImportOptions::default(),
    )
    .import(Cursor::new(source), &mut resolver)
    .unwrap();

    let partition = ["train.jsonl", "validation.jsonl", "test.jsonl"]
        .into_iter()
        .map(|name| path.join(name))
        .find(|file| fs::metadata(file).unwrap().len() > 0)
        .unwrap();
    let record: serde_json::Value =
        serde_json::from_slice(&fs::read(partition).unwrap()).unwrap();

    assert_eq!(
        record["provenance"]["payload_sha256"],
        training_payload_sha256(input, target)
    );
    assert_eq!(
        DatasetStore::new(&root)
            .verify("payload-check", "1.0.0")
            .unwrap(),
        manifest
    );
    fs::remove_dir_all(root).unwrap();
}


#[test]
fn published_trajectory_rejects_non_sha256_payload_digest() {
    let mut candidate =
        TrajectoryCandidate::new("trajectory-1", "coding", "code.generate", 4, 8).unwrap();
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

    assert_eq!(
        PublishedTrajectory::new(
            candidate,
            "event-store:primary",
            "conversation-1",
            "not-a-sha256-digest"
        ),
        Err(PublishedTrajectoryError::InvalidPayloadDigest)
    );
}
