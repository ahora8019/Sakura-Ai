//! Durable host-side source and governance authority records.
use crate::publication::{
    EvidenceStatus, GovernanceEvidence, GovernanceEvidenceResolver, RedactionReviewEvidence,
    RedactionReviewResolver, SourceAuthorityError, TrustedSourceRecord, TrustedSourceResolver,
};
use rusqlite::{
    params, Connection, OpenFlags, OptionalExtension, Transaction, TransactionBehavior,
};
use sha2::{Digest, Sha256};
use std::fs::{self, OpenOptions};
use std::path::{Path, PathBuf};
use std::time::Duration;

const SCHEMA_VERSION: i64 = 3;
const APPLICATION_ID: i64 = 0x5341_4B56;
const BUSY_TIMEOUT: Duration = Duration::from_secs(5);
const CREATE_SCHEMA: &str = "
CREATE TABLE trusted_sources(source_ref TEXT PRIMARY KEY NOT NULL CHECK(length(trim(source_ref))>0),event_store_path TEXT NOT NULL CHECK(length(trim(event_store_path))>0),group_id TEXT NOT NULL CHECK(length(trim(group_id))>0)) WITHOUT ROWID;
CREATE TABLE governance_evidence(evidence_ref TEXT PRIMARY KEY NOT NULL CHECK(length(trim(evidence_ref))>0),authorization TEXT NOT NULL,consent TEXT NOT NULL,license TEXT NOT NULL,privacy TEXT NOT NULL,quality TEXT NOT NULL,review TEXT NOT NULL,reviewer_ref TEXT NOT NULL CHECK(length(trim(reviewer_ref))>0),trajectory_id TEXT NOT NULL CHECK(length(trim(trajectory_id))>0),task_id TEXT NOT NULL CHECK(length(trim(task_id))>0),source_ref TEXT NOT NULL CHECK(length(trim(source_ref))>0),group_id TEXT NOT NULL CHECK(length(trim(group_id))>0)) WITHOUT ROWID;
CREATE TRIGGER trusted_sources_no_update BEFORE UPDATE ON trusted_sources BEGIN SELECT RAISE(ABORT,'immutable'); END;
CREATE TRIGGER trusted_sources_no_delete BEFORE DELETE ON trusted_sources BEGIN SELECT RAISE(ABORT,'immutable'); END;
CREATE TRIGGER governance_evidence_no_update BEFORE UPDATE ON governance_evidence BEGIN SELECT RAISE(ABORT,'immutable'); END;
CREATE TRIGGER governance_evidence_no_delete BEFORE DELETE ON governance_evidence BEGIN SELECT RAISE(ABORT,'immutable'); END;
";

const CREATE_REVIEW_SCHEMA: &str = "
CREATE TABLE reviewer_nonces (
 reviewer_ref TEXT NOT NULL, key_id TEXT NOT NULL, nonce TEXT NOT NULL,
 operation TEXT NOT NULL CHECK(operation IN ('record_evidence', 'revoke_evidence', 'record_redaction_review', 'revoke_redaction_review')),
 resource_ref TEXT NOT NULL CHECK(length(trim(resource_ref)) > 0),
 scope_sha256 TEXT NOT NULL CHECK(length(scope_sha256) = 64),
 signature_sha256 TEXT NOT NULL CHECK(length(signature_sha256) = 64),
 issued_at INTEGER NOT NULL, expires_at INTEGER NOT NULL, consumed_at INTEGER NOT NULL,
 PRIMARY KEY (reviewer_ref, key_id, nonce)
) WITHOUT ROWID;
CREATE TABLE evidence_revocations (
 evidence_ref TEXT PRIMARY KEY NOT NULL REFERENCES governance_evidence(evidence_ref),
 reviewer_ref TEXT NOT NULL, key_id TEXT NOT NULL, nonce TEXT NOT NULL,
 revoked_at INTEGER NOT NULL, reason TEXT NOT NULL CHECK(length(trim(reason)) > 0)
) WITHOUT ROWID;
CREATE TRIGGER reviewer_nonces_no_update BEFORE UPDATE ON reviewer_nonces BEGIN SELECT RAISE(ABORT, 'immutable'); END;
CREATE TRIGGER reviewer_nonces_no_delete BEFORE DELETE ON reviewer_nonces BEGIN SELECT RAISE(ABORT, 'immutable'); END;
CREATE TRIGGER evidence_revocations_no_update BEFORE UPDATE ON evidence_revocations BEGIN SELECT RAISE(ABORT, 'immutable'); END;
CREATE TRIGGER evidence_revocations_no_delete BEFORE DELETE ON evidence_revocations BEGIN SELECT RAISE(ABORT, 'immutable'); END;
";

