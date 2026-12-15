use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

use sakura_core::{
    DatasetBuilder, DatasetConfig, DatasetQualityDecision, DatasetQualityError,
    DatasetQualityService, DatasetSplit, DatasetStore, GovernanceAssessment, GovernanceStatus,
    QualityStatus, TrainingExample, TrajectoryCandidate,
};
use serde_json::Value;
use sha2::{Digest, Sha256};

static NEXT_DIR: AtomicU64 = AtomicU64::new(0);

fn temp_root(label: &str) -> PathBuf {
    std::env::temp_dir().join(format!(
        "sakura-dataset-quality-{label}-{}-{}",
        std::process::id(),
        NEXT_DIR.fetch_add(1, Ordering::Relaxed)
    ))
}

fn config(dataset_id: &str, version: &str, seed: u64) -> DatasetConfig {
    DatasetConfig {
        dataset_id: dataset_id.to_owned(),
        version: version.to_owned(),
        preprocessing_revision: "quality-test-preprocessing-v1".to_owned(),
        seed,
        train_basis_points: 8_000,
        validation_basis_points: 1_000,
        test_basis_points: 1_000,
    }
}

fn example(id: &str, group: &str, input: &str, target: &str) -> TrainingExample {
    let mut candidate = TrajectoryCandidate::new(id, "coding", "code.generate", 1, 1).unwrap();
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
    TrainingExample::from_published(&candidate, group, input, target).unwrap()
}

fn publish_examples(
    root: &PathBuf,
    dataset_id: &str,
    version: &str,
    seed: u64,
    examples: Vec<TrainingExample>,
) -> DatasetStore {
    let artifact = DatasetBuilder::new(config(dataset_id, version, seed))
        .build(examples)
        .unwrap();
    let store = DatasetStore::new(root);
    store.publish(&artifact).unwrap();
    store
}

fn groups_for_split(seed: u64, split: DatasetSplit, count: usize) -> Vec<String> {
    let examples = (0..512)
        .map(|index| {
            let id = format!("probe-{index:04}");
            let group = format!("probe-group-{index:04}");
            example(
                &id,
                &group,
                &format!("probe input {index}"),
                &format!("probe target {index}"),
            )
        })
        .collect();
    let artifact = DatasetBuilder::new(config("probe-set", "1.0.0", seed))
        .build(examples)
        .unwrap();
    let bytes = artifact.split_bytes(split);
    let text = std::str::from_utf8(bytes).unwrap();
    text.lines()
        .take(count)
        .map(|line| {
            let record: Value = serde_json::from_str(line).unwrap();
            record["group_id"].as_str().unwrap().to_owned()
        })
        .collect()
}

fn first_record(path: &PathBuf) -> Value {
    let text = fs::read_to_string(path).unwrap();
    serde_json::from_str(text.lines().next().unwrap()).unwrap()
}

fn sha256_hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

