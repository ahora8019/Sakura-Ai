use sakura_core::CorpusManifest;

fn valid_manifest() -> serde_json::Value {
    serde_json::json!({
        "schema_version": 1,
        "dataset_id": "sakura.tokenizer.fa-en.candidate",
        "version": "1.0.0",
        "purpose": "tokenizer_training_and_evaluation",
        "approval_status": "approved",
        "sources": [{
            "publisher": "Example Publisher",
            "canonical_id": "archive:example:revision-1",
            "retrieved_at": "2026-12-01T10:00:00Z",
            "immutable_revision": "revision-1",
            "license_id": "CC-BY-4.0",
            "license_version": "4.0",
            "license_text_sha256": "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
            "permitted_uses": ["tokenizer_training", "tokenizer_evaluation"]
        }],
        "pipeline": {
            "id": "sakura.corpus.pipeline",
            "revision": "git:0123456789abcdef"
        },
        "partitions": {
            "train": {"path": "train.jsonl", "sha256": "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb", "records": 100},
            "validation": {"path": "validation.jsonl", "sha256": "cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc", "records": 20},
            "test": {"path": "test.jsonl", "sha256": "dddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddd", "records": 20}
        },
        "languages": {
            "fa": {"records": 70, "utf8_bytes": 7000},
            "en": {"records": 60, "utf8_bytes": 6000},
            "mixed": {"records": 10, "utf8_bytes": 1500}
        },
        "deduplication": {
            "exact_method": "sha256-utf8-v1",
            "near_duplicate_method": "reviewed-cluster-v1",
            "group_id_policy": "stable-source-document-id"
        },
        "split": {"algorithm": "group-shuffle-v1", "seed": 42},
        "privacy_screening": {
            "method": "manual-and-secret-scan-v1",
            "reviewer": "reviewer-1",
            "decision": "passed"
        },
        "approval": {
            "reviewer": "reviewer-1",
            "product_owner": "owner-1",
            "approved_at": "2026-12-02T10:00:00Z",
            "scope": "tokenizer_training_and_evaluation"
        },
        "retention_policy": "retain-until-review-2027-01-01"
    })
}

#[test]
fn accepts_a_complete_approved_manifest() {
    let json = valid_manifest().to_string();
    let manifest = CorpusManifest::parse_and_validate(&json).unwrap();
    assert_eq!(manifest.dataset_id, "sakura.tokenizer.fa-en.candidate");
    assert_eq!(manifest.total_partition_records(), 140);
}

#[test]
fn rejects_a_manifest_without_explicit_product_owner_approval() {
    let mut value = valid_manifest();
    value["approval"]["product_owner"] = serde_json::Value::String(String::new());
    let error = CorpusManifest::parse_and_validate(&value.to_string()).unwrap_err();
    assert_eq!(error.code(), "corpus_manifest.invalid_approval");
}

#[test]
fn rejects_a_non_approved_status_even_when_approval_fields_exist() {
    let mut value = valid_manifest();
    value["approval_status"] = serde_json::json!("proposed");
    let error = CorpusManifest::parse_and_validate(&value.to_string()).unwrap_err();
    assert_eq!(error.code(), "corpus_manifest.not_approved");
}

#[test]
fn rejects_malformed_sha256_fingerprints() {
    let mut value = valid_manifest();
    value["partitions"]["test"]["sha256"] = serde_json::json!("not-a-hash");
    let error = CorpusManifest::parse_and_validate(&value.to_string()).unwrap_err();
    assert_eq!(error.code(), "corpus_manifest.invalid_checksum");
}

#[test]
fn rejects_absolute_and_parent_traversal_partition_paths() {
    for path in [
        "/tmp/train.jsonl",
        "../outside.jsonl",
        "nested/../../outside.jsonl",
    ] {
        let mut value = valid_manifest();
        value["partitions"]["train"]["path"] = serde_json::json!(path);
        let error = CorpusManifest::parse_and_validate(&value.to_string()).unwrap_err();
        assert_eq!(error.code(), "corpus_manifest.invalid_partition_path");
    }
}

#[test]
fn rejects_empty_sources_and_missing_permitted_uses() {
    let mut value = valid_manifest();
    value["sources"] = serde_json::json!([]);
    let error = CorpusManifest::parse_and_validate(&value.to_string()).unwrap_err();
    assert_eq!(error.code(), "corpus_manifest.missing_sources");

    let mut value = valid_manifest();
    value["sources"][0]["permitted_uses"] = serde_json::json!([]);
    let error = CorpusManifest::parse_and_validate(&value.to_string()).unwrap_err();
    assert_eq!(error.code(), "corpus_manifest.invalid_source_rights");
}