const CREATE_REDACTION_SCHEMA: &str = "
CREATE TABLE redaction_reviews (
 evidence_ref TEXT PRIMARY KEY NOT NULL CHECK(length(trim(evidence_ref))>0),
 reviewer_ref TEXT NOT NULL CHECK(length(trim(reviewer_ref))>0),
 trajectory_id TEXT NOT NULL CHECK(length(trim(trajectory_id))>0),
 task_id TEXT NOT NULL CHECK(length(trim(task_id))>0),
 source_ref TEXT NOT NULL CHECK(length(trim(source_ref))>0),
 group_id TEXT NOT NULL CHECK(length(trim(group_id))>0),
 policy_id TEXT NOT NULL CHECK(length(trim(policy_id))>0),
 policy_version TEXT NOT NULL CHECK(length(trim(policy_version))>0),
 payload_sha256 TEXT NOT NULL CHECK(length(payload_sha256)=64),
 approved INTEGER NOT NULL CHECK(approved IN (0,1)),
 key_id TEXT NOT NULL, nonce TEXT NOT NULL,
 scope_sha256 TEXT NOT NULL CHECK(length(scope_sha256)=64),
 signature_sha256 TEXT NOT NULL CHECK(length(signature_sha256)=64),
 issued_at INTEGER NOT NULL, expires_at INTEGER NOT NULL, recorded_at INTEGER NOT NULL
) WITHOUT ROWID;
CREATE TABLE redaction_review_revocations (
 evidence_ref TEXT PRIMARY KEY NOT NULL REFERENCES redaction_reviews(evidence_ref),
 reviewer_ref TEXT NOT NULL, key_id TEXT NOT NULL, nonce TEXT NOT NULL,
 revoked_at INTEGER NOT NULL,
 reason TEXT NOT NULL CHECK(length(trim(reason))>0)
) WITHOUT ROWID;
CREATE TRIGGER redaction_reviews_no_update BEFORE UPDATE ON redaction_reviews BEGIN SELECT RAISE(ABORT,'immutable'); END;
CREATE TRIGGER redaction_reviews_no_delete BEFORE DELETE ON redaction_reviews BEGIN SELECT RAISE(ABORT,'immutable'); END;
CREATE TRIGGER redaction_review_revocations_no_update BEFORE UPDATE ON redaction_review_revocations BEGIN SELECT RAISE(ABORT,'immutable'); END;
CREATE TRIGGER redaction_review_revocations_no_delete BEFORE DELETE ON redaction_review_revocations BEGIN SELECT RAISE(ABORT,'immutable'); END;
";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AuthorityStoreError {
    InvalidPath,
    UnsupportedSchemaVersion { found: i64 },
    Database { operation: &'static str },
    DuplicateSource,
    DuplicateEvidence,
    InvalidRecord,
    AuthenticationRequired,
    Authentication(ReviewerAuthError),
    ReviewerMismatch,
    Replay,
    EvidenceNotFound,
    AlreadyRevoked,
    EmptyReason,
}
impl AuthorityStoreError {
    #[must_use]
    pub fn code(&self) -> &'static str {
        match self {
            Self::InvalidPath => "authority_store.invalid_path",
            Self::UnsupportedSchemaVersion { .. } => "authority_store.unsupported_schema_version",
            Self::Database { operation } => match *operation {
                "open" => "authority_store.database_open_failed",
                "configure" => "authority_store.database_configure_failed",
                "schema" => "authority_store.database_schema_failed",
                "insert" => "authority_store.insert_failed",
                "query" => "authority_store.query_failed",
                _ => "authority_store.database_failed",
            },
            Self::DuplicateSource => "authority_store.duplicate_source",
            Self::DuplicateEvidence => "authority_store.duplicate_evidence",
            Self::InvalidRecord => "authority_store.invalid_record",
            Self::AuthenticationRequired => "authority_store.authentication_required",
            Self::Authentication(_) => "authority_store.authentication_failed",
            Self::ReviewerMismatch => "authority_store.reviewer_mismatch",
            Self::Replay => "authority_store.replay",
            Self::EvidenceNotFound => "authority_store.evidence_not_found",
            Self::AlreadyRevoked => "authority_store.already_revoked",
            Self::EmptyReason => "authority_store.empty_reason",
        }
    }
}
impl std::fmt::Display for AuthorityStoreError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.code())
    }
}
impl std::error::Error for AuthorityStoreError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Authentication(error) => Some(error),
            _ => None,
        }
    }
}

/// Append-only local SQLite implementation of both host authority resolver contracts.
/// It is not a cryptographic trust anchor and does not authenticate record writers.
#[derive(Debug, Clone)]
pub struct SqliteAuthorityStore {
    database_path: PathBuf,
}
impl SqliteAuthorityStore {
    pub fn open(path: impl AsRef<Path>) -> Result<Self, AuthorityStoreError> {
        let path = path.as_ref();
        let name = path
            .file_name()
            .filter(|n| !n.is_empty())
            .ok_or(AuthorityStoreError::InvalidPath)?;
        let parent = path
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .unwrap_or_else(|| Path::new("."));
        let meta = fs::symlink_metadata(parent).map_err(|_| AuthorityStoreError::InvalidPath)?;
        if meta.file_type().is_symlink() || !meta.is_dir() {
            return Err(AuthorityStoreError::InvalidPath);
        }
        let parent = fs::canonicalize(parent).map_err(|_| AuthorityStoreError::InvalidPath)?;
        let database_path = parent.join(name);
        match fs::symlink_metadata(&database_path) {
            Ok(m) => {
                if m.file_type().is_symlink() || !m.is_file() {
                    return Err(AuthorityStoreError::InvalidPath);
                }
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                OpenOptions::new()
                    .write(true)
                    .create_new(true)
                    .open(&database_path)
                    .map_err(|_| AuthorityStoreError::Database { operation: "open" })?;
            }
            Err(_) => return Err(AuthorityStoreError::InvalidPath),
        }
        let store = Self { database_path };
        store.initialize()?;
        Ok(store)
    }
    pub fn register_source(&self, r: &TrustedSourceRecord) -> Result<(), AuthorityStoreError> {
        let path = r
            .event_store_path
            .to_str()
            .filter(|s| !s.trim().is_empty())
            .ok_or(AuthorityStoreError::InvalidRecord)?;
        if r.source_ref.trim().is_empty() || r.group_id.trim().is_empty() {
            return Err(AuthorityStoreError::InvalidRecord);
        }
        let c = self.connect()?;
        let n=c.execute("INSERT INTO trusted_sources(source_ref,event_store_path,group_id) VALUES(?1,?2,?3) ON CONFLICT(source_ref) DO NOTHING",params![r.source_ref,path,r.group_id]).map_err(|_|AuthorityStoreError::Database{operation:"insert"})?;
        if n == 0 {
            return Err(AuthorityStoreError::DuplicateSource);
        }
        Ok(())
    }
    pub fn register_evidence(&self, e: &GovernanceEvidence) -> Result<(), AuthorityStoreError> {
        validate_evidence(e)?;
        if e.is_fully_approved() {
            return Err(AuthorityStoreError::AuthenticationRequired);
        }
        let c = self.connect()?;
        let n=c.execute("INSERT INTO governance_evidence(evidence_ref,authorization,consent,license,privacy,quality,review,reviewer_ref,trajectory_id,task_id,source_ref,group_id) VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12) ON CONFLICT(evidence_ref) DO NOTHING",params![e.evidence_ref,status_name(e.authorization),status_name(e.consent),status_name(e.license),status_name(e.privacy),status_name(e.quality),status_name(e.review),e.reviewer_ref,e.trajectory_id,e.task_id,e.source_ref,e.group_id]).map_err(|_|AuthorityStoreError::Database{operation:"insert"})?;
        if n == 0 {
            return Err(AuthorityStoreError::DuplicateEvidence);
        }
        Ok(())
    }

