//! Durable, append-only registry for already-published trajectory provenance.
//!
//! The registry stores metadata only; training input/target text remains in the
//! protected content store. A registry entry is a durable publication record,
//! not independent proof that its caller performed lawful redaction, consent,
//! licensing, or human review. Only the trusted publication service should be
//! allowed to call `register_published`.

use std::fs::{self, OpenOptions};
use std::path::{Path, PathBuf};
use std::time::Duration;

use rusqlite::{params, Connection, OpenFlags, OptionalExtension, TransactionBehavior};

use crate::dataset_import::{ProvenanceResolutionError, PublishedTrajectoryResolver};
use crate::learning::{PublishedTrajectory, PublishedTrajectoryError, TrajectoryCandidate};

const REGISTRY_SCHEMA_VERSION: i64 = 1;
const REGISTRY_APPLICATION_ID: i64 = 0x5341_4B55;
const BUSY_TIMEOUT: Duration = Duration::from_secs(5);

const CREATE_SCHEMA: &str = "
CREATE TABLE published_trajectories (
    trajectory_id TEXT PRIMARY KEY NOT NULL CHECK(length(trim(trajectory_id)) > 0),
    task_type TEXT NOT NULL CHECK(length(trim(task_type)) > 0),
    requested_capability TEXT NOT NULL CHECK(length(trim(requested_capability)) > 0),
    event_sequence_start BLOB NOT NULL CHECK(length(event_sequence_start) = 8),
    event_sequence_end BLOB NOT NULL CHECK(length(event_sequence_end) = 8),
    source_ref TEXT NOT NULL CHECK(length(trim(source_ref)) > 0),
    group_id TEXT NOT NULL CHECK(length(trim(group_id)) > 0),
    payload_sha256 TEXT NOT NULL
        CHECK(length(payload_sha256) = 64 AND payload_sha256 NOT GLOB '*[^0-9a-f]*')
) WITHOUT ROWID;

CREATE TRIGGER published_trajectories_no_update
BEFORE UPDATE ON published_trajectories
BEGIN
    SELECT RAISE(ABORT, 'published trajectory records are immutable');
END;

CREATE TRIGGER published_trajectories_no_delete
BEFORE DELETE ON published_trajectories
BEGIN
    SELECT RAISE(ABORT, 'published trajectory records are immutable');
END;
";

/// Stable failures from the persistent provenance registry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProvenanceRegistryError {
    InvalidPath,
    UnsupportedSchemaVersion { found: i64 },
    Database { operation: &'static str },
    DuplicateTrajectoryId,
    InvalidRecord,
}

impl ProvenanceRegistryError {
    /// Returns a stable machine-readable error identifier.
    #[must_use]
    pub fn code(&self) -> &'static str {
        match self {
            Self::InvalidPath => "provenance_registry.invalid_path",
            Self::UnsupportedSchemaVersion { .. } => {
                "provenance_registry.unsupported_schema_version"
            }
            Self::Database { operation } => match *operation {
                "open" => "provenance_registry.database_open_failed",
                "configure" => "provenance_registry.database_configure_failed",
                "schema" => "provenance_registry.database_schema_failed",
                "insert" => "provenance_registry.insert_failed",
                "query" => "provenance_registry.query_failed",
                _ => "provenance_registry.database_failed",
            },
            Self::DuplicateTrajectoryId => "provenance_registry.duplicate_trajectory_id",
            Self::InvalidRecord => "provenance_registry.invalid_record",
        }
    }
}

impl std::fmt::Display for ProvenanceRegistryError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(self.code())
    }
}

impl std::error::Error for ProvenanceRegistryError {}

/// Local SQLite-backed source of published trajectory metadata.
///
/// The database is append-only through its schema triggers. SQLite's locking
/// serializes concurrent writers; this type does not provide distributed
/// coordination or cryptographic publisher authentication.
#[derive(Debug, Clone)]
pub struct ProvenanceRegistry {
    database_path: PathBuf,
}

impl ProvenanceRegistry {
    /// Opens an existing registry or creates and initializes a new one.
    ///
    /// The parent directory must already exist and must not itself be a
    /// symlink. Existing database paths that are symlinks or non-regular files
    /// are rejected. This static check does not eliminate TOCTOU races.
    pub fn open(path: impl AsRef<Path>) -> Result<Self, ProvenanceRegistryError> {
        let path = path.as_ref();
        let file_name = path
            .file_name()
            .filter(|name| !name.is_empty())
            .ok_or(ProvenanceRegistryError::InvalidPath)?;
        let parent = path
            .parent()
            .filter(|parent| !parent.as_os_str().is_empty())
            .unwrap_or_else(|| Path::new("."));
        let parent_metadata =
            fs::symlink_metadata(parent).map_err(|_| ProvenanceRegistryError::InvalidPath)?;
        if parent_metadata.file_type().is_symlink() || !parent_metadata.is_dir() {
            return Err(ProvenanceRegistryError::InvalidPath);
        }
        let canonical_parent =
            fs::canonicalize(parent).map_err(|_| ProvenanceRegistryError::InvalidPath)?;
        let database_path = canonical_parent.join(file_name);

        match fs::symlink_metadata(&database_path) {
            Ok(metadata) => {
                if metadata.file_type().is_symlink() || !metadata.is_file() {
                    return Err(ProvenanceRegistryError::InvalidPath);
                }
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                OpenOptions::new()
                    .write(true)
                    .create_new(true)
                    .open(&database_path)
                    .map_err(|_| ProvenanceRegistryError::Database { operation: "open" })?;
            }
            Err(_) => return Err(ProvenanceRegistryError::InvalidPath),
        }

        let registry = Self { database_path };
        if let Err(error) = registry.initialize() {
            return Err(error);
        }
        Ok(registry)
    }

