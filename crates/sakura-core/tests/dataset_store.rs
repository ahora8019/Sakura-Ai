use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

use sakura_core::{
    DatasetBuilder, DatasetConfig, DatasetSplit, DatasetStore, DatasetStoreError,
    EligibilityStatus, GovernanceAssessment, GovernanceStatus, QualityStatus, TrainingExample,
    TrajectoryCandidate,
};

static NEXT_DIR: AtomicU64 = AtomicU64::new(0);

fn temp_root(label: &str) -> PathBuf {
    std::env::temp_dir().join(format!(
        "sakura-dataset-store-{label}-{}-{}",
        std::process::id(),
        NEXT_DIR.fetch_add(1, Ordering::Relaxed)
    ))
}

fn artifact(dataset_id: &str, version: &str) -> sakura_core::DatasetArtifact {
    let mut candidate =
        TrajectoryCandidate::new("trajectory-1", "synthetic", "test", 1, 1).unwrap();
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
    assert_eq!(candidate.status(), EligibilityStatus::Published);

    let example =
        TrainingExample::from_published(&candidate, "group-1", "question", "answer").unwrap();
    DatasetBuilder::new(DatasetConfig {
        dataset_id: dataset_id.to_owned(),
        version: version.to_owned(),
        preprocessing_revision: "test-v1".to_owned(),
        seed: 7,
        train_basis_points: 8_000,
        validation_basis_points: 1_000,
        test_basis_points: 1_000,
    })
    .build(vec![example])
    .unwrap()
}

#[test]
fn publishes_verified_immutable_dataset_directory() {
    let root = temp_root("publish");
    let artifact = artifact("synthetic-set", "1.0.0");

    let published = DatasetStore::new(&root).publish(&artifact).unwrap();

    assert_eq!(published, root.join("synthetic-set").join("1.0.0"));
    assert_eq!(
        fs::read(published.join("manifest.json")).unwrap(),
        artifact.manifest_json()
    );
    assert_eq!(
        fs::read(published.join("train.jsonl")).unwrap(),
        artifact.split_bytes(DatasetSplit::Train)
    );
    assert_eq!(
        fs::read(published.join("validation.jsonl")).unwrap(),
        artifact.split_bytes(DatasetSplit::Validation)
    );
    assert_eq!(
        fs::read(published.join("test.jsonl")).unwrap(),
        artifact.split_bytes(DatasetSplit::Test)
    );

    fs::remove_dir_all(root).unwrap();
}

#[test]
fn refuses_to_overwrite_an_existing_published_version() {
    let root = temp_root("immutable");
    let artifact = artifact("synthetic-set", "1.0.0");
    let store = DatasetStore::new(&root);

    store.publish(&artifact).unwrap();
    assert_eq!(
        store.publish(&artifact),
        Err(DatasetStoreError::VersionAlreadyExists)
    );

    fs::remove_dir_all(root).unwrap();
}

#[test]
fn rejects_path_traversal_in_dataset_identity() {
    let root = temp_root("traversal");
    let artifact = artifact("../outside", "1.0.0");

    assert_eq!(
        DatasetStore::new(&root).publish(&artifact),
        Err(DatasetStoreError::InvalidPathComponent)
    );
    assert!(!root.parent().unwrap().join("outside").exists());
}

#[test]
fn dataset_store_error_codes_are_stable_for_all_io_operations() {
    let cases = [
        ("create_root", "dataset_store.create_root_failed"),
        ("create_parent", "dataset_store.create_parent_failed"),
        ("create_staging", "dataset_store.create_staging_failed"),
        ("create_file", "dataset_store.create_file_failed"),
        ("write_file", "dataset_store.write_file_failed"),
        ("sync_file", "dataset_store.sync_file_failed"),
        ("sync_staging", "dataset_store.sync_staging_failed"),
        ("publish", "dataset_store.publish_failed"),
        ("read_manifest", "dataset_store.read_manifest_failed"),
        ("read_split", "dataset_store.read_split_failed"),
        ("unknown", "dataset_store.io_failed"),
    ];

    for (operation, expected) in cases {
        assert_eq!(
            DatasetStoreError::Io { operation }.code(),
            expected,
            "unexpected error code for operation {operation}"
        );
    }
}