    /// Records an approved governance decision after verifying the reviewer's
    /// HMAC proof. The proof nonce and evidence insert commit atomically.
    pub fn register_evidence_authenticated(
        &self,
        evidence: &GovernanceEvidence,
        proof: &ReviewerProof,
        authenticator: &HmacReviewerAuthenticator<'_>,
        now_unix_seconds: u64,
    ) -> Result<(), AuthorityStoreError> {
        validate_evidence(evidence)?;
        if proof.operation != "record_evidence"
            || proof.resource_ref != evidence.evidence_ref
            || proof.scope_sha256 != ReviewerProof::evidence_scope_sha256(evidence)
        {
            return Err(AuthorityStoreError::Authentication(
                ReviewerAuthError::InvalidProof,
            ));
        }
        if !evidence.is_fully_approved() {
            return Err(AuthorityStoreError::InvalidRecord);
        }
        let reviewer = authenticator
            .authenticate(proof, now_unix_seconds)
            .map_err(AuthorityStoreError::Authentication)?;
        if reviewer.reviewer_ref != evidence.reviewer_ref {
            return Err(AuthorityStoreError::ReviewerMismatch);
        }
        let mut connection = self.connect()?;
        let transaction = connection
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(|_| AuthorityStoreError::Database {
                operation: "insert",
            })?;
        consume_nonce(&transaction, &reviewer, now_unix_seconds)?;
        insert_evidence(&transaction, evidence)?;
        transaction
            .commit()
            .map_err(|_| AuthorityStoreError::Database {
                operation: "insert",
            })?;
        Ok(())
    }

