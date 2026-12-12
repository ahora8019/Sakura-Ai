use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

use rusqlite::Connection;
use sakura_core::{
    AuthorityStoreError, EvidenceStatus, GovernanceEvidence, HmacReviewerAuthenticator,
    ReviewerAuthError, ReviewerKeyResolver, ReviewerProof, SqliteAuthorityStore,
};
use sha2::{Digest, Sha256};

static NEXT_DIR: AtomicU64 = AtomicU64::new(0);
const KEY: &[u8] = b"test-only-reviewer-key-material-32-bytes";

fn root() -> PathBuf {
    std::env::temp_dir().join(format!(
        "sakura-reviewer-governance-{}-{}",
        std::process::id(),
        NEXT_DIR.fetch_add(1, Ordering::Relaxed)
    ))
}

struct Keys;
impl ReviewerKeyResolver for Keys {
    fn resolve_key(
        &self,
        reviewer_ref: &str,
        key_id: &str,
    ) -> Result<Option<Vec<u8>>, ReviewerAuthError> {
        Ok(
            ((reviewer_ref == "reviewer:alice" || reviewer_ref == "reviewer:bob")
                && key_id == "key:v1")
                .then(|| KEY.to_vec()),
        )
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
        source_ref: "source:one".to_owned(),
        group_id: "group:one".to_owned(),
    }
}

