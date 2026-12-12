use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

use rusqlite::Connection;

use sakura_core::{
    AuthorityStoreError, HmacReviewerAuthenticator, RedactionReviewEvidence,
    RedactionReviewResolver, ReviewerAuthError, ReviewerKeyResolver, ReviewerProof,
    SqliteAuthorityStore,
};
use sha2::{Digest, Sha256};

static NEXT_DIR: AtomicU64 = AtomicU64::new(0);
const KEY: &[u8] = b"test-only-reviewer-key-material-32-bytes";

fn root() -> PathBuf {
    std::env::temp_dir().join(format!(
        "sakura-redaction-authority-{}-{}",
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
        Ok((reviewer_ref == "reviewer:alice" && key_id == "key:v1").then(|| KEY.to_vec()))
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
    for (a, b) in inner.iter_mut().zip(block.iter()) {
        *a ^= *b;
    }
    for (a, b) in outer.iter_mut().zip(block.iter()) {
        *a ^= *b;
    }
    let mut hash = Sha256::new();
    hash.update(inner);
    hash.update(message);
    let digest = hash.finalize();
    let mut hash = Sha256::new();
    hash.update(outer);
    hash.update(digest);
    hash.finalize().into()
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

fn receipt() -> RedactionReviewEvidence {
    RedactionReviewEvidence {
        evidence_ref: "redaction:one".to_owned(),
        reviewer_ref: "reviewer:alice".to_owned(),
        trajectory_id: "trajectory:one".to_owned(),
        task_id: "task:one".to_owned(),
        source_ref: "source:one".to_owned(),
        group_id: "group:one".to_owned(),
        policy_id: "sakura.pii-redaction".to_owned(),
        policy_version: "1.0.0".to_owned(),
        payload_sha256: sakura_core::training_payload_sha256("redacted input", "redacted target"),
        approved: true,
    }
}

fn proof(operation: &str, resource_ref: &str, scope_sha256: &str, nonce: &str) -> ReviewerProof {
    let mut proof = ReviewerProof {
        reviewer_ref: "reviewer:alice".to_owned(),
        key_id: "key:v1".to_owned(),
        issued_at: 90,
        expires_at: 200,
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
fn authenticated_redaction_receipt_is_durable_and_resolves_after_reopen() {
    let root = root();
    fs::create_dir_all(&root).unwrap();
    let database = root.join("authority.sqlite3");
    let keys = Keys;
    let auth = HmacReviewerAuthenticator::new(&keys, 300);
    let expected = receipt();
    {
        let store = SqliteAuthorityStore::open(&database).unwrap();
        let proof = proof(
            "record_redaction_review",
            &expected.evidence_ref,
            &ReviewerProof::redaction_review_scope_sha256(&expected),
            "nonce-redaction-0001",
        );
        store
            .register_redaction_review_authenticated(&expected, &proof, &auth, 100)
            .unwrap();
    }

    let store = SqliteAuthorityStore::open(&database).unwrap();
    assert_eq!(
        RedactionReviewResolver::resolve_redaction_review(&store, "redaction:one").unwrap(),
        Some(expected)
    );
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn redaction_receipt_registration_rejects_replayed_nonce_and_invalid_hmac() {
    let root = root();
    fs::create_dir_all(&root).unwrap();
    let store = SqliteAuthorityStore::open(root.join("authority.sqlite3")).unwrap();
    let keys = Keys;
    let auth = HmacReviewerAuthenticator::new(&keys, 300);
    let expected = receipt();
    let valid = proof(
        "record_redaction_review",
        &expected.evidence_ref,
        &ReviewerProof::redaction_review_scope_sha256(&expected),
        "nonce-redaction-0002",
    );
    store
        .register_redaction_review_authenticated(&expected, &valid, &auth, 100)
        .unwrap();
    assert_eq!(
        store
            .register_redaction_review_authenticated(&expected, &valid, &auth, 100)
            .unwrap_err(),
        AuthorityStoreError::Replay
    );

    let mut invalid = proof(
        "record_redaction_review",
        &expected.evidence_ref,
        &ReviewerProof::redaction_review_scope_sha256(&expected),
        "nonce-redaction-0003",
    );
    let replacement = if invalid.signature_hex.starts_with('0') {
        "1"
    } else {
        "0"
    };
    invalid.signature_hex.replace_range(0..1, replacement);
    assert!(matches!(
        store.register_redaction_review_authenticated(&expected, &invalid, &auth, 100),
        Err(AuthorityStoreError::Authentication(
            ReviewerAuthError::InvalidSignature
        ))
    ));
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn schema_v2_migrates_to_v3_and_preserves_nonce_audit_rows() {
    let root = root();
    fs::create_dir_all(&root).unwrap();
    let database = root.join("authority.sqlite3");
    {
        let _store = SqliteAuthorityStore::open(&database).unwrap();
    }
    {
        let connection = Connection::open(&database).unwrap();
        connection
            .execute(
                "INSERT INTO reviewer_nonces(
                reviewer_ref,key_id,nonce,operation,resource_ref,scope_sha256,
                signature_sha256,issued_at,expires_at,consumed_at
             ) VALUES('reviewer:legacy','key:legacy','nonce-legacy-000001',
                      'record_evidence','evidence:legacy',?1,?1,90,200,100)",
                [hex(&[7_u8; 32])],
            )
            .unwrap();
        connection.execute_batch("
            DROP TRIGGER redaction_reviews_no_update;
            DROP TRIGGER redaction_reviews_no_delete;
            DROP TRIGGER redaction_review_revocations_no_update;
            DROP TRIGGER redaction_review_revocations_no_delete;
            DROP TABLE redaction_review_revocations;
            DROP TABLE redaction_reviews;
            DROP TRIGGER reviewer_nonces_no_update;
            DROP TRIGGER reviewer_nonces_no_delete;
            ALTER TABLE reviewer_nonces RENAME TO reviewer_nonces_v3;
            CREATE TABLE reviewer_nonces (
              reviewer_ref TEXT NOT NULL, key_id TEXT NOT NULL, nonce TEXT NOT NULL,
              operation TEXT NOT NULL CHECK(operation IN ('record_evidence', 'revoke_evidence')),
              resource_ref TEXT NOT NULL CHECK(length(trim(resource_ref)) > 0),
              scope_sha256 TEXT NOT NULL CHECK(length(scope_sha256) = 64),
              signature_sha256 TEXT NOT NULL CHECK(length(signature_sha256) = 64),
              issued_at INTEGER NOT NULL, expires_at INTEGER NOT NULL, consumed_at INTEGER NOT NULL,
              PRIMARY KEY (reviewer_ref, key_id, nonce)
            ) WITHOUT ROWID;
            INSERT INTO reviewer_nonces SELECT * FROM reviewer_nonces_v3;
            DROP TABLE reviewer_nonces_v3;
            CREATE TRIGGER reviewer_nonces_no_update BEFORE UPDATE ON reviewer_nonces BEGIN SELECT RAISE(ABORT, 'immutable'); END;
            CREATE TRIGGER reviewer_nonces_no_delete BEFORE DELETE ON reviewer_nonces BEGIN SELECT RAISE(ABORT, 'immutable'); END;
            PRAGMA user_version=2;
        ").unwrap();
    }

    let _migrated = SqliteAuthorityStore::open(&database).unwrap();
    let connection = Connection::open(&database).unwrap();
    let version: i64 = connection
        .pragma_query_value(None, "user_version", |row| row.get(0))
        .unwrap();
    let nonce_count: i64 = connection
        .query_row("SELECT COUNT(*) FROM reviewer_nonces", [], |row| row.get(0))
        .unwrap();
    assert_eq!(version, 3);
    assert_eq!(nonce_count, 1);
    assert_eq!(
        RedactionReviewResolver::resolve_redaction_review(&_migrated, "redaction:legacy").unwrap(),
        None
    );
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn authenticated_revocation_hides_redaction_receipt_from_resolver() {
    let root = root();
    fs::create_dir_all(&root).unwrap();
    let store = SqliteAuthorityStore::open(root.join("authority.sqlite3")).unwrap();
    let keys = Keys;
    let auth = HmacReviewerAuthenticator::new(&keys, 300);
    let expected = receipt();
    store
        .register_redaction_review_authenticated(
            &expected,
            &proof(
                "record_redaction_review",
                &expected.evidence_ref,
                &ReviewerProof::redaction_review_scope_sha256(&expected),
                "nonce-redaction-0004",
            ),
            &auth,
            100,
        )
        .unwrap();

    store
        .revoke_redaction_review_authenticated(
            &expected.evidence_ref,
            "review withdrawn",
            &proof(
                "revoke_redaction_review",
                &expected.evidence_ref,
                &ReviewerProof::redaction_revocation_scope_sha256(
                    &expected.evidence_ref,
                    "review withdrawn",
                ),
                "nonce-redaction-0005",
            ),
            &auth,
            101,
        )
        .unwrap();

    assert_eq!(
        RedactionReviewResolver::resolve_redaction_review(&store, &expected.evidence_ref).unwrap(),
        None
    );
    fs::remove_dir_all(root).unwrap();
}