    /// Revokes evidence using a fresh authenticated proof from the reviewer
    /// who originally recorded it. Revocation is append-only and immediately
    /// hides the evidence from resolver lookups.
    pub fn revoke_evidence_authenticated(
        &self,
        evidence_ref: &str,
        reason: &str,
        proof: &ReviewerProof,
        authenticator: &HmacReviewerAuthenticator<'_>,
        now_unix_seconds: u64,
    ) -> Result<(), AuthorityStoreError> {
        if reason.trim().is_empty() {
            return Err(AuthorityStoreError::EmptyReason);
        }
        if proof.operation != "revoke_evidence"
            || proof.resource_ref != evidence_ref
            || proof.scope_sha256 != ReviewerProof::revocation_scope_sha256(evidence_ref, reason)
        {
            return Err(AuthorityStoreError::Authentication(
                ReviewerAuthError::InvalidProof,
            ));
        }
        let reviewer = authenticator
            .authenticate(proof, now_unix_seconds)
            .map_err(AuthorityStoreError::Authentication)?;
        let now =
            i64::try_from(now_unix_seconds).map_err(|_| AuthorityStoreError::InvalidRecord)?;
        let mut connection = self.connect()?;
        let transaction = connection
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(|_| AuthorityStoreError::Database {
                operation: "insert",
            })?;
        consume_nonce(&transaction, &reviewer, now_unix_seconds)?;
        let stored_reviewer: Option<String> = transaction
            .query_row(
                "SELECT reviewer_ref FROM governance_evidence WHERE evidence_ref = ?1",
                [evidence_ref],
                |row| row.get(0),
            )
            .optional()
            .map_err(|_| AuthorityStoreError::Database { operation: "query" })?;
        let stored_reviewer = stored_reviewer.ok_or(AuthorityStoreError::EvidenceNotFound)?;
        if stored_reviewer != reviewer.reviewer_ref {
            return Err(AuthorityStoreError::ReviewerMismatch);
        }
        let inserted = transaction
            .execute(
                "INSERT INTO evidence_revocations (
                    evidence_ref, reviewer_ref, key_id, nonce, revoked_at, reason
                 ) VALUES (?1, ?2, ?3, ?4, ?5, ?6)
                 ON CONFLICT(evidence_ref) DO NOTHING",
                params![
                    evidence_ref,
                    reviewer.reviewer_ref,
                    reviewer.key_id,
                    reviewer.nonce,
                    now,
                    reason.trim(),
                ],
            )
            .map_err(|_| AuthorityStoreError::Database {
                operation: "insert",
            })?;
        if inserted == 0 {
            return Err(AuthorityStoreError::AlreadyRevoked);
        }
        transaction
            .commit()
            .map_err(|_| AuthorityStoreError::Database {
                operation: "insert",
            })?;
        Ok(())
    }

    pub fn register_redaction_review_authenticated(
        &self,
        evidence: &RedactionReviewEvidence,
        proof: &ReviewerProof,
        authenticator: &HmacReviewerAuthenticator<'_>,
        now_unix_seconds: u64,
    ) -> Result<(), AuthorityStoreError> {
        validate_redaction_review(evidence)?;
        if proof.operation != "record_redaction_review"
            || proof.resource_ref != evidence.evidence_ref
            || proof.scope_sha256 != ReviewerProof::redaction_review_scope_sha256(evidence)
        {
            return Err(AuthorityStoreError::Authentication(
                ReviewerAuthError::InvalidProof,
            ));
        }
        let reviewer = authenticator
            .authenticate(proof, now_unix_seconds)
            .map_err(AuthorityStoreError::Authentication)?;
        if reviewer.reviewer_ref != evidence.reviewer_ref {
            return Err(AuthorityStoreError::ReviewerMismatch);
        }
        let recorded_at =
            i64::try_from(now_unix_seconds).map_err(|_| AuthorityStoreError::InvalidRecord)?;
        let issued_at =
            i64::try_from(reviewer.issued_at).map_err(|_| AuthorityStoreError::InvalidRecord)?;
        let expires_at =
            i64::try_from(reviewer.expires_at).map_err(|_| AuthorityStoreError::InvalidRecord)?;
        let mut connection = self.connect()?;
        let transaction = connection
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(|_| AuthorityStoreError::Database {
                operation: "insert",
            })?;
        consume_nonce(&transaction, &reviewer, now_unix_seconds)?;
        let inserted = transaction
            .execute(
                "INSERT INTO redaction_reviews(
                    evidence_ref,reviewer_ref,trajectory_id,task_id,source_ref,group_id,
                    policy_id,policy_version,payload_sha256,approved,key_id,nonce,scope_sha256,
                    signature_sha256,issued_at,expires_at,recorded_at
                 ) VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13,?14,?15,?16,?17)
                 ON CONFLICT(evidence_ref) DO NOTHING",
                params![
                    evidence.evidence_ref,
                    evidence.reviewer_ref,
                    evidence.trajectory_id,
                    evidence.task_id,
                    evidence.source_ref,
                    evidence.group_id,
                    evidence.policy_id,
                    evidence.policy_version,
                    evidence.payload_sha256,
                    if evidence.approved { 1_i64 } else { 0_i64 },
                    reviewer.key_id,
                    reviewer.nonce,
                    reviewer.scope_sha256,
                    reviewer.signature_sha256,
                    issued_at,
                    expires_at,
                    recorded_at
                ],
            )
            .map_err(|_| AuthorityStoreError::Database {
                operation: "insert",
            })?;
        if inserted == 0 {
            return Err(AuthorityStoreError::DuplicateEvidence);
        }
        transaction
            .commit()
            .map_err(|_| AuthorityStoreError::Database {
                operation: "insert",
            })?;
        Ok(())
    }

    pub fn revoke_redaction_review_authenticated(
        &self,
        evidence_ref: &str,
        reason: &str,
        proof: &ReviewerProof,
        authenticator: &HmacReviewerAuthenticator<'_>,
        now_unix_seconds: u64,
    ) -> Result<(), AuthorityStoreError> {
        if reason.trim().is_empty() {
            return Err(AuthorityStoreError::EmptyReason);
        }
        if proof.operation != "revoke_redaction_review"
            || proof.resource_ref != evidence_ref
            || proof.scope_sha256
                != ReviewerProof::redaction_revocation_scope_sha256(evidence_ref, reason)
        {
            return Err(AuthorityStoreError::Authentication(
                ReviewerAuthError::InvalidProof,
            ));
        }
        let reviewer = authenticator
            .authenticate(proof, now_unix_seconds)
            .map_err(AuthorityStoreError::Authentication)?;
        let now =
            i64::try_from(now_unix_seconds).map_err(|_| AuthorityStoreError::InvalidRecord)?;
        let mut connection = self.connect()?;
        let transaction = connection
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(|_| AuthorityStoreError::Database {
                operation: "insert",
            })?;
        consume_nonce(&transaction, &reviewer, now_unix_seconds)?;
        let stored_reviewer: Option<String> = transaction
            .query_row(
                "SELECT reviewer_ref FROM redaction_reviews WHERE evidence_ref=?1",
                [evidence_ref],
                |row| row.get(0),
            )
            .optional()
            .map_err(|_| AuthorityStoreError::Database { operation: "query" })?;
        let stored_reviewer = stored_reviewer.ok_or(AuthorityStoreError::EvidenceNotFound)?;
        if stored_reviewer != reviewer.reviewer_ref {
            return Err(AuthorityStoreError::ReviewerMismatch);
        }
        let inserted = transaction
            .execute(
                "INSERT INTO redaction_review_revocations(
                    evidence_ref,reviewer_ref,key_id,nonce,revoked_at,reason
                 ) VALUES(?1,?2,?3,?4,?5,?6)
                 ON CONFLICT(evidence_ref) DO NOTHING",
                params![
                    evidence_ref,
                    reviewer.reviewer_ref,
                    reviewer.key_id,
                    reviewer.nonce,
                    now,
                    reason.trim()
                ],
            )
            .map_err(|_| AuthorityStoreError::Database {
                operation: "insert",
            })?;
        if inserted == 0 {
            return Err(AuthorityStoreError::AlreadyRevoked);
        }
        transaction
            .commit()
            .map_err(|_| AuthorityStoreError::Database {
                operation: "insert",
            })?;
        Ok(())
    }

    pub fn resolve_redaction_review(
        &self,
        reference: &str,
    ) -> Result<Option<RedactionReviewEvidence>, AuthorityStoreError> {
        if reference.trim().is_empty() {
            return Ok(None);
        }
        let connection = self.connect()?;
        connection
            .query_row(
                "SELECT evidence_ref,reviewer_ref,trajectory_id,task_id,source_ref,group_id,
                        policy_id,policy_version,payload_sha256,approved
                 FROM redaction_reviews rr
                 WHERE evidence_ref=?1 AND NOT EXISTS(
                    SELECT 1 FROM redaction_review_revocations rv
                    WHERE rv.evidence_ref=rr.evidence_ref
                 )",
                [reference],
                |row| {
                    Ok(RedactionReviewEvidence {
                        evidence_ref: row.get(0)?,
                        reviewer_ref: row.get(1)?,
                        trajectory_id: row.get(2)?,
                        task_id: row.get(3)?,
                        source_ref: row.get(4)?,
                        group_id: row.get(5)?,
                        policy_id: row.get(6)?,
                        policy_version: row.get(7)?,
                        payload_sha256: row.get(8)?,
                        approved: row.get::<_, i64>(9)? == 1,
                    })
                },
            )
            .optional()
            .map_err(|_| AuthorityStoreError::Database { operation: "query" })
    }

    /// Reads one immutable reviewer decision audit by its replay-protected identity.
    pub fn reviewer_decision(
        &self,
        reviewer_ref: &str,
        key_id: &str,
        nonce: &str,
    ) -> Result<Option<ReviewerDecisionAudit>, AuthorityStoreError> {
        let connection = self.connect()?;
        connection
            .query_row(
                "SELECT reviewer_ref, key_id, nonce, operation, resource_ref,
                        scope_sha256, signature_sha256, issued_at, expires_at, consumed_at
                 FROM reviewer_nonces
                 WHERE reviewer_ref = ?1 AND key_id = ?2 AND nonce = ?3",
                params![reviewer_ref, key_id, nonce],
                |row| {
                    Ok(ReviewerDecisionAudit {
                        reviewer_ref: row.get(0)?,
                        key_id: row.get(1)?,
                        nonce: row.get(2)?,
                        operation: row.get(3)?,
                        resource_ref: row.get(4)?,
                        scope_sha256: row.get(5)?,
                        signature_sha256: row.get(6)?,
                        issued_at: row.get(7)?,
                        expires_at: row.get(8)?,
                        recorded_at: row.get(9)?,
                    })
                },
            )
            .optional()
            .map_err(|_| AuthorityStoreError::Database { operation: "query" })
    }

    pub fn resolve_source(
        &self,
        reference: &str,
    ) -> Result<Option<TrustedSourceRecord>, AuthorityStoreError> {
        if reference.trim().is_empty() {
            return Ok(None);
        }
        let c = self.connect()?;
        c.query_row(
            "SELECT source_ref,event_store_path,group_id FROM trusted_sources WHERE source_ref=?1",
            [reference],
            |r| {
                Ok(TrustedSourceRecord {
                    source_ref: r.get(0)?,
                    event_store_path: PathBuf::from(r.get::<_, String>(1)?),
                    group_id: r.get(2)?,
                })
            },
        )
        .optional()
        .map_err(|_| AuthorityStoreError::Database { operation: "query" })
    }
    pub fn resolve_evidence(
        &self,
        reference: &str,
    ) -> Result<Option<GovernanceEvidence>, AuthorityStoreError> {
        if reference.trim().is_empty() {
            return Ok(None);
        }
        let c = self.connect()?;
        let raw=c.query_row("SELECT evidence_ref,authorization,consent,license,privacy,quality,review,reviewer_ref,trajectory_id,task_id,source_ref,group_id FROM governance_evidence WHERE evidence_ref=?1\n                 AND NOT EXISTS (SELECT 1 FROM evidence_revocations r WHERE r.evidence_ref = governance_evidence.evidence_ref)",[reference],|r|Ok(StoredEvidence{evidence_ref:r.get(0)?,authorization:r.get(1)?,consent:r.get(2)?,license:r.get(3)?,privacy:r.get(4)?,quality:r.get(5)?,review:r.get(6)?,reviewer_ref:r.get(7)?,trajectory_id:r.get(8)?,task_id:r.get(9)?,source_ref:r.get(10)?,group_id:r.get(11)?})).optional().map_err(|_|AuthorityStoreError::Database{operation:"query"})?;
        raw.map(StoredEvidence::into_evidence).transpose()
    }
    fn initialize(&self) -> Result<(), AuthorityStoreError> {
        let mut c = self.connect()?;
        c.pragma_update(None, "journal_mode", "DELETE")
            .map_err(|_| AuthorityStoreError::Database {
                operation: "configure",
            })?;
        let v: i64 = c
            .pragma_query_value(None, "user_version", |r| r.get(0))
            .map_err(|_| AuthorityStoreError::Database {
                operation: "schema",
            })?;
        let a: i64 = c
            .pragma_query_value(None, "application_id", |r| r.get(0))
            .map_err(|_| AuthorityStoreError::Database {
                operation: "schema",
            })?;
        match (v, a) {
            (0, 0) => {
                let n:i64=c.query_row("SELECT COUNT(*) FROM sqlite_master WHERE type='table' AND name NOT LIKE 'sqlite_%'",[],|r|r.get(0)).map_err(|_|AuthorityStoreError::Database{operation:"schema"})?;
                if n != 0 {
                    return Err(AuthorityStoreError::InvalidRecord);
                }
                let tx = c
                    .transaction_with_behavior(TransactionBehavior::Exclusive)
                    .map_err(|_| AuthorityStoreError::Database {
                        operation: "schema",
                    })?;
                tx.execute_batch(CREATE_SCHEMA)
                    .and_then(|()| tx.execute_batch(CREATE_REVIEW_SCHEMA))
                    .and_then(|()| tx.execute_batch(CREATE_REDACTION_SCHEMA))
                    .and_then(|()| {
                        tx.execute_batch(&format!(
                            "PRAGMA application_id={APPLICATION_ID}; PRAGMA user_version={SCHEMA_VERSION};"
                        ))
                    })
                    .map_err(|_| AuthorityStoreError::Database { operation: "schema" })?;
                tx.commit().map_err(|_| AuthorityStoreError::Database {
                    operation: "schema",
                })?;
            }
            (1, APPLICATION_ID) => {
                let transaction = c
                    .transaction_with_behavior(TransactionBehavior::Exclusive)
                    .map_err(|_| AuthorityStoreError::Database {
                        operation: "schema",
                    })?;
                transaction
                    .execute_batch(CREATE_REVIEW_SCHEMA)
                    .and_then(|()| transaction.execute_batch(CREATE_REDACTION_SCHEMA))
                    .and_then(|()| {
                        transaction.execute_batch(&format!("PRAGMA user_version={SCHEMA_VERSION};"))
                    })
                    .map_err(|_| AuthorityStoreError::Database {
                        operation: "schema",
                    })?;
                transaction
                    .commit()
                    .map_err(|_| AuthorityStoreError::Database {
                        operation: "schema",
                    })?;
            }

            (2, APPLICATION_ID) => {
                let transaction = c
                    .transaction_with_behavior(TransactionBehavior::Exclusive)
                    .map_err(|_| AuthorityStoreError::Database {
                        operation: "schema",
                    })?;
                transaction.execute_batch("
                    DROP TRIGGER reviewer_nonces_no_update;
                    DROP TRIGGER reviewer_nonces_no_delete;
                    ALTER TABLE reviewer_nonces RENAME TO reviewer_nonces_v2;
                    CREATE TABLE reviewer_nonces (
                      reviewer_ref TEXT NOT NULL, key_id TEXT NOT NULL, nonce TEXT NOT NULL,
                      operation TEXT NOT NULL CHECK(operation IN ('record_evidence', 'revoke_evidence', 'record_redaction_review', 'revoke_redaction_review')),
                      resource_ref TEXT NOT NULL CHECK(length(trim(resource_ref)) > 0),
                      scope_sha256 TEXT NOT NULL CHECK(length(scope_sha256) = 64),
                      signature_sha256 TEXT NOT NULL CHECK(length(signature_sha256) = 64),
                      issued_at INTEGER NOT NULL, expires_at INTEGER NOT NULL, consumed_at INTEGER NOT NULL,
                      PRIMARY KEY (reviewer_ref, key_id, nonce)
                    ) WITHOUT ROWID;
                    INSERT INTO reviewer_nonces SELECT * FROM reviewer_nonces_v2;
                    DROP TABLE reviewer_nonces_v2;
                    CREATE TRIGGER reviewer_nonces_no_update BEFORE UPDATE ON reviewer_nonces BEGIN SELECT RAISE(ABORT, 'immutable'); END;
                    CREATE TRIGGER reviewer_nonces_no_delete BEFORE DELETE ON reviewer_nonces BEGIN SELECT RAISE(ABORT, 'immutable'); END;
                ")
                .and_then(|()| transaction.execute_batch(CREATE_REDACTION_SCHEMA))
                .and_then(|()| transaction.execute_batch("PRAGMA user_version=3;"))
                .map_err(|_| AuthorityStoreError::Database { operation: "schema" })?;
                transaction
                    .commit()
                    .map_err(|_| AuthorityStoreError::Database {
                        operation: "schema",
                    })?;
            }
            (SCHEMA_VERSION, APPLICATION_ID) => {
                let n:i64=c.query_row("SELECT COUNT(*) FROM sqlite_master WHERE (type='table' AND name IN('trusted_sources','governance_evidence','reviewer_nonces','evidence_revocations','redaction_reviews','redaction_review_revocations')) OR (type='trigger' AND name IN('trusted_sources_no_update','trusted_sources_no_delete','governance_evidence_no_update','governance_evidence_no_delete','reviewer_nonces_no_update','reviewer_nonces_no_delete','evidence_revocations_no_update','evidence_revocations_no_delete','redaction_reviews_no_update','redaction_reviews_no_delete','redaction_review_revocations_no_update','redaction_review_revocations_no_delete'))",[],|r|r.get(0)).map_err(|_|AuthorityStoreError::Database{operation:"schema"})?;
                if n != 18 {
                    return Err(AuthorityStoreError::InvalidRecord);
                }
            }
            (found, _) => return Err(AuthorityStoreError::UnsupportedSchemaVersion { found }),
        }
        let check: String = c
            .query_row("PRAGMA quick_check(1)", [], |r| r.get(0))
            .map_err(|_| AuthorityStoreError::Database {
                operation: "schema",
            })?;
        if check != "ok" {
            return Err(AuthorityStoreError::InvalidRecord);
        }
        Ok(())
    }
    fn connect(&self) -> Result<Connection, AuthorityStoreError> {
        let m = fs::symlink_metadata(&self.database_path).map_err(|e| {
            if e.kind() == std::io::ErrorKind::NotFound {
                AuthorityStoreError::Database { operation: "open" }
            } else {
                AuthorityStoreError::InvalidPath
            }
        })?;
        if m.file_type().is_symlink() || !m.is_file() {
            return Err(AuthorityStoreError::InvalidPath);
        }
        let c = Connection::open_with_flags(&self.database_path, OpenFlags::SQLITE_OPEN_READ_WRITE)
            .map_err(|_| AuthorityStoreError::Database { operation: "open" })?;
        c.busy_timeout(BUSY_TIMEOUT)
            .map_err(|_| AuthorityStoreError::Database {
                operation: "configure",
            })?;
        c.pragma_update(None, "trusted_schema", "OFF")
            .and_then(|()| c.pragma_update(None, "foreign_keys", "ON"))
            .and_then(|()| c.pragma_update(None, "synchronous", "FULL"))
            .and_then(|()| c.pragma_update(None, "mmap_size", 0_i64))
            .and_then(|()| c.pragma_update(None, "temp_store", 1_i64))
            .map_err(|_| AuthorityStoreError::Database {
                operation: "configure",
            })?;
        Ok(c)
    }
}
impl TrustedSourceResolver for SqliteAuthorityStore {
    fn resolve_source(&self, r: &str) -> Result<Option<TrustedSourceRecord>, SourceAuthorityError> {
        SqliteAuthorityStore::resolve_source(self, r).map_err(map_error)
    }
}