fn hmac(key: &[u8], message: &[u8]) -> [u8; 32] {
    let mut block = [0_u8; 64];
    if key.len() > 64 {
        block[..32].copy_from_slice(&Sha256::digest(key));
    } else {
        block[..key.len()].copy_from_slice(key);
    }
    let mut inner = [0x36_u8; 64];
    let mut outer = [0x5c_u8; 64];
    for (inner_byte, key_byte) in inner.iter_mut().zip(block.iter()) {
        *inner_byte ^= *key_byte;
    }
    for (outer_byte, key_byte) in outer.iter_mut().zip(block.iter()) {
        *outer_byte ^= *key_byte;
    }
    let mut inner_hash = Sha256::new();
    inner_hash.update(inner);
    inner_hash.update(message);
    let digest = inner_hash.finalize();
    let mut outer_hash = Sha256::new();
    outer_hash.update(outer);
    outer_hash.update(digest);
    outer_hash.finalize().into()
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

fn proof(
    reviewer_ref: &str,
    nonce: &str,
    issued_at: u64,
    expires_at: u64,
    operation: &str,
    resource_ref: &str,
    scope_sha256: &str,
) -> ReviewerProof {
    let mut proof = ReviewerProof {
        reviewer_ref: reviewer_ref.to_owned(),
        key_id: "key:v1".to_owned(),
        issued_at,
        expires_at,
        nonce: nonce.to_owned(),
        operation: operation.to_owned(),
        resource_ref: resource_ref.to_owned(),
        scope_sha256: scope_sha256.to_owned(),
        signature_hex: String::new(),
    };
    proof.signature_hex = hex(&hmac(KEY, &proof.signing_payload()));
    proof
}

#[test]
fn approved_evidence_requires_authenticated_reviewer_and_survives_restart() {
    let root = root();
    fs::create_dir_all(&root).unwrap();
    let database = root.join("authority.sqlite3");
    let keys = Keys;
    let auth = HmacReviewerAuthenticator::new(&keys, 300);
    let expected = evidence();
    {
        let store = SqliteAuthorityStore::open(&database).unwrap();
        store
            .register_evidence_authenticated(
                &expected,
                &proof(
                    "reviewer:alice",
                    "nonce-000000000001",
                    90,
                    200,
                    "record_evidence",
                    "evidence:one",
                    &ReviewerProof::evidence_scope_sha256(&expected),
                ),
                &auth,
                100,
            )
            .unwrap();
    }
    let store = SqliteAuthorityStore::open(&database).unwrap();
    assert_eq!(
        store.resolve_evidence("evidence:one").unwrap(),
        Some(expected)
    );
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn unsigned_approved_evidence_is_rejected() {
    let root = root();
    fs::create_dir_all(&root).unwrap();
    let store = SqliteAuthorityStore::open(root.join("authority.sqlite3")).unwrap();
    assert_eq!(
        store.register_evidence(&evidence()).unwrap_err(),
        AuthorityStoreError::AuthenticationRequired
    );
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn invalid_or_expired_reviewer_proofs_fail_closed() {
    let root = root();
    fs::create_dir_all(&root).unwrap();
    let store = SqliteAuthorityStore::open(root.join("authority.sqlite3")).unwrap();
    let keys = Keys;
    let auth = HmacReviewerAuthenticator::new(&keys, 300);

    let mut forged = proof(
        "reviewer:alice",
        "nonce-000000000002",
        90,
        200,
        "record_evidence",
        "evidence:one",
        &ReviewerProof::evidence_scope_sha256(&evidence()),
    );
    let replacement = if forged.signature_hex.starts_with('0') {
        "1"
    } else {
        "0"
    };
    forged.signature_hex.replace_range(0..1, replacement);
    assert!(matches!(
        store.register_evidence_authenticated(&evidence(), &forged, &auth, 100),
        Err(AuthorityStoreError::Authentication(
            ReviewerAuthError::InvalidSignature
        ))
    ));
    assert!(matches!(
        store.register_evidence_authenticated(
            &evidence(),
            &proof(
                "reviewer:alice",
                "nonce-000000000003",
                10,
                20,
                "record_evidence",
                "evidence:one",
                &ReviewerProof::evidence_scope_sha256(&evidence())
            ),
            &auth,
            100
        ),
        Err(AuthorityStoreError::Authentication(
            ReviewerAuthError::Expired
        ))
    ));
    assert_eq!(store.resolve_evidence("evidence:one").unwrap(), None);
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn reviewer_proof_nonce_cannot_be_replayed_for_another_evidence_record() {
    let root = root();
    fs::create_dir_all(&root).unwrap();
    let store = SqliteAuthorityStore::open(root.join("authority.sqlite3")).unwrap();
    let keys = Keys;
    let auth = HmacReviewerAuthenticator::new(&keys, 300);
    let first = proof(
        "reviewer:alice",
        "nonce-000000000004",
        90,
        200,
        "record_evidence",
        "evidence:one",
        &ReviewerProof::evidence_scope_sha256(&evidence()),
    );
    store
        .register_evidence_authenticated(&evidence(), &first, &auth, 100)
        .unwrap();

    assert_eq!(
        store
            .register_evidence_authenticated(&evidence(), &first, &auth, 100)
            .unwrap_err(),
        AuthorityStoreError::Replay
    );
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn authenticated_reviewer_can_revoke_own_evidence_and_resolver_hides_it() {
    let root = root();
    fs::create_dir_all(&root).unwrap();
    let store = SqliteAuthorityStore::open(root.join("authority.sqlite3")).unwrap();
    let keys = Keys;
    let auth = HmacReviewerAuthenticator::new(&keys, 300);
    store
        .register_evidence_authenticated(
            &evidence(),
            &proof(
                "reviewer:alice",
                "nonce-000000000005",
                90,
                200,
                "record_evidence",
                "evidence:one",
                &ReviewerProof::evidence_scope_sha256(&evidence()),
            ),
            &auth,
            100,
        )
        .unwrap();

    store
        .revoke_evidence_authenticated(
            "evidence:one",
            "consent withdrawn",
            &proof(
                "reviewer:alice",
                "nonce-000000000006",
                100,
                210,
                "revoke_evidence",
                "evidence:one",
                &ReviewerProof::revocation_scope_sha256("evidence:one", "consent withdrawn"),
            ),
            &auth,
            110,
        )
        .unwrap();
    assert_eq!(store.resolve_evidence("evidence:one").unwrap(), None);
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn reviewer_cannot_revoke_another_reviewers_evidence() {
    let root = root();
    fs::create_dir_all(&root).unwrap();
    let store = SqliteAuthorityStore::open(root.join("authority.sqlite3")).unwrap();
    let keys = Keys;
    let auth = HmacReviewerAuthenticator::new(&keys, 300);
    store
        .register_evidence_authenticated(
            &evidence(),
            &proof(
                "reviewer:alice",
                "nonce-000000000007",
                90,
                200,
                "record_evidence",
                "evidence:one",
                &ReviewerProof::evidence_scope_sha256(&evidence()),
            ),
            &auth,
            100,
        )
        .unwrap();

    let wrong_actor = proof(
        "reviewer:bob",
        "nonce-000000000008",
        100,
        210,
        "revoke_evidence",
        "evidence:one",
        &ReviewerProof::revocation_scope_sha256("evidence:one", "attempted revocation"),
    );
    assert_eq!(
        store
            .revoke_evidence_authenticated(
                "evidence:one",
                "attempted revocation",
                &wrong_actor,
                &auth,
                110
            )
            .unwrap_err(),
        AuthorityStoreError::ReviewerMismatch
    );
    assert!(store.resolve_evidence("evidence:one").unwrap().is_some());
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn signed_proof_cannot_be_substituted_for_altered_evidence_metadata() {
    let root = root();
    fs::create_dir_all(&root).unwrap();
    let store = SqliteAuthorityStore::open(root.join("authority.sqlite3")).unwrap();
    let keys = Keys;
    let auth = HmacReviewerAuthenticator::new(&keys, 300);
    let original = evidence();
    let signed = proof(
        "reviewer:alice",
        "nonce-000000000009",
        90,
        200,
        "record_evidence",
        "evidence:one",
        &ReviewerProof::evidence_scope_sha256(&original),
    );
    let mut altered = original;
    altered.group_id = "group:attacker".to_owned();
    assert_eq!(
        store
            .register_evidence_authenticated(&altered, &signed, &auth, 100)
            .unwrap_err(),
        AuthorityStoreError::Authentication(ReviewerAuthError::InvalidProof)
    );
    assert_eq!(store.resolve_evidence("evidence:one").unwrap(), None);
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn version_one_authority_database_migrates_without_losing_records() {
    let root = root();
    fs::create_dir_all(&root).unwrap();
    let database = root.join("authority.sqlite3");
    let source = sakura_core::TrustedSourceRecord {
        source_ref: "source:legacy".to_owned(),
        event_store_path: root.join("legacy.events"),
        group_id: "group:legacy".to_owned(),
    };
    let mut legacy_evidence = evidence();
    legacy_evidence.review = EvidenceStatus::Unknown;
    legacy_evidence.evidence_ref = "evidence:legacy".to_owned();
    {
        let store = SqliteAuthorityStore::open(&database).unwrap();
        store.register_source(&source).unwrap();
        store.register_evidence(&legacy_evidence).unwrap();
    }
    {
        let connection = Connection::open(&database).unwrap();
        connection
            .execute_batch(
                "DROP TRIGGER reviewer_nonces_no_update;
                 DROP TRIGGER reviewer_nonces_no_delete;
                 DROP TRIGGER evidence_revocations_no_update;
                 DROP TRIGGER evidence_revocations_no_delete;
                 DROP TRIGGER redaction_reviews_no_update;
                 DROP TRIGGER redaction_reviews_no_delete;
                 DROP TRIGGER redaction_review_revocations_no_update;
                 DROP TRIGGER redaction_review_revocations_no_delete;
                 DROP TABLE reviewer_nonces;
                 DROP TABLE evidence_revocations;
                 DROP TABLE redaction_review_revocations;
                 DROP TABLE redaction_reviews;
                 PRAGMA user_version = 1;",
            )
            .unwrap();
    }
    let migrated = SqliteAuthorityStore::open(&database).unwrap();
    assert_eq!(
        migrated.resolve_source("source:legacy").unwrap(),
        Some(source)
    );
    assert_eq!(
        migrated.resolve_evidence("evidence:legacy").unwrap(),
        Some(legacy_evidence)
    );
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn authenticated_actions_have_queryable_append_only_audit_records() {
    let root = root();
    fs::create_dir_all(&root).unwrap();
    let store = SqliteAuthorityStore::open(root.join("authority.sqlite3")).unwrap();
    let keys = Keys;
    let auth = HmacReviewerAuthenticator::new(&keys, 300);
    let record = evidence();
    let approval_proof = proof(
        "reviewer:alice",
        "nonce-000000000010",
        90,
        200,
        "record_evidence",
        "evidence:one",
        &ReviewerProof::evidence_scope_sha256(&record),
    );
    store
        .register_evidence_authenticated(&record, &approval_proof, &auth, 100)
        .unwrap();

    let approval = store
        .reviewer_decision("reviewer:alice", "key:v1", "nonce-000000000010")
        .unwrap()
        .unwrap();
    assert_eq!(approval.operation, "record_evidence");
    assert_eq!(approval.resource_ref, "evidence:one");
    assert_eq!(
        approval.scope_sha256,
        ReviewerProof::evidence_scope_sha256(&record)
    );
    assert_eq!(approval.signature_sha256.len(), 64);

    let revocation_proof = proof(
        "reviewer:alice",
        "nonce-000000000011",
        100,
        210,
        "revoke_evidence",
        "evidence:one",
        &ReviewerProof::revocation_scope_sha256("evidence:one", "consent withdrawn"),
    );
    store
        .revoke_evidence_authenticated(
            "evidence:one",
            "consent withdrawn",
            &revocation_proof,
            &auth,
            110,
        )
        .unwrap();
    let revocation = store
        .reviewer_decision("reviewer:alice", "key:v1", "nonce-000000000011")
        .unwrap()
        .unwrap();
    assert_eq!(revocation.operation, "revoke_evidence");
    assert_eq!(revocation.resource_ref, "evidence:one");
    assert_eq!(revocation.recorded_at, 110);
    fs::remove_dir_all(root).unwrap();
}
