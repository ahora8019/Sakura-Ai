use std::fs;
use std::io::Cursor;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

use sakura_core::{
    training_payload_sha256, DatasetConfig, DatasetImportError, DatasetImportOptions,
    DatasetImporter, DatasetStore, GovernanceAssessment, GovernanceStatus,
    ProvenanceResolutionError, PublishedTrajectory, PublishedTrajectoryError,
    PublishedTrajectoryResolver, QualityStatus, TrajectoryCandidate,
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
    let record: serde_json::Value = serde_json::from_slice(&fs::read(partition).unwrap()).unwrap();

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

    let mut published_files = fs::read_dir(&path)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
        .collect::<Vec<_>>();
    published_files.sort_unstable();
    assert_eq!(
        published_files,
        [
            "manifest.json",
            "test.jsonl",
            "train.jsonl",
            "validation.jsonl"
        ]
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

#[test]
fn persisted_verification_rejects_payload_tampering_even_after_manifest_checksum_is_recomputed() {
    let root = temp_root();
    let input = "approved input";
    let target = "approved target";
    let mut resolver = Resolver(Some(published(input, target)));
    let source = format!("{}\n", input_record(input, target));
    let store = DatasetStore::new(&root);

    let (path, _) = DatasetImporter::new(store.clone(), config(), DatasetImportOptions::default())
        .import(Cursor::new(source), &mut resolver)
        .unwrap();

    let (partition_name, split, checksum_field) = [
        ("train.jsonl", "train", "train_sha256"),
        ("validation.jsonl", "validation", "validation_sha256"),
        ("test.jsonl", "test", "test_sha256"),
    ]
    .into_iter()
    .find(|(filename, _, _)| fs::metadata(path.join(filename)).unwrap().len() > 0)
    .unwrap();
    let partition_path = path.join(partition_name);

    let mut record: serde_json::Value =
        serde_json::from_slice(&fs::read(&partition_path).unwrap()).unwrap();
    record["input"] = serde_json::Value::String("tampered input".to_owned());
    let mut tampered_partition = serde_json::to_vec(&record).unwrap();
    tampered_partition.push(b'\n');
    fs::write(&partition_path, &tampered_partition).unwrap();

    use sha2::{Digest, Sha256};
    let checksum = Sha256::digest(&tampered_partition)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect::<String>();
    let manifest_path = path.join("manifest.json");
    let original_manifest: serde_json::Value =
        serde_json::from_slice(&fs::read(&manifest_path).unwrap()).unwrap();
    let original_checksum = original_manifest[checksum_field].as_str().unwrap();
    let original_field = format!("\"{checksum_field}\": \"{original_checksum}\"");
    let replacement_field = format!("\"{checksum_field}\": \"{checksum}\"");
    let manifest_text = String::from_utf8(fs::read(&manifest_path).unwrap()).unwrap();
    let updated_manifest = manifest_text.replace(&original_field, &replacement_field);
    assert_ne!(updated_manifest, manifest_text);
    fs::write(&manifest_path, updated_manifest).unwrap();

    let expected_split = match split {
        "train" => sakura_core::DatasetSplit::Train,
        "validation" => sakura_core::DatasetSplit::Validation,
        "test" => sakura_core::DatasetSplit::Test,
        _ => unreachable!("partition metadata is static"),
    };
    assert_eq!(
        store.verify("payload-check", "1.0.0"),
        Err(sakura_core::DatasetStoreError::InvalidJsonlRecord {
            split: expected_split
        })
    );

    fs::remove_dir_all(root).unwrap();
}


#[test]
fn generated_provenance_record_obeys_the_same_record_size_limit_as_input() {
    let root = temp_root();
    let input = "approved input";
    let target = "approved target";
    let mut resolver = Resolver(Some(published(input, target)));
    let input_line = format!("{}\n", input_record(input, target));
    let options = DatasetImportOptions {
        max_record_bytes: input_line.len(),
        ..DatasetImportOptions::default()
    };

    let error = DatasetImporter::new(DatasetStore::new(&root), config(), options)
        .import(Cursor::new(input_line), &mut resolver)
        .unwrap_err();

    assert_eq!(error, DatasetImportError::RecordTooLarge { line: 1 });
    assert!(!root.join("payload-check").join("1.0.0").exists());
    fs::remove_dir_all(root).unwrap();
}

struct FailingResolver(ProvenanceResolutionError);

impl PublishedTrajectoryResolver for FailingResolver {
    fn resolve_published(
        &mut self,
        _trajectory_id: &str,
    ) -> Result<Option<PublishedTrajectory>, ProvenanceResolutionError> {
        Err(self.0)
    }
}

#[test]
fn resolver_unavailability_and_integrity_failures_are_distinct_and_fail_closed() {
    let cases = [
        (
            ProvenanceResolutionError::Unavailable,
            DatasetImportError::ResolverUnavailable,
        ),
        (
            ProvenanceResolutionError::IntegrityFailure,
            DatasetImportError::ProvenanceIntegrityFailure,
        ),
    ];

    for (resolver_error, expected_error) in cases {
        let root = temp_root();
        let source = format!(
            "{}\n",
            input_record("approved input", "approved target")
        );
        let mut resolver = FailingResolver(resolver_error);

        let error = DatasetImporter::new(
            DatasetStore::new(&root),
            config(),
            DatasetImportOptions::default(),
        )
        .import(Cursor::new(source), &mut resolver)
        .unwrap_err();

        assert_eq!(error, expected_error);
        assert!(!root.join("payload-check").join("1.0.0").exists());
        fs::remove_dir_all(root).unwrap();
    }
}
