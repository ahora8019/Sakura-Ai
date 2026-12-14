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
    let mut language_counts = std::collections::BTreeMap::<String, (u64, u64)>::new();
    for body in partitions {
        for line in body.lines() {
            if let Ok(value) = serde_json::from_str::<serde_json::Value>(line) {
                if let (Some(language), Some(text)) = (
                    value.get("language").and_then(serde_json::Value::as_str),
                    value.get("text").and_then(serde_json::Value::as_str),
                ) {
                    let entry = language_counts.entry(language.to_owned()).or_default();
                    entry.0 += 1;
                    entry.1 += text.len() as u64;
                }
            }
        }
    }
    let languages: serde_json::Map<String, serde_json::Value> = language_counts
        .into_iter()
        .map(|(language, (records, utf8_bytes))| {
            (
                language,
                serde_json::json!({"records": records, "utf8_bytes": utf8_bytes}),
            )
        })
        .collect();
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
        "languages": languages,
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
    let report = manifest
        .audit_partition_contents(&root, &options())
        .unwrap();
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
    let error = manifest
        .audit_partition_contents(&root, &options())
        .unwrap_err();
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
    let error = manifest
        .audit_partition_contents(&root, &options())
        .unwrap_err();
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
    let error = manifest
        .audit_partition_contents(&root, &options())
        .unwrap_err();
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
    let error = manifest
        .audit_partition_contents(&root, &options())
        .unwrap_err();
    assert_eq!(
        error.code(),
        "corpus_manifest.language_distribution_mismatch"
    );
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn rejects_invalid_jsonl_record_and_duplicate_record_ids() {
    let (root, mut manifest) = setup([
        &format!("{}\n", record("a", "fa", "one", "g1")),
        &format!("{}\n", record("b", "fa", "two", "g2")),
        &format!("{}\n", record("c", "fa", "three", "g3")),
    ]);
    fs::write(root.join("train.jsonl"), "not-json\n").unwrap();
    manifest.partitions.train.sha256 = sha256(b"not-json\n");
    let error = manifest
        .audit_partition_contents(&root, &options())
        .unwrap_err();
    assert_eq!(error.code(), "corpus_manifest.invalid_record");
    fs::remove_dir_all(root).unwrap();

    let (root, manifest) = setup([
        &format!("{}\n", record("same", "fa", "one", "g1")),
        &format!("{}\n", record("same", "fa", "two", "g2")),
        &format!("{}\n", record("c", "fa", "three", "g3")),
    ]);
    let error = manifest
        .audit_partition_contents(&root, &options())
        .unwrap_err();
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
    let small_record_limit = CorpusAuditOptions {
        max_record_bytes: 64,
        max_index_entries: 100,
    };
    let error = manifest
        .audit_partition_contents(&root, &small_record_limit)
        .unwrap_err();
    assert_eq!(error.code(), "corpus_manifest.record_too_large");
    fs::remove_dir_all(root).unwrap();

    let (root, manifest) = setup([
        &format!("{}\n", record("a", "fa", "one", "g1")),
        &format!("{}\n", record("b", "fa", "two", "g2")),
        &format!("{}\n", record("c", "fa", "three", "g3")),
    ]);
    let small_index = CorpusAuditOptions {
        max_record_bytes: 4096,
        max_index_entries: 2,
    };
    let error = manifest
        .audit_partition_contents(&root, &small_index)
        .unwrap_err();
    assert_eq!(error.code(), "corpus_manifest.index_limit_exceeded");
    fs::remove_dir_all(root).unwrap();
}