impl RedactionReviewResolver for SqliteAuthorityStore {
    fn resolve_redaction_review(
        &self,
        reference: &str,
    ) -> Result<Option<RedactionReviewEvidence>, SourceAuthorityError> {
        SqliteAuthorityStore::resolve_redaction_review(self, reference).map_err(map_error)
    }
}
impl GovernanceEvidenceResolver for SqliteAuthorityStore {
    fn resolve_evidence(
        &self,
        r: &str,
    ) -> Result<Option<GovernanceEvidence>, SourceAuthorityError> {
        SqliteAuthorityStore::resolve_evidence(self, r).map_err(map_error)
    }
}

/// HMAC-authenticated reviewer assertion with a short validity window.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReviewerProof {
    pub reviewer_ref: String,
    pub key_id: String,
    pub issued_at: u64,
    pub expires_at: u64,
    pub nonce: String,
    pub operation: String,
    pub resource_ref: String,
    pub scope_sha256: String,
    pub signature_hex: String,
}
impl ReviewerProof {
    /// Domain-separated, length-prefixed bytes covered by the signature.
    #[must_use]
    pub fn signing_payload(&self) -> Vec<u8> {
        let mut payload = b"SAKURA-REVIEWER-PROOF\0v1".to_vec();
        for field in [
            &self.reviewer_ref,
            &self.key_id,
            &self.nonce,
            &self.operation,
            &self.resource_ref,
            &self.scope_sha256,
        ] {
            payload.extend_from_slice(&(field.len() as u64).to_be_bytes());
            payload.extend_from_slice(field.as_bytes());
        }
        payload.extend_from_slice(&self.issued_at.to_be_bytes());
        payload.extend_from_slice(&self.expires_at.to_be_bytes());
        payload
    }

