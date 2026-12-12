//! Durable host-side source and governance authority records.
use crate::publication::{
    EvidenceStatus, GovernanceEvidence, GovernanceEvidenceResolver, SourceAuthorityError,
    TrustedSourceRecord, TrustedSourceResolver,
};
use rusqlite::{params, Connection, OpenFlags, OptionalExtension, TransactionBehavior};
use std::fs::{self, OpenOptions};
use std::path::{Path, PathBuf};
use std::time::Duration;

const SCHEMA_VERSION: i64 = 1;
const APPLICATION_ID: i64 = 0x5341_4B56;
const BUSY_TIMEOUT: Duration = Duration::from_secs(5);
const CREATE_SCHEMA:&str="
CREATE TABLE trusted_sources(source_ref TEXT PRIMARY KEY NOT NULL CHECK(length(trim(source_ref))>0),event_store_path TEXT NOT NULL CHECK(length(trim(event_store_path))>0),group_id TEXT NOT NULL CHECK(length(trim(group_id))>0)) WITHOUT ROWID;
CREATE TABLE governance_evidence(evidence_ref TEXT PRIMARY KEY NOT NULL CHECK(length(trim(evidence_ref))>0),authorization TEXT NOT NULL,consent TEXT NOT NULL,license TEXT NOT NULL,privacy TEXT NOT NULL,quality TEXT NOT NULL,review TEXT NOT NULL,reviewer_ref TEXT NOT NULL CHECK(length(trim(reviewer_ref))>0),trajectory_id TEXT NOT NULL CHECK(length(trim(trajectory_id))>0),task_id TEXT NOT NULL CHECK(length(trim(task_id))>0),source_ref TEXT NOT NULL CHECK(length(trim(source_ref))>0),group_id TEXT NOT NULL CHECK(length(trim(group_id))>0)) WITHOUT ROWID;
CREATE TRIGGER trusted_sources_no_update BEFORE UPDATE ON trusted_sources BEGIN SELECT RAISE(ABORT,'immutable'); END;
CREATE TRIGGER trusted_sources_no_delete BEFORE DELETE ON trusted_sources BEGIN SELECT RAISE(ABORT,'immutable'); END;
CREATE TRIGGER governance_evidence_no_update BEFORE UPDATE ON governance_evidence BEGIN SELECT RAISE(ABORT,'immutable'); END;
CREATE TRIGGER governance_evidence_no_delete BEFORE DELETE ON governance_evidence BEGIN SELECT RAISE(ABORT,'immutable'); END;
";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AuthorityStoreError {
    InvalidPath,
    UnsupportedSchemaVersion { found: i64 },
    Database { operation: &'static str },
    DuplicateSource,
    DuplicateEvidence,
    InvalidRecord,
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
        }
    }
}
impl std::fmt::Display for AuthorityStoreError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.code())
    }
}
impl std::error::Error for AuthorityStoreError {}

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
        let c = self.connect()?;
        let n=c.execute("INSERT INTO governance_evidence(evidence_ref,authorization,consent,license,privacy,quality,review,reviewer_ref,trajectory_id,task_id,source_ref,group_id) VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12) ON CONFLICT(evidence_ref) DO NOTHING",params![e.evidence_ref,status_name(e.authorization),status_name(e.consent),status_name(e.license),status_name(e.privacy),status_name(e.quality),status_name(e.review),e.reviewer_ref,e.trajectory_id,e.task_id,e.source_ref,e.group_id]).map_err(|_|AuthorityStoreError::Database{operation:"insert"})?;
        if n == 0 {
            return Err(AuthorityStoreError::DuplicateEvidence);
        }
        Ok(())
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
        let raw=c.query_row("SELECT evidence_ref,authorization,consent,license,privacy,quality,review,reviewer_ref,trajectory_id,task_id,source_ref,group_id FROM governance_evidence WHERE evidence_ref=?1",[reference],|r|Ok(StoredEvidence{evidence_ref:r.get(0)?,authorization:r.get(1)?,consent:r.get(2)?,license:r.get(3)?,privacy:r.get(4)?,quality:r.get(5)?,review:r.get(6)?,reviewer_ref:r.get(7)?,trajectory_id:r.get(8)?,task_id:r.get(9)?,source_ref:r.get(10)?,group_id:r.get(11)?})).optional().map_err(|_|AuthorityStoreError::Database{operation:"query"})?;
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
                tx.execute_batch(CREATE_SCHEMA).and_then(|()|tx.execute_batch(&format!("PRAGMA application_id={APPLICATION_ID}; PRAGMA user_version={SCHEMA_VERSION};"))).map_err(|_|AuthorityStoreError::Database{operation:"schema"})?;
                tx.commit().map_err(|_| AuthorityStoreError::Database {
                    operation: "schema",
                })?;
            }
            (SCHEMA_VERSION, APPLICATION_ID) => {
                let n:i64=c.query_row("SELECT COUNT(*) FROM sqlite_master WHERE (type='table' AND name IN('trusted_sources','governance_evidence')) OR (type='trigger' AND name IN('trusted_sources_no_update','trusted_sources_no_delete','governance_evidence_no_update','governance_evidence_no_delete'))",[],|r|r.get(0)).map_err(|_|AuthorityStoreError::Database{operation:"schema"})?;
                if n != 6 {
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
impl GovernanceEvidenceResolver for SqliteAuthorityStore {
    fn resolve_evidence(
        &self,
        r: &str,
    ) -> Result<Option<GovernanceEvidence>, SourceAuthorityError> {
        SqliteAuthorityStore::resolve_evidence(self, r).map_err(map_error)
    }
}
fn map_error(e: AuthorityStoreError) -> SourceAuthorityError {
    match e {
        AuthorityStoreError::Database {
            operation: "open" | "configure",
        } => SourceAuthorityError::Unavailable,
        _ => SourceAuthorityError::IntegrityFailure,
    }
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