    /// Records a published trajectory exactly once. Existing IDs are never
    /// overwritten, even if a caller supplies different metadata.
    pub fn register_published(
        &self,
        trajectory: &PublishedTrajectory,
    ) -> Result<(), ProvenanceRegistryError> {
        let candidate = trajectory.candidate();
        if candidate.status() != crate::learning::EligibilityStatus::Published {
            return Err(ProvenanceRegistryError::InvalidRecord);
        }

        let mut connection = self.connect()?;
        let transaction = connection
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(|_| ProvenanceRegistryError::Database {
                operation: "insert",
            })?;
        let inserted = transaction
            .execute(
                "INSERT INTO published_trajectories (
                    trajectory_id, task_type, requested_capability,
                    event_sequence_start, event_sequence_end, source_ref,
                    group_id, payload_sha256
                 ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)
                 ON CONFLICT(trajectory_id) DO NOTHING",
                params![
                    candidate.trajectory_id(),
                    candidate.task_type(),
                    candidate.requested_capability(),
                    candidate.event_sequence_range().0.to_be_bytes().as_slice(),
                    candidate.event_sequence_range().1.to_be_bytes().as_slice(),
                    trajectory.source_ref(),
                    trajectory.group_id(),
                    trajectory.payload_sha256(),
                ],
            )
            .map_err(|_| ProvenanceRegistryError::Database {
                operation: "insert",
            })?;
        if inserted == 0 {
            return Err(ProvenanceRegistryError::DuplicateTrajectoryId);
        }
        transaction
            .commit()
            .map_err(|_| ProvenanceRegistryError::Database {
                operation: "insert",
            })?;
        Ok(())
    }

    /// Resolves one immutable publication record. Unknown IDs return `None`.
    pub fn resolve(
        &self,
        trajectory_id: &str,
    ) -> Result<Option<PublishedTrajectory>, ProvenanceRegistryError> {
        if trajectory_id.trim().is_empty() {
            return Ok(None);
        }
        let connection = self.connect()?;
        let raw = connection
            .query_row(
                "SELECT trajectory_id, task_type, requested_capability,
                        event_sequence_start, event_sequence_end, source_ref,
                        group_id, payload_sha256
                 FROM published_trajectories WHERE trajectory_id = ?1",
                [trajectory_id],
                |row| {
                    Ok(StoredTrajectory {
                        trajectory_id: row.get(0)?,
                        task_type: row.get(1)?,
                        requested_capability: row.get(2)?,
                        event_sequence_start: row.get(3)?,
                        event_sequence_end: row.get(4)?,
                        source_ref: row.get(5)?,
                        group_id: row.get(6)?,
                        payload_sha256: row.get(7)?,
                    })
                },
            )
            .optional()
            .map_err(|_| ProvenanceRegistryError::Database { operation: "query" })?;

        raw.map(StoredTrajectory::into_published).transpose()
    }

    fn initialize(&self) -> Result<(), ProvenanceRegistryError> {
        let mut connection = self.connect()?;
        connection
            .pragma_update(None, "journal_mode", "DELETE")
            .map_err(|_| ProvenanceRegistryError::Database {
                operation: "configure",
            })?;

        let schema_version: i64 = connection
            .pragma_query_value(None, "user_version", |row| row.get(0))
            .map_err(|_| ProvenanceRegistryError::Database {
                operation: "schema",
            })?;
        let application_id: i64 = connection
            .pragma_query_value(None, "application_id", |row| row.get(0))
            .map_err(|_| ProvenanceRegistryError::Database {
                operation: "schema",
            })?;

        match (schema_version, application_id) {
            (0, 0) => {
                let existing_tables: i64 = connection
                    .query_row(
                        "SELECT COUNT(*) FROM sqlite_master
                         WHERE type = 'table' AND name NOT LIKE 'sqlite_%'",
                        [],
                        |row| row.get(0),
                    )
                    .map_err(|_| ProvenanceRegistryError::Database {
                        operation: "schema",
                    })?;
                if existing_tables != 0 {
                    return Err(ProvenanceRegistryError::InvalidRecord);
                }
                let transaction = connection
                    .transaction_with_behavior(TransactionBehavior::Exclusive)
                    .map_err(|_| ProvenanceRegistryError::Database {
                        operation: "schema",
                    })?;
                transaction
                    .execute_batch(CREATE_SCHEMA)
                    .and_then(|()| {
                        transaction.execute_batch(&format!(
                            "PRAGMA application_id = {REGISTRY_APPLICATION_ID};
                             PRAGMA user_version = {REGISTRY_SCHEMA_VERSION};"
                        ))
                    })
                    .map_err(|_| ProvenanceRegistryError::Database {
                        operation: "schema",
                    })?;
                transaction
                    .commit()
                    .map_err(|_| ProvenanceRegistryError::Database {
                        operation: "schema",
                    })?;
            }
            (REGISTRY_SCHEMA_VERSION, REGISTRY_APPLICATION_ID) => {
                let required_objects: i64 = connection
                    .query_row(
                        "SELECT COUNT(*) FROM sqlite_master
                         WHERE (type = 'table' AND name = 'published_trajectories')
                            OR (type = 'trigger' AND name IN (
                                'published_trajectories_no_update',
                                'published_trajectories_no_delete'
                            ))",
                        [],
                        |row| row.get(0),
                    )
                    .map_err(|_| ProvenanceRegistryError::Database {
                        operation: "schema",
                    })?;
                if required_objects != 3 {
                    return Err(ProvenanceRegistryError::InvalidRecord);
                }
            }
            (found, _) => {
                return Err(ProvenanceRegistryError::UnsupportedSchemaVersion { found });
            }
        }

        let integrity: String = connection
            .query_row("PRAGMA quick_check(1)", [], |row| row.get(0))
            .map_err(|_| ProvenanceRegistryError::Database {
                operation: "schema",
            })?;
        if integrity != "ok" {
            return Err(ProvenanceRegistryError::InvalidRecord);
        }
        Ok(())
    }

    fn connect(&self) -> Result<Connection, ProvenanceRegistryError> {
        let metadata = fs::symlink_metadata(&self.database_path).map_err(|error| {
            if error.kind() == std::io::ErrorKind::NotFound {
                ProvenanceRegistryError::Database { operation: "open" }
            } else {
                ProvenanceRegistryError::InvalidPath
            }
        })?;
        if metadata.file_type().is_symlink() || !metadata.is_file() {
            return Err(ProvenanceRegistryError::InvalidPath);
        }
        let connection =
            Connection::open_with_flags(&self.database_path, OpenFlags::SQLITE_OPEN_READ_WRITE)
                .map_err(|_| ProvenanceRegistryError::Database { operation: "open" })?;
        connection
            .busy_timeout(BUSY_TIMEOUT)
            .map_err(|_| ProvenanceRegistryError::Database {
                operation: "configure",
            })?;
        connection
            .pragma_update(None, "trusted_schema", "OFF")
            .and_then(|()| connection.pragma_update(None, "foreign_keys", "ON"))
            .and_then(|()| connection.pragma_update(None, "synchronous", "FULL"))
            .and_then(|()| connection.pragma_update(None, "mmap_size", 0_i64))
            .and_then(|()| connection.pragma_update(None, "temp_store", 1_i64))
            .map_err(|_| ProvenanceRegistryError::Database {
                operation: "configure",
            })?;
        Ok(connection)
    }
}