    /// Computes the exact evidence metadata scope a reviewer must sign.
    #[must_use]
    pub fn evidence_scope_sha256(evidence: &GovernanceEvidence) -> String {
        scope_sha256(
            b"SAKURA-GOVERNANCE-EVIDENCE-V1",
            &[
                &evidence.evidence_ref,
                status_name(evidence.authorization),
                status_name(evidence.consent),
                status_name(evidence.license),
                status_name(evidence.privacy),
                status_name(evidence.quality),
                status_name(evidence.review),
                &evidence.reviewer_ref,
                &evidence.trajectory_id,
                &evidence.task_id,
                &evidence.source_ref,
                &evidence.group_id,
            ],
        )
    }

    #[must_use]
    pub fn redaction_review_scope_sha256(e: &RedactionReviewEvidence) -> String {
        scope_sha256(
            b"SAKURA-REDACTION-REVIEW-V1",
            &[
                &e.evidence_ref,
                &e.reviewer_ref,
                &e.trajectory_id,
                &e.task_id,
                &e.source_ref,
                &e.group_id,
                &e.policy_id,
                &e.policy_version,
                &e.payload_sha256,
                if e.approved { "approved" } else { "denied" },
            ],
        )
    }

    #[must_use]
    pub fn redaction_revocation_scope_sha256(evidence_ref: &str, reason: &str) -> String {
        scope_sha256(
            b"SAKURA-REDACTION-REVOCATION-V1",
            &[evidence_ref, reason.trim()],
        )
    }

    /// Computes the exact evidence/reason scope a reviewer must sign to revoke.
    #[must_use]
    pub fn revocation_scope_sha256(evidence_ref: &str, reason: &str) -> String {
        scope_sha256(
            b"SAKURA-EVIDENCE-REVOCATION-V1",
            &[evidence_ref, reason.trim()],
        )
    }
}