#[test]
fn verifies_a_published_dataset_and_returns_its_manifest() {
    let root = temp_root("verify");
    let artifact = artifact("synthetic-set", "1.0.0");
    let store = DatasetStore::new(&root);
    store.publish(&artifact).unwrap();

    let manifest = store.verify("synthetic-set", "1.0.0").unwrap();

    assert_eq!(manifest, *artifact.manifest());
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn detects_partition_tampering_after_publication() {
    let root = temp_root("tamper");
    let artifact = artifact("synthetic-set", "1.0.0");
    let store = DatasetStore::new(&root);
    let published = store.publish(&artifact).unwrap();

    fs::write(published.join("train.jsonl"), b"tampered\\n").unwrap();

    assert_eq!(
        store.verify("synthetic-set", "1.0.0"),
        Err(DatasetStoreError::ChecksumMismatch {
            split: DatasetSplit::Train
        })
    );
    fs::remove_dir_all(root).unwrap();
}

#[cfg(unix)]
#[test]
fn rejects_symlinked_partition_during_verification() {
    use std::os::unix::fs::symlink;

    let root = temp_root("symlink");
    let artifact = artifact("synthetic-set", "1.0.0");
    let store = DatasetStore::new(&root);
    let published = store.publish(&artifact).unwrap();
    let outside = root.join("outside.jsonl");
    fs::write(&outside, b"external data").unwrap();

    fs::remove_file(published.join("train.jsonl")).unwrap();
    symlink(&outside, published.join("train.jsonl")).unwrap();

    assert_eq!(
        store.verify("synthetic-set", "1.0.0"),
        Err(DatasetStoreError::InvalidPathComponent)
    );
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn streaming_verification_enforces_a_per_record_memory_bound() {
    let root = temp_root("streaming-bound");
    let artifact = artifact("synthetic-set", "1.0.0");
    let store = DatasetStore::new(&root);
    store.publish(&artifact).unwrap();

    assert_eq!(
        store.verify_streaming("synthetic-set", "1.0.0", 8),
        Err(DatasetStoreError::RecordTooLarge {
            split: DatasetSplit::Train
        })
    );

    fs::remove_dir_all(root).unwrap();
}

#[test]
fn streaming_verification_rejects_malformed_jsonl_records() {
    let root = temp_root("streaming-malformed");
    let artifact = artifact("synthetic-set", "1.0.0");
    let store = DatasetStore::new(&root);
    let published = store.publish(&artifact).unwrap();
    let train = published.join("train.jsonl");

    // Keep the manifest checksum consistent so this exercises record parsing,
    // not merely the integrity check.
    let malformed = b"{not-json}\n";
    fs::write(&train, malformed).unwrap();
    let manifest_path = published.join("manifest.json");
    let mut manifest = String::from_utf8(fs::read(&manifest_path).unwrap()).unwrap();
    let digest = {
        use sha2::{Digest, Sha256};
        let bytes = Sha256::digest(malformed);
        bytes
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect::<String>()
    };
    let old_field = format!("\"train_sha256\": \"{}\"", artifact.manifest().train_sha256);
    let new_field = format!("\"train_sha256\": \"{digest}\"");
    manifest = manifest.replace(&old_field, &new_field);
    fs::write(&manifest_path, manifest).unwrap();

    assert_eq!(
        store.verify_streaming("synthetic-set", "1.0.0", 1024),
        Err(DatasetStoreError::InvalidJsonlRecord {
            split: DatasetSplit::Train
        })
    );

    fs::remove_dir_all(root).unwrap();
}

#[test]
fn streaming_verification_rejects_records_without_jsonl_terminators() {
    let root = temp_root("streaming-no-terminator");
    let artifact = artifact("synthetic-set", "1.0.0");
    let store = DatasetStore::new(&root);
    let published = store.publish(&artifact).unwrap();
    let train = published.join("train.jsonl");
    let mut bytes = fs::read(&train).unwrap();
    if bytes.last() == Some(&b'\n') {
        bytes.pop();
    }
    fs::write(&train, &bytes).unwrap();

    // Keep the manifest consistent so the missing terminator is the failure.
    let manifest_path = published.join("manifest.json");
    let mut manifest = String::from_utf8(fs::read(&manifest_path).unwrap()).unwrap();
    let digest = {
        use sha2::{Digest, Sha256};
        let digest = Sha256::digest(&bytes);
        digest
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect::<String>()
    };
    let old_field = format!("\"train_sha256\": \"{}\"", artifact.manifest().train_sha256);
    let new_field = format!("\"train_sha256\": \"{digest}\"");
    manifest = manifest.replace(&old_field, &new_field);
    fs::write(&manifest_path, manifest).unwrap();

    assert_eq!(
        store.verify_streaming("synthetic-set", "1.0.0", 1024 * 1024),
        Err(DatasetStoreError::InvalidJsonlRecord {
            split: DatasetSplit::Train
        })
    );

    fs::remove_dir_all(root).unwrap();
}

#[test]
fn streaming_verification_accepts_valid_records_and_checks_the_manifest() {
    let root = temp_root("streaming-valid");
    let artifact = artifact("synthetic-set", "1.0.0");
    let store = DatasetStore::new(&root);
    store.publish(&artifact).unwrap();

    let manifest = store
        .verify_streaming("synthetic-set", "1.0.0", 1024 * 1024)
        .unwrap();

    assert_eq!(manifest, *artifact.manifest());
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn streaming_verification_error_codes_are_stable() {
    assert_eq!(
        DatasetStoreError::RecordTooLarge {
            split: DatasetSplit::Train
        }
        .code(),
        "dataset_store.record_too_large"
    );
    assert_eq!(
        DatasetStoreError::InvalidJsonlRecord {
            split: DatasetSplit::Validation
        }
        .code(),
        "dataset_store.invalid_jsonl_record"
    );
}


#[cfg(unix)]
#[test]
fn rejects_symlinked_dataset_parent_during_publication() {
    use std::os::unix::fs::symlink;

    let root = temp_root("symlink-parent");
    fs::create_dir_all(&root).unwrap();
    let real_parent = root.join("real-parent");
    fs::create_dir_all(&real_parent).unwrap();
    symlink(&real_parent, root.join("synthetic-set")).unwrap();

    let result = DatasetStore::new(&root).publish(&artifact("synthetic-set", "1.0.0"));

    assert_eq!(result, Err(DatasetStoreError::InvalidPathComponent));
    assert!(!real_parent.join("1.0.0").exists());
    fs::remove_dir_all(root).unwrap();
}