impl PublishedTrajectoryResolver for ProvenanceRegistry {
    fn resolve_published(
        &mut self,
        trajectory_id: &str,
    ) -> Result<Option<PublishedTrajectory>, ProvenanceResolutionError> {
        match self.resolve(trajectory_id) {
            Ok(trajectory) => Ok(trajectory),
            Err(ProvenanceRegistryError::Database { .. }) => {
                Err(ProvenanceResolutionError::Unavailable)
            }
            Err(_) => Err(ProvenanceResolutionError::IntegrityFailure),
        }
    }
}

struct StoredTrajectory {
    trajectory_id: String,
    task_type: String,
    requested_capability: String,
    event_sequence_start: Vec<u8>,
    event_sequence_end: Vec<u8>,
    source_ref: String,
    group_id: String,
    payload_sha256: String,
}

impl StoredTrajectory {
    fn into_published(self) -> Result<PublishedTrajectory, ProvenanceRegistryError> {
        let event_sequence_start = decode_u64(&self.event_sequence_start)?;
        let event_sequence_end = decode_u64(&self.event_sequence_end)?;
        let candidate = TrajectoryCandidate::from_published_metadata(
            self.trajectory_id,
            self.task_type,
            self.requested_capability,
            event_sequence_start,
            event_sequence_end,
        )
        .map_err(|_| ProvenanceRegistryError::InvalidRecord)?;
        PublishedTrajectory::new(
            candidate,
            self.source_ref,
            self.group_id,
            self.payload_sha256,
        )
        .map_err(|_error: PublishedTrajectoryError| ProvenanceRegistryError::InvalidRecord)
    }
}

fn decode_u64(bytes: &[u8]) -> Result<u64, ProvenanceRegistryError> {
    let encoded: [u8; 8] = bytes
        .try_into()
        .map_err(|_| ProvenanceRegistryError::InvalidRecord)?;
    Ok(u64::from_be_bytes(encoded))
}