#[test]
fn clean_published_version_gets_an_explicit_accepted_report() {
    let root = temp_root("accepted");
    let store = publish_examples(
        &root,
        "clean-set",
        "1.0.0",
        19,
        vec![
            example("trajectory-a", "group-a", "input a", "target a"),
            example("trajectory-b", "group-b", "input b", "target b"),
            example("trajectory-c", "group-c", "input c", "target c"),
        ],
    );
    let service = DatasetQualityService::new(store.clone());

    assert_eq!(service.decision("clean-set", "1.0.0").unwrap(), None);
    let report = service.evaluate("clean-set", "1.0.0").unwrap();

    assert_eq!(report.decision, DatasetQualityDecision::Accepted);
    assert_eq!(report.cross_split_collision_count, 0);
    assert!(report.trajectory_ids_unique);
    assert!(report.group_split_isolated);
    assert_eq!(report.dataset_id, "clean-set");
    assert_eq!(report.version, "1.0.0");
    assert_eq!(report.manifest_schema_version, "sakura.dataset-example.v1");
    assert_eq!(
        report.preprocessing_revision,
        "quality-test-preprocessing-v1"
    );
    assert_eq!(
        report.train.count + report.validation.count + report.test.count,
        3
    );
    assert_eq!(
        service.decision("clean-set", "1.0.0").unwrap(),
        Some(DatasetQualityDecision::Accepted)
    );
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn normalized_collision_between_train_and_validation_quarantines_without_mutating_data() {
    let root = temp_root("collision");
    let seed = 29;
    let train_group = groups_for_split(seed, DatasetSplit::Train, 1).remove(0);
    let validation_group = groups_for_split(seed, DatasetSplit::Validation, 1).remove(0);
    let store = publish_examples(
        &root,
        "collision-set",
        "1.0.0",
        seed,
        vec![
            example(
                "trajectory-a",
                &train_group,
                "  Hello   WORLD ",
                "  same   TARGET ",
            ),
            example(
                "trajectory-b",
                &validation_group,
                "hello world",
                "same target",
            ),
        ],
    );
    let version_path = root.join("collision-set").join("1.0.0");
    let before = [
        fs::read(version_path.join("train.jsonl")).unwrap(),
        fs::read(version_path.join("validation.jsonl")).unwrap(),
        fs::read(version_path.join("test.jsonl")).unwrap(),
        fs::read(version_path.join("manifest.json")).unwrap(),
    ];
    let report = DatasetQualityService::new(store)
        .evaluate("collision-set", "1.0.0")
        .unwrap();
    let after = [
        fs::read(version_path.join("train.jsonl")).unwrap(),
        fs::read(version_path.join("validation.jsonl")).unwrap(),
        fs::read(version_path.join("test.jsonl")).unwrap(),
        fs::read(version_path.join("manifest.json")).unwrap(),
    ];

    assert_eq!(report.decision, DatasetQualityDecision::Quarantined);
    assert_eq!(report.cross_split_collision_count, 1);
    assert_eq!(before, after);
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn exact_duplicates_removed_before_publication_are_not_cross_split_collisions() {
    let root = temp_root("deduplicated");
    let seed = 31;
    let groups = groups_for_split(seed, DatasetSplit::Train, 2);
    let store = publish_examples(
        &root,
        "deduplicated-set",
        "1.0.0",
        seed,
        vec![
            example("trajectory-a", &groups[0], "same input", "same target"),
            example("trajectory-b", &groups[1], "same input", "same target"),
        ],
    );

    let manifest = store.verify("deduplicated-set", "1.0.0").unwrap();
    assert_eq!(manifest.duplicate_examples_removed, 1);
    assert_eq!(manifest.unique_examples, 1);

    let report = DatasetQualityService::new(store)
        .evaluate("deduplicated-set", "1.0.0")
        .unwrap();
    assert_eq!(report.decision, DatasetQualityDecision::Accepted);
    assert_eq!(report.cross_split_collision_count, 0);
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn group_leakage_in_tampered_but_rechecksummed_partitions_is_quarantined() {
    let root = temp_root("group-leakage");
    let seed = 37;
    let train_group = groups_for_split(seed, DatasetSplit::Train, 1).remove(0);
    let validation_group = groups_for_split(seed, DatasetSplit::Validation, 1).remove(0);
    let store = publish_examples(
        &root,
        "leaky-set",
        "1.0.0",
        seed,
        vec![
            example("trajectory-a", &train_group, "train input", "train target"),
            example(
                "trajectory-b",
                &validation_group,
                "validation input",
                "validation target",
            ),
        ],
    );
    let version_path = root.join("leaky-set").join("1.0.0");
    let train_record = first_record(&version_path.join("train.jsonl"));
    let mut validation_record = first_record(&version_path.join("validation.jsonl"));
    validation_record["group_id"] = train_record["group_id"].clone();
    let validation_bytes = format!("{}\n", serde_json::to_string(&validation_record).unwrap());
    fs::write(version_path.join("validation.jsonl"), &validation_bytes).unwrap();

    let mut manifest: sakura_core::DatasetManifest =
        serde_json::from_slice(&fs::read(version_path.join("manifest.json")).unwrap()).unwrap();
    manifest.validation_sha256 = sha256_hex(validation_bytes.as_bytes());
    fs::write(
        version_path.join("manifest.json"),
        serde_json::to_vec_pretty(&manifest).unwrap(),
    )
    .unwrap();

    assert!(store.verify("leaky-set", "1.0.0").is_ok());
    let report = DatasetQualityService::new(store)
        .evaluate("leaky-set", "1.0.0")
        .unwrap();
    assert!(!report.group_split_isolated);
    assert_eq!(report.decision, DatasetQualityDecision::Quarantined);
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn checksum_tampering_fails_before_any_quality_decision_is_recorded() {
    let root = temp_root("checksum-tamper");
    let store = publish_examples(
        &root,
        "tampered-set",
        "1.0.0",
        41,
        vec![example("trajectory-a", "group-a", "input", "target")],
    );
    let train = root.join("tampered-set").join("1.0.0").join("train.jsonl");
    let mut bytes = fs::read(&train).unwrap();
    bytes.extend_from_slice(b"tampered\n");
    fs::write(train, bytes).unwrap();

    let service = DatasetQualityService::new(store);
    assert!(matches!(
        service.evaluate("tampered-set", "1.0.0"),
        Err(DatasetQualityError::DatasetStore(_))
    ));
    assert!(!root.join(".sakura-dataset-quality.sqlite3").exists());
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn rejection_is_terminal_and_cannot_be_changed_to_accepted() {
    let root = temp_root("reject-transition");
    let store = publish_examples(
        &root,
        "rejected-set",
        "1.0.0",
        43,
        vec![example("trajectory-a", "group-a", "input", "target")],
    );
    let service = DatasetQualityService::new(store);

    let rejected = service
        .reject("rejected-set", "1.0.0", "owner rejected this dataset")
        .unwrap();
    assert_eq!(rejected.decision, DatasetQualityDecision::Rejected);
    assert!(matches!(
        service.evaluate("rejected-set", "1.0.0"),
        Err(DatasetQualityError::InvalidTransition)
    ));
    assert_eq!(
        service.decision("rejected-set", "1.0.0").unwrap(),
        Some(DatasetQualityDecision::Rejected)
    );
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn report_bytes_and_digest_are_stable_across_repeated_evaluation() {
    let root = temp_root("stable-report");
    let store = publish_examples(
        &root,
        "stable-set",
        "1.0.0",
        47,
        vec![
            example("trajectory-a", "group-a", "input a", "target a"),
            example("trajectory-b", "group-b", "input b", "target b"),
        ],
    );
    let service = DatasetQualityService::new(store);
    let first = service.evaluate("stable-set", "1.0.0").unwrap();
    let second = service.evaluate("stable-set", "1.0.0").unwrap();

    assert_eq!(
        first.canonical_bytes().unwrap(),
        second.canonical_bytes().unwrap()
    );
    assert_eq!(first.report_sha256, second.report_sha256);
    assert_eq!(first.report_sha256.len(), 64);
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn rejection_requires_a_non_empty_reason_and_version_verification() {
    let root = temp_root("reject-invalid");
    let store = publish_examples(
        &root,
        "reason-set",
        "1.0.0",
        53,
        vec![example("trajectory-a", "group-a", "input", "target")],
    );
    let service = DatasetQualityService::new(store);
    assert_eq!(
        service.reject("reason-set", "1.0.0", "  "),
        Err(DatasetQualityError::EmptyReason)
    );
    assert_eq!(service.decision("reason-set", "1.0.0").unwrap(), None);
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn corrupted_quality_report_sidecar_never_returns_an_accepted_decision() {
    let root = temp_root("corrupt-sidecar");
    let store = publish_examples(
        &root,
        "corrupt-set",
        "1.0.0",
        59,
        vec![example("trajectory-a", "group-a", "input", "target")],
    );
    let service = DatasetQualityService::new(store);
    service.evaluate("corrupt-set", "1.0.0").unwrap();

    let database =
        rusqlite::Connection::open(root.join(".sakura-dataset-quality.sqlite3")).unwrap();
    database
        .execute_batch(
            "DROP TRIGGER dataset_quality_decisions_no_update;
             UPDATE dataset_quality_decisions
             SET report_json = x'7b7d'
             WHERE dataset_id = 'corrupt-set' AND version = '1.0.0';
             CREATE TRIGGER dataset_quality_decisions_no_update
             BEFORE UPDATE ON dataset_quality_decisions
             BEGIN
                 SELECT RAISE(ABORT, 'dataset quality decisions are immutable');
             END;",
        )
        .unwrap();

    assert!(matches!(
        service.decision("corrupt-set", "1.0.0"),
        Err(DatasetQualityError::CorruptReport)
    ));
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn rechecksummed_dataset_changes_invalidate_its_previous_quality_decision() {
    let root = temp_root("stale-report");
    let store = publish_examples(
        &root,
        "stale-set",
        "1.0.0",
        61,
        vec![example(
            "trajectory-a",
            "group-a",
            "input",
            "original target",
        )],
    );
    let service = DatasetQualityService::new(store.clone());
    assert_eq!(
        service.evaluate("stale-set", "1.0.0").unwrap().decision,
        DatasetQualityDecision::Accepted
    );

    let version_path = root.join("stale-set").join("1.0.0");
    let mut manifest: sakura_core::DatasetManifest =
        serde_json::from_slice(&fs::read(version_path.join("manifest.json")).unwrap()).unwrap();
    let (split, filename) = [
        (DatasetSplit::Train, "train.jsonl"),
        (DatasetSplit::Validation, "validation.jsonl"),
        (DatasetSplit::Test, "test.jsonl"),
    ]
    .into_iter()
    .find(|(split, _)| manifest.split_count(*split) > 0)
    .unwrap();
    let path = version_path.join(filename);
    let mut record = first_record(&path);
    record["target"] = Value::String("tampered target".to_owned());
    let bytes = format!("{}\n", serde_json::to_string(&record).unwrap());
    fs::write(&path, &bytes).unwrap();
    let digest = sha256_hex(bytes.as_bytes());
    match split {
        DatasetSplit::Train => manifest.train_sha256 = digest,
        DatasetSplit::Validation => manifest.validation_sha256 = digest,
        DatasetSplit::Test => manifest.test_sha256 = digest,
    }
    fs::write(
        version_path.join("manifest.json"),
        serde_json::to_vec_pretty(&manifest).unwrap(),
    )
    .unwrap();

    assert!(store.verify("stale-set", "1.0.0").is_ok());
    assert!(matches!(
        service.decision("stale-set", "1.0.0"),
        Err(DatasetQualityError::CorruptReport)
    ));
    fs::remove_dir_all(root).unwrap();
}
