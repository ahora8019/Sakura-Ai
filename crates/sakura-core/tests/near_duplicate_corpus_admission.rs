use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

use sakura_core::{
    CorpusAuditOptions, CorpusManifest, CorpusNearDuplicateAuditOptions, NearDuplicateConfig,
    NearDuplicateReviewLedger, ReviewOutcome,
};
use sha2::{Digest, Sha256};

static NEXT_DIR: AtomicU64 = AtomicU64::new(0);

fn temp_root() -> PathBuf {
    std::env::temp_dir().join(format!(
        "sakura-near-duplicate-admission-{}-{}",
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
        "dataset_id": "sakura.tokenizer.near-duplicate-admission-test",
        "version": "1.0.0",
        "purpose": "tokenizer_training_and_evaluation",
        "approval_status": "approved",
        "sources": [{
            "publisher": "Fixture",
            "canonical_id": "fixture:near-duplicate",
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
            "near_duplicate_method": "sakura.char5-minhash-lsh-jaccard@0.1.0",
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

fn options() -> CorpusNearDuplicateAuditOptions {
    CorpusNearDuplicateAuditOptions {
        content: CorpusAuditOptions {
            max_record_bytes: 4096,
            max_index_entries: 100,
        },
        detector: NearDuplicateConfig {
            max_record_bytes: 4096,
            max_total_input_bytes: 32_768,
            max_shingles_per_record: 4096,
            max_total_shingles: 16_384,
            max_candidate_pairs: 128,
            max_index_entries: 1600,
        },
        max_total_text_bytes: 32_768,
    }
}

fn long_seed() -> String {
    (0..20)
        .map(|index| {
            format!(
                "Sakura corpus record {index} contains reliable tokenizer examples with stable Rust processing and reviewed provenance."
            )
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn fixture(group_a: &str, group_b: &str) -> (PathBuf, CorpusManifest) {
    let original = long_seed();
    let edited = original.replacen("reliable", "robust", 1);
    let train = format!(
        "{}\n{}\n",
        record("near-a", "en", &original, group_a),
        record("near-b", "en", &edited, group_b)
    );
    let (root, manifest) = setup([
        &train,
        &format!(
            "{}\n",
            record(
                "validation",
                "en",
                "short validation sample",
                "g-validation"
            )
        ),
        &format!("{}\n", record("test", "en", "short test sample", "g-test")),
    ]);
    (root, manifest)
}

fn reviewed_ledger(manifest: &CorpusManifest, outcome: ReviewOutcome) -> NearDuplicateReviewLedger {
    let mut ledger = NearDuplicateReviewLedger::new();
    ledger
        .bind_to_corpus_fingerprint(manifest.near_duplicate_review_fingerprint())
        .unwrap();
    ledger
        .record_review(
            "near-a",
            "near-b",
            outcome,
            "human-reviewer",
            "2026-12-10T10:00:00Z",
        )
        .unwrap();
    ledger
}

#[test]
fn admits_corpus_only_after_confirmed_pair_shares_one_group_id() {
    let (root, manifest) = fixture("same-source", "same-source");
    let report = manifest
        .audit_partition_near_duplicates(
            &root,
            &options(),
            &reviewed_ledger(&manifest, ReviewOutcome::ConfirmedRelated),
        )
        .unwrap();

    assert_eq!(report.content.total_records, 4);
    assert_eq!(report.near_duplicates.pairs.len(), 1);
    assert_eq!(
        report.near_duplicates.pairs[0].review,
        ReviewOutcome::ConfirmedRelated
    );
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn unresolved_candidate_blocks_corpus_admission() {
    let (root, manifest) = fixture("same-source", "same-source");
    let mut empty_ledger = NearDuplicateReviewLedger::new();
    empty_ledger
        .bind_to_corpus_fingerprint(manifest.near_duplicate_review_fingerprint())
        .unwrap();
    let error = manifest
        .audit_partition_near_duplicates(&root, &options(), &empty_ledger)
        .unwrap_err();

    assert_eq!(
        error.code(),
        "corpus_manifest.near_duplicate_review_required"
    );
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn confirmed_related_pair_requires_preassigned_shared_group_id() {
    let (root, manifest) = fixture("source-a", "source-b");
    let error = manifest
        .audit_partition_near_duplicates(
            &root,
            &options(),
            &reviewed_ledger(&manifest, ReviewOutcome::ConfirmedRelated),
        )
        .unwrap_err();

    assert_eq!(
        error.code(),
        "corpus_manifest.near_duplicate_group_mismatch"
    );
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn distinct_review_keeps_records_separate_and_allows_admission() {
    let (root, manifest) = fixture("source-a", "source-b");
    let report = manifest
        .audit_partition_near_duplicates(
            &root,
            &options(),
            &reviewed_ledger(&manifest, ReviewOutcome::Distinct),
        )
        .unwrap();

    assert_eq!(
        report.near_duplicates.pairs[0].review,
        ReviewOutcome::Distinct
    );
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn rejects_stale_review_pairs_and_incompatible_ledger_versions() {
    let (root, manifest) = fixture("same-source", "same-source");
    let mut stale = NearDuplicateReviewLedger::new();
    stale
        .bind_to_corpus_fingerprint(manifest.near_duplicate_review_fingerprint())
        .unwrap();
    stale
        .record_review(
            "not-present",
            "also-not-present",
            ReviewOutcome::Distinct,
            "human-reviewer",
            "2026-12-10T10:00:00Z",
        )
        .unwrap();
    let error = manifest
        .audit_partition_near_duplicates(&root, &options(), &stale)
        .unwrap_err();
    assert_eq!(
        error.code(),
        "corpus_manifest.near_duplicate_unknown_review"
    );

    let mut incompatible = reviewed_ledger(&manifest, ReviewOutcome::ConfirmedRelated);
    incompatible.version = "9.9.9".to_owned();
    let error = manifest
        .audit_partition_near_duplicates(&root, &options(), &incompatible)
        .unwrap_err();
    assert_eq!(
        error.code(),
        "corpus_manifest.near_duplicate_review_method_mismatch"
    );
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn review_ledger_is_serializable_and_rejects_duplicate_pair_decisions() {
    let (root, manifest) = fixture("same-source", "same-source");
    let mut ledger = reviewed_ledger(&manifest, ReviewOutcome::Distinct);
    let json = serde_json::to_string(&ledger).unwrap();
    let decoded: NearDuplicateReviewLedger = serde_json::from_str(&json).unwrap();
    assert_eq!(decoded, ledger);

    assert_eq!(
        ledger
            .record_review(
                "near-b",
                "near-a",
                ReviewOutcome::ConfirmedRelated,
                "another-reviewer",
                "2026-12-11T10:00:00Z",
            )
            .unwrap_err()
            .code(),
        "near_duplicate.duplicate_review"
    );
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn rejects_review_ledger_when_partition_content_changes() {
    let (root, manifest) = fixture("same-source", "same-source");
    let ledger = reviewed_ledger(&manifest, ReviewOutcome::ConfirmedRelated);
    let changed = long_seed().replacen("reliable", "credible", 1);
    let changed_pair = format!(
        "{}\n{}\n",
        record("near-a", "en", &changed, "same-source"),
        record(
            "near-b",
            "en",
            &long_seed().replacen("reliable", "robust", 1),
            "same-source"
        )
    );
    fs::write(root.join("train.jsonl"), &changed_pair).unwrap();

    let mut changed_manifest = manifest.clone();
    changed_manifest.partitions.train.sha256 = sha256(changed_pair.as_bytes());
    let error = changed_manifest
        .audit_partition_near_duplicates(&root, &options(), &ledger)
        .unwrap_err();
    assert_eq!(
        error.code(),
        "corpus_manifest.near_duplicate_review_corpus_mismatch"
    );
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn aggregate_text_limit_fails_closed_before_detector_allocation() {
    let (root, manifest) = fixture("same-source", "same-source");
    let mut bounded = options();
    bounded.max_total_text_bytes = 16;
    let mut ledger = NearDuplicateReviewLedger::new();
    ledger
        .bind_to_corpus_fingerprint(manifest.near_duplicate_review_fingerprint())
        .unwrap();

    let error = manifest
        .audit_partition_near_duplicates(&root, &bounded, &ledger)
        .unwrap_err();
    assert_eq!(
        error.code(),
        "corpus_manifest.near_duplicate_audit_limit_exceeded"
    );
    fs::remove_dir_all(root).unwrap();
}
