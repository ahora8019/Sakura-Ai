use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

use sakura_core::{CorpusAuditOptions, CorpusManifest};
use sha2::{Digest, Sha256};

static NEXT_DIR: AtomicU64 = AtomicU64::new(0);

fn temp_root() -> PathBuf {
    std::env::temp_dir().join(format!(
        "sakura-corpus-audit-{}-{}",
        std::process::id(),
        NEXT_DIR.fetch_add(1, Ordering::Relaxed)
    ))
}

fn sha256(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

fn record(id: &str, language: &str, text: &str, group_id: &str) -> String {
    serde_json::json!({
        "id": id,
        "language": language,
        "text": text,
        "group_id": group_id
    })
    .to_string()
}

fn setup(partitions: [&str; 3]) -> (PathBuf, CorpusManifest) {
    let root = temp_root();
    fs::create_dir_all(&root).unwrap();
    let names = ["train.jsonl", "validation.jsonl", "test.jsonl"];
    let mut metadata = Vec::new();
    for (name, body) in names.iter().zip(partitions) {
        fs::write(root.join(name), body).unwrap();
        metadata.push(serde_json::json!({
            "path": name,
            "sha256": sha256(body.as_bytes()),
            "records": body.lines().count()
        }));
    }
    let train_records = partitions[0].lines().count() as u64;
    let validation_records = partitions[1].lines().count() as u64;
    let test_records = partitions[2].lines().count() as u64;
    let manifest = serde_json::json!({
        "schema_version": 1,
        "dataset_id": "sakura.tokenizer.audit-test",
        "version": "1.0.0",
        "purpose": "tokenizer_training_and_evaluation",
        "approval_status": "approved",
        "sources": [{
            "publisher": "Fixture",
            "canonical_id": "fixture:1",
            "retrieved_at": "2026-12-01T10:00:00Z",
            "immutable_revision": "1",
            "license_id": "internal",
            "license_version": "1",
            "license_text_sha256": "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
            "permitted_uses": ["tokenizer_training", "tokenizer_evaluation"]
        }],
        "pipeline": {"id": "test", "revision": "test-1"},
        "partitions": {
            "train": metadata[0],
            "validation": metadata[1],
            "test": metadata[2]
        },
        "languages": {
            "fa": {"records": train_records + validation_records + test_records, "utf8_bytes": 100}
        },
        "deduplication": {
            "exact_method": "sha256-utf8-v1",
            "near_duplicate_method": "not-run",
            "group_id_policy": "stable-group-id"
        },
        "split": {"algorithm": "group-shuffle-v1", "seed": 42},
        "privacy_screening": {"method": "manual-v1", "reviewer": "reviewer", "decision": "passed"},
        "approval": {
            "reviewer": "reviewer",
            "product_owner": "owner",
            "approved_at": "2026-12-02T10:00:00Z",
            "scope": "tokenizer_training_and_evaluation"
        },
        "retention_policy": "retain-until-review"
    });
    let parsed = CorpusManifest::parse_and_validate(&manifest.to_string()).unwrap();
    (root, parsed)
}

fn options() -> CorpusAuditOptions {
    CorpusAuditOptions {
        max_record_bytes: 4096,
        max_index_entries: 100,
    }
}

#[test]
fn accepts_disjoint_records_and_returns_content_derived_counts() {
    let (root, manifest) = setup([
        &format!("{}\n", record("a", "fa", "سلام", "g1")),
        &format!("{}\n", record("b", "fa", "hello", "g2")),
        &format!("{}\n", record("c", "fa", "world", "g3")),
    ]);
    let report = manifest.audit_partition_contents(&root, &options()).unwrap();
    assert_eq!(report.total_records, 3);
    assert_eq!(report.by_language["fa"].records, 3);
    assert_eq!(report.by_language["fa"].utf8_bytes, "سلام".len() as u64 + 10);
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn rejects_exact_text_duplicates_even_when_record_ids_differ() {
    let duplicate = record("a", "fa", "same text", "g1");
    let (root, manifest) = setup([
        &format!("{duplicate}\n"),
        &format!("{}\n", record("b", "fa", "same text", "g2")),
        &format!("{}\n", record("c", "fa", "other", "g3")),
    ]);
    let error = manifest.audit_partition_contents(&root, &options()).unwrap_err();
    assert_eq!(error.code(), "corpus_manifest.duplicate_content");
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn rejects_group_ids_spanning_multiple_partitions() {
    let (root, manifest) = setup([
        &format!("{}\n", record("a", "fa", "one", "shared")),
        &format!("{}\n", record("b", "fa", "two", "shared")),
        &format!("{}\n", record("c", "fa", "three", "g3")),
    ]);
    let error = manifest.audit_partition_contents(&root, &options()).unwrap_err();
    assert_eq!(error.code(), "corpus_manifest.group_leakage");
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn rejects_manifest_record_count_mismatch() {
    let (root, mut manifest) = setup([
        &format!("{}\n", record("a", "fa", "one", "g1")),
        &format!("{}\n", record("b", "fa", "two", "g2")),
        &format!("{}\n", record("c", "fa", "three", "g3")),
    ]);
    manifest.partitions.train.records = 2;
    let error = manifest.audit_partition_contents(&root, &options()).unwrap_err();
    assert_eq!(error.code(), "corpus_manifest.record_count_mismatch");
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn rejects_language_distribution_mismatch() {
    let (root, mut manifest) = setup([
        &format!("{}\n", record("a", "fa", "one", "g1")),
        &format!("{}\n", record("b", "en", "two", "g2")),
        &format!("{}\n", record("c", "fa", "three", "g3")),
    ]);
    manifest.languages.get_mut("fa").unwrap().records = 3;
    let error = manifest.audit_partition_contents(&root, &options()).unwrap_err();
    assert_eq!(error.code(), "corpus_manifest.language_distribution_mismatch");
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn rejects_invalid_jsonl_record_and_duplicate_record_ids() {
    let (root, manifest) = setup([
        "not-json\n",
        &format!("{}\n", record("b", "fa", "two", "g2")),
        &format!("{}\n", record("c", "fa", "three", "g3")),
    ]);
    let error = manifest.audit_partition_contents(&root, &options()).unwrap_err();
    assert_eq!(error.code(), "corpus_manifest.invalid_record");
    fs::remove_dir_all(root).unwrap();

    let (root, manifest) = setup([
        &format!("{}\n", record("same", "fa", "one", "g1")),
        &format!("{}\n", record("same", "fa", "two", "g2")),
        &format!("{}\n", record("c", "fa", "three", "g3")),
    ]);
    let error = manifest.audit_partition_contents(&root, &options()).unwrap_err();
    assert_eq!(error.code(), "corpus_manifest.duplicate_record_id");
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn enforces_record_and_index_limits() {
    let long = record("a", "fa", &"x".repeat(200), "g1");
    let (root, manifest) = setup([
        &format!("{long}\n"),
        &format!("{}\n", record("b", "fa", "two", "g2")),
        &format!("{}\n", record("c", "fa", "three", "g3")),
    ]);
    let small_record_limit = CorpusAuditOptions { max_record_bytes: 64, max_index_entries: 100 };
    let error = manifest.audit_partition_contents(&root, &small_record_limit).unwrap_err();
    assert_eq!(error.code(), "corpus_manifest.record_too_large");
    fs::remove_dir_all(root).unwrap();

    let (root, manifest) = setup([
        &format!("{}\n", record("a", "fa", "one", "g1")),
        &format!("{}\n", record("b", "fa", "two", "g2")),
        &format!("{}\n", record("c", "fa", "three", "g3")),
    ]);
    let small_index = CorpusAuditOptions { max_record_bytes: 4096, max_index_entries: 2 };
    let error = manifest.audit_partition_contents(&root, &small_index).unwrap_err();
    assert_eq!(error.code(), "corpus_manifest.index_limit_exceeded");
    fs::remove_dir_all(root).unwrap();
}