#[test]
fn rejects_source_timestamps_that_are_not_rfc3339_utc_or_offset_values() {
    let mut value = valid_manifest();
    value["sources"][0]["retrieved_at"] = serde_json::json!("yesterday");
    let error = CorpusManifest::parse_and_validate(&value.to_string()).unwrap_err();
    assert_eq!(error.code(), "corpus_manifest.invalid_source_rights");

    let mut value = valid_manifest();
    value["approval"]["approved_at"] = serde_json::json!("2026-not-a-dateZ");
    let error = CorpusManifest::parse_and_validate(&value.to_string()).unwrap_err();
    assert_eq!(error.code(), "corpus_manifest.invalid_approval");
}

#[test]
fn rejects_unknown_fields_to_prevent_silent_policy_drift() {
    let mut value = valid_manifest();
    value["unreviewed_override"] = serde_json::json!(true);
    let error = CorpusManifest::parse_and_validate(&value.to_string()).unwrap_err();
    assert_eq!(error.code(), "corpus_manifest.invalid_json");
}

#[test]
fn rejects_legacy_synthetic_fixture_as_an_approved_corpus_manifest() {
    let legacy = include_str!("../../../data/tokenizer_eval/v0.1/manifest.json");
    let error = CorpusManifest::parse_and_validate(legacy).unwrap_err();
    assert_eq!(error.code(), "corpus_manifest.invalid_json");
}


fn sha256_hex(bytes: &[u8]) -> String {
    use sha2::{Digest, Sha256};
    format!("{:x}", Sha256::digest(bytes))
}

fn test_directory() -> std::path::PathBuf {
    let nonce = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let path = std::env::temp_dir().join(format!(
        "sakura-corpus-manifest-{}-{nonce}",
        std::process::id()
    ));
    std::fs::create_dir_all(&path).unwrap();
    path
}

fn manifest_for_partition_bytes(train: &[u8], validation: &[u8], test: &[u8]) -> CorpusManifest {
    let mut value = valid_manifest();
    value["partitions"]["train"]["sha256"] = serde_json::json!(sha256_hex(train));
    value["partitions"]["validation"]["sha256"] = serde_json::json!(sha256_hex(validation));
    value["partitions"]["test"]["sha256"] = serde_json::json!(sha256_hex(test));
    CorpusManifest::parse_and_validate(&value.to_string()).unwrap()
}

#[test]
fn verifies_partition_files_against_their_sha256_fingerprints() {
    let root = test_directory();
    let train = b"{\\"id\\":1}\\n";
    let validation = b"{\\"id\\":2}\\n";
    let test = b"{\\"id\\":3}\\n";
    std::fs::write(root.join("train.jsonl"), train).unwrap();
    std::fs::write(root.join("validation.jsonl"), validation).unwrap();
    std::fs::write(root.join("test.jsonl"), test).unwrap();

    let manifest = manifest_for_partition_bytes(train, validation, test);
    assert!(manifest.verify_partition_files(&root).is_ok());

    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn rejects_partition_content_that_does_not_match_its_manifest_checksum() {
    let root = test_directory();
    std::fs::write(root.join("train.jsonl"), b"tampered\\n").unwrap();
    std::fs::write(root.join("validation.jsonl"), b"{\\"id\\":2}\\n").unwrap();
    std::fs::write(root.join("test.jsonl"), b"{\\"id\\":3}\\n").unwrap();

    let manifest = manifest_for_partition_bytes(
        b"{\\"id\\":1}\\n",
        b"{\\"id\\":2}\\n",
        b"{\\"id\\":3}\\n",
    );
    let error = manifest.verify_partition_files(&root).unwrap_err();
    assert_eq!(error.code(), "corpus_manifest.partition_checksum_mismatch");

    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn rejects_missing_partition_files() {
    let root = test_directory();
    let manifest = manifest_for_partition_bytes(b"train\\n", b"validation\\n", b"test\\n");
    let error = manifest.verify_partition_files(&root).unwrap_err();
    assert_eq!(error.code(), "corpus_manifest.partition_file_missing");

    std::fs::remove_dir_all(root).unwrap();
}

#[cfg(unix)]
#[test]
fn rejects_symlinked_partition_files() {
    use std::os::unix::fs::symlink;

    let root = test_directory();
    let outside = root.with_extension("outside");
    std::fs::write(&outside, b"train\\n").unwrap();
    symlink(&outside, root.join("train.jsonl")).unwrap();
    std::fs::write(root.join("validation.jsonl"), b"validation\\n").unwrap();
    std::fs::write(root.join("test.jsonl"), b"test\\n").unwrap();

    let manifest = manifest_for_partition_bytes(b"train\\n", b"validation\\n", b"test\\n");
    let error = manifest.verify_partition_files(&root).unwrap_err();
    assert_eq!(error.code(), "corpus_manifest.partition_file_not_regular");

    std::fs::remove_dir_all(root).unwrap();
    std::fs::remove_file(outside).unwrap();
}
