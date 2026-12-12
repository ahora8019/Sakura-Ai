use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use sakura_core::{
    EvidenceStatus, GovernanceEvidence, GovernanceEvidenceResolver, SqliteAuthorityStore,
    SourceAuthorityError, TrustedSourceRecord, TrustedSourceResolver,
};

static NEXT_DIR: AtomicU64 = AtomicU64::new(0);

fn temp_root() -> PathBuf {
    std::env::temp_dir().join(format!(
        "sakura-authority-store-{}-{}",
        std::process::id(),
        NEXT_DIR.fetch_add(1, Ordering::Relaxed)
    ))
}

fn source(root: &Path) -> TrustedSourceRecord {
    TrustedSourceRecord {
        source_ref: "source:primary".to_owned(),
        event_store_path: root.join("runtime.events"),
        group_id: "group:one".to_owned(),
    }
}

fn evidence() -> GovernanceEvidence {
    GovernanceEvidence {
        authorization: EvidenceStatus::Approved,
        consent: EvidenceStatus::Approved,
        license: EvidenceStatus::Approved,
        privacy: EvidenceStatus::Approved,
        quality: EvidenceStatus::Approved,
        review: EvidenceStatus::Approved,
        reviewer_ref: "reviewer:alice".to_owned(),
        evidence_ref: "evidence:one".to_owned(),
        trajectory_id: "trajectory:one".to_owned(),
        task_id: "task:one".to_owned(),
        source_ref: "source:primary".to_owned(),
        group_id: "group:one".to_owned(),
    }
}

#[test]
fn source_and_governance_records_survive_reopening() {
    let root = temp_root();
    fs::create_dir_all(&root).unwrap();
    let database = root.join("authority.sqlite3");
    let expected_source = source(&root);
    let expected_evidence = evidence();

    {
        let store = SqliteAuthorityStore::open(&database).unwrap();
        store.register_source(&expected_source).unwrap();
        store.register_evidence(&expected_evidence).unwrap();
    }

    let store = SqliteAuthorityStore::open(&database).unwrap();
    assert_eq!(
        store.resolve_source("source:primary").unwrap(),
        Some(expected_source)
    );
    assert_eq!(
        store.resolve_evidence("evidence:one").unwrap(),
        Some(expected_evidence)
    );
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn source_and_evidence_records_are_append_only_and_never_overwritten() {
    let root = temp_root();
    fs::create_dir_all(&root).unwrap();
    let store = SqliteAuthorityStore::open(root.join("authority.sqlite3")).unwrap();
    let first_source = source(&root);
    store.register_source(&first_source).unwrap();

    let mut changed_source = first_source.clone();
    changed_source.group_id = "group:attacker".to_owned();
    assert!(store.register_source(&changed_source).is_err());
    assert_eq!(
        store.resolve_source("source:primary").unwrap(),
        Some(first_source)
    );

    let first_evidence = evidence();
    store.register_evidence(&first_evidence).unwrap();
    let mut changed_evidence = first_evidence.clone();
    changed_evidence.consent = EvidenceStatus::Denied;
    assert!(store.register_evidence(&changed_evidence).is_err());
    assert_eq!(
        store.resolve_evidence("evidence:one").unwrap(),
        Some(first_evidence)
    );
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn unknown_references_resolve_to_none() {
    let root = temp_root();
    fs::create_dir_all(&root).unwrap();
    let store = SqliteAuthorityStore::open(root.join("authority.sqlite3")).unwrap();
    assert_eq!(store.resolve_source("missing").unwrap(), None);
    assert_eq!(store.resolve_evidence("missing").unwrap(), None);
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn resolver_traits_fail_closed_on_invalid_or_empty_references() {
    let root = temp_root();
    fs::create_dir_all(&root).unwrap();
    let store = SqliteAuthorityStore::open(root.join("authority.sqlite3")).unwrap();
    assert_eq!(
        TrustedSourceResolver::resolve_source(&store, "").unwrap(),
        None
    );
    assert_eq!(
        GovernanceEvidenceResolver::resolve_evidence(&store, " ").unwrap(),
        None
    );
    let _ = SourceAuthorityError::Unavailable;
    fs::remove_dir_all(root).unwrap();
}