/// Host-controlled lookup for per-reviewer HMAC keys. Key provisioning,
/// storage, rotation, and revocation remain host application responsibilities.
pub trait ReviewerKeyResolver {
    fn resolve_key(
        &self,
        reviewer_ref: &str,
        key_id: &str,
    ) -> Result<Option<Vec<u8>>, ReviewerAuthError>;
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReviewerAuthError {
    InvalidProof,
    UnknownKey,
    KeyUnavailable,
    WeakKey,
    NotYetValid,
    Expired,
    LifetimeExceeded,
    InvalidSignature,
    InvalidConfiguration,
}
impl ReviewerAuthError {
    #[must_use]
    pub const fn code(&self) -> &'static str {
        match self {
            Self::InvalidProof => "reviewer_auth.invalid_proof",
            Self::UnknownKey => "reviewer_auth.unknown_key",
            Self::KeyUnavailable => "reviewer_auth.key_unavailable",
            Self::WeakKey => "reviewer_auth.weak_key",
            Self::NotYetValid => "reviewer_auth.not_yet_valid",
            Self::Expired => "reviewer_auth.expired",
            Self::LifetimeExceeded => "reviewer_auth.lifetime_exceeded",
            Self::InvalidSignature => "reviewer_auth.invalid_signature",
            Self::InvalidConfiguration => "reviewer_auth.invalid_configuration",
        }
    }
}

impl std::fmt::Display for ReviewerAuthError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(self.code())
    }
}

impl std::error::Error for ReviewerAuthError {}

pub struct HmacReviewerAuthenticator<'a> {
    keys: &'a dyn ReviewerKeyResolver,
    max_lifetime_seconds: u64,
}
impl<'a> HmacReviewerAuthenticator<'a> {
    #[must_use]
    pub const fn new(keys: &'a dyn ReviewerKeyResolver, max_lifetime_seconds: u64) -> Self {
        Self {
            keys,
            max_lifetime_seconds,
        }
    }
    pub fn authenticate(
        &self,
        proof: &ReviewerProof,
        now_unix_seconds: u64,
    ) -> Result<AuthenticatedReviewer, ReviewerAuthError> {
        if self.max_lifetime_seconds == 0 {
            return Err(ReviewerAuthError::InvalidConfiguration);
        }
        if proof.reviewer_ref.trim().is_empty()
            || proof.key_id.trim().is_empty()
            || proof.nonce.len() < 16
            || !proof.nonce.bytes().all(|byte| byte.is_ascii_graphic())
            || proof.resource_ref.trim().is_empty()
            || decode_signature(&proof.scope_sha256).is_none()
            || !matches!(
                proof.operation.as_str(),
                "record_evidence"
                    | "revoke_evidence"
                    | "record_redaction_review"
                    | "revoke_redaction_review"
            )
            || proof
                .reviewer_ref
                .chars()
                .chain(proof.key_id.chars())
                .chain(proof.nonce.chars())
                .chain(proof.resource_ref.chars())
                .any(char::is_control)
        {
            return Err(ReviewerAuthError::InvalidProof);
        }
        if proof.issued_at > now_unix_seconds {
            return Err(ReviewerAuthError::NotYetValid);
        }
        if proof.expires_at <= now_unix_seconds || proof.expires_at <= proof.issued_at {
            return Err(ReviewerAuthError::Expired);
        }
        if proof.expires_at - proof.issued_at > self.max_lifetime_seconds {
            return Err(ReviewerAuthError::LifetimeExceeded);
        }
        let supplied =
            decode_signature(&proof.signature_hex).ok_or(ReviewerAuthError::InvalidSignature)?;
        let key = self
            .keys
            .resolve_key(&proof.reviewer_ref, &proof.key_id)?
            .ok_or(ReviewerAuthError::UnknownKey)?;
        if key.len() < 32 {
            return Err(ReviewerAuthError::WeakKey);
        }
        let expected = hmac_sha256(&key, &proof.signing_payload());
        if !constant_time_equal(&expected, &supplied) {
            return Err(ReviewerAuthError::InvalidSignature);
        }
        Ok(AuthenticatedReviewer {
            reviewer_ref: proof.reviewer_ref.clone(),
            key_id: proof.key_id.clone(),
            nonce: proof.nonce.clone(),
            operation: proof.operation.clone(),
            resource_ref: proof.resource_ref.clone(),
            scope_sha256: proof.scope_sha256.clone(),
            signature_sha256: hex_encode(&Sha256::digest(supplied)),
            issued_at: proof.issued_at,
            expires_at: proof.expires_at,
        })
    }
}
/// Proof-verified identity; fields cannot be constructed by external callers.
pub struct AuthenticatedReviewer {
    reviewer_ref: String,
    key_id: String,
    nonce: String,
    operation: String,
    resource_ref: String,
    scope_sha256: String,
    signature_sha256: String,
    issued_at: u64,
    expires_at: u64,
}

/// Read-only metadata for one authenticated reviewer action. The raw HMAC
/// signature and key material are never persisted.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReviewerDecisionAudit {
    pub reviewer_ref: String,
    pub key_id: String,
    pub nonce: String,
    pub operation: String,
    pub resource_ref: String,
    pub scope_sha256: String,
    pub signature_sha256: String,
    pub issued_at: i64,
    pub expires_at: i64,
    pub recorded_at: i64,
}
fn consume_nonce(
    transaction: &Transaction<'_>,
    reviewer: &AuthenticatedReviewer,
    now: u64,
) -> Result<(), AuthorityStoreError> {
    let consumed_at = i64::try_from(now).map_err(|_| AuthorityStoreError::InvalidRecord)?;
    let issued_at =
        i64::try_from(reviewer.issued_at).map_err(|_| AuthorityStoreError::InvalidRecord)?;
    let expires_at =
        i64::try_from(reviewer.expires_at).map_err(|_| AuthorityStoreError::InvalidRecord)?;
    let inserted = transaction
        .execute(
            "INSERT INTO reviewer_nonces(
                reviewer_ref, key_id, nonce, operation, resource_ref,
                scope_sha256, signature_sha256, issued_at, expires_at, consumed_at
             ) VALUES(?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)
             ON CONFLICT(reviewer_ref, key_id, nonce) DO NOTHING",
            params![
                reviewer.reviewer_ref,
                reviewer.key_id,
                reviewer.nonce,
                reviewer.operation,
                reviewer.resource_ref,
                reviewer.scope_sha256,
                reviewer.signature_sha256,
                issued_at,
                expires_at,
                consumed_at,
            ],
        )
        .map_err(|_| AuthorityStoreError::Database {
            operation: "insert",
        })?;
    if inserted == 0 {
        return Err(AuthorityStoreError::Replay);
    }
    Ok(())
}

fn insert_evidence(
    connection: &Connection,
    e: &GovernanceEvidence,
) -> Result<(), AuthorityStoreError> {
    let inserted = connection.execute(
        "INSERT INTO governance_evidence(evidence_ref,authorization,consent,license,privacy,quality,review,reviewer_ref,trajectory_id,task_id,source_ref,group_id)
         VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12)
         ON CONFLICT(evidence_ref) DO NOTHING",
        params![e.evidence_ref,status_name(e.authorization),status_name(e.consent),
            status_name(e.license),status_name(e.privacy),status_name(e.quality),
            status_name(e.review),e.reviewer_ref,e.trajectory_id,e.task_id,e.source_ref,e.group_id],
    ).map_err(|_| AuthorityStoreError::Database { operation: "insert" })?;
    if inserted == 0 {
        return Err(AuthorityStoreError::DuplicateEvidence);
    }
    Ok(())
}

fn scope_sha256(domain: &[u8], fields: &[&str]) -> String {
    let mut payload = domain.to_vec();
    for field in fields {
        payload.extend_from_slice(&(field.len() as u64).to_be_bytes());
        payload.extend_from_slice(field.as_bytes());
    }
    hex_encode(&Sha256::digest(payload))
}

fn hex_encode(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

fn hmac_sha256(key: &[u8], message: &[u8]) -> [u8; 32] {
    let mut key_block = [0_u8; 64];
    if key.len() > 64 {
        key_block[..32].copy_from_slice(&Sha256::digest(key));
    } else {
        key_block[..key.len()].copy_from_slice(key);
    }
    let mut inner_pad = [0x36_u8; 64];
    let mut outer_pad = [0x5c_u8; 64];
    for (pad, byte) in inner_pad.iter_mut().zip(key_block.iter()) {
        *pad ^= *byte;
    }
    for (pad, byte) in outer_pad.iter_mut().zip(key_block.iter()) {
        *pad ^= *byte;
    }
    let mut inner = Sha256::new();
    inner.update(inner_pad);
    inner.update(message);
    let digest = inner.finalize();
    let mut outer = Sha256::new();
    outer.update(outer_pad);
    outer.update(digest);
    outer.finalize().into()
}
fn decode_signature(value: &str) -> Option<[u8; 32]> {
    if value.len() != 64
        || !value
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
    {
        return None;
    }
    let mut decoded = [0_u8; 32];
    for (index, pair) in value.as_bytes().chunks_exact(2).enumerate() {
        let high = (pair[0] as char).to_digit(16)? as u8;
        let low = (pair[1] as char).to_digit(16)? as u8;
        decoded[index] = (high << 4) | low;
    }
    Some(decoded)
}
fn constant_time_equal(left: &[u8; 32], right: &[u8; 32]) -> bool {
    let mut difference = 0_u8;
    for (a, b) in left.iter().zip(right.iter()) {
        difference |= a ^ b;
    }
    difference == 0
}

fn map_error(e: AuthorityStoreError) -> SourceAuthorityError {
    match e {
        AuthorityStoreError::Database {
            operation: "open" | "configure",
        } => SourceAuthorityError::Unavailable,
        _ => SourceAuthorityError::IntegrityFailure,
    }
}

fn validate_redaction_review(e: &RedactionReviewEvidence) -> Result<(), AuthorityStoreError> {
    if [
        e.evidence_ref.as_str(),
        e.reviewer_ref.as_str(),
        e.trajectory_id.as_str(),
        e.task_id.as_str(),
        e.source_ref.as_str(),
        e.group_id.as_str(),
        e.policy_id.as_str(),
        e.policy_version.as_str(),
    ]
    .iter()
    .any(|value| value.trim().is_empty())
        || decode_signature(&e.payload_sha256).is_none()
    {
        return Err(AuthorityStoreError::InvalidRecord);
    }
    Ok(())
}
fn validate_evidence(e: &GovernanceEvidence) -> Result<(), AuthorityStoreError> {
    if [
        e.evidence_ref.as_str(),
        e.reviewer_ref.as_str(),
        e.trajectory_id.as_str(),
        e.task_id.as_str(),
        e.source_ref.as_str(),
        e.group_id.as_str(),
    ]
    .iter()
    .any(|s| s.trim().is_empty())
    {
        return Err(AuthorityStoreError::InvalidRecord);
    }
    Ok(())
}
fn status_name(s: EvidenceStatus) -> &'static str {
    match s {
        EvidenceStatus::Unknown => "unknown",
        EvidenceStatus::Approved => "approved",
        EvidenceStatus::Denied => "denied",
    }
}
fn parse_status(s: &str) -> Result<EvidenceStatus, AuthorityStoreError> {
    match s {
        "unknown" => Ok(EvidenceStatus::Unknown),
        "approved" => Ok(EvidenceStatus::Approved),
        "denied" => Ok(EvidenceStatus::Denied),
        _ => Err(AuthorityStoreError::InvalidRecord),
    }
}
struct StoredEvidence {
    evidence_ref: String,
    authorization: String,
    consent: String,
    license: String,
    privacy: String,
    quality: String,
    review: String,
    reviewer_ref: String,
    trajectory_id: String,
    task_id: String,
    source_ref: String,
    group_id: String,
}
impl StoredEvidence {
    fn into_evidence(self) -> Result<GovernanceEvidence, AuthorityStoreError> {
        let e = GovernanceEvidence {
            evidence_ref: self.evidence_ref,
            authorization: parse_status(&self.authorization)?,
            consent: parse_status(&self.consent)?,
            license: parse_status(&self.license)?,
            privacy: parse_status(&self.privacy)?,
            quality: parse_status(&self.quality)?,
            review: parse_status(&self.review)?,
            reviewer_ref: self.reviewer_ref,
            trajectory_id: self.trajectory_id,
            task_id: self.task_id,
            source_ref: self.source_ref,
            group_id: self.group_id,
        };
        validate_evidence(&e)?;
        Ok(e)
    }
}

#[cfg(test)]
mod hmac_tests {
    use super::{hex_encode, hmac_sha256};

    #[test]
    fn hmac_sha256_matches_rfc_4231_test_case_one() {
        let key = [0x0b_u8; 20];
        let digest = hmac_sha256(&key, b"Hi There");
        assert_eq!(
            hex_encode(&digest),
            "b0344c61d8db38535ca8afceaf0bf12b881dc200c9833da726e9376c2e32cff7"
        );
    }
}
