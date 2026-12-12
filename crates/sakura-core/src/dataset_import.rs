//! Provenance-aware, bounded-memory JSONL ingestion.
//!
//! The import file contains claims, not authority. Every trajectory is resolved
//! through a trusted application adapter before its content can enter the
//! disk-backed deduplication index. Only a completed set of partition files and
//! manifest is atomically published.

use std::fs::{self, File, OpenOptions};
use std::io::{self, BufRead, BufWriter, Write};
use std::path::{Path, PathBuf};

use rusqlite::{params, Connection, OptionalExtension, Transaction};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::dataset::{
    training_payload_sha256, DatasetConfig, DatasetError, DatasetManifest, DatasetSplit,
    DATASET_SCHEMA_VERSION_V2,
};
use crate::dataset_store::{DatasetStore, DatasetStoreError};
use crate::learning::PublishedTrajectory;

pub const DATASET_IMPORT_SCHEMA_VERSION: &str = "sakura.learning-import.v1";
const SPLIT_STRATEGY: &str = "sha256_seeded_group_v1";
const DEDUPLICATION_STRATEGY: &str = "sqlite_sha256_exact_v1";
const DATABASE_FILENAME: &str = ".sakura-import.sqlite3";

/// Default options for streaming JSONL import.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DatasetImportOptions {
    /// Maximum byte length of one input JSONL record, including its newline.
    pub max_record_bytes: usize,
    /// SQLite page-cache budget in KiB. Temporary sort storage is file-backed.
    pub sqlite_cache_kib: u32,
}

impl Default for DatasetImportOptions {
    fn default() -> Self {
        Self {
            max_record_bytes: 1024 * 1024,
            sqlite_cache_kib: 8 * 1024,
        }
    }
}

/// Stable failures from provenance lookup.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProvenanceResolutionError {
    Unavailable,
    IntegrityFailure,
}

impl ProvenanceResolutionError {
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::Unavailable => "provenance_resolution.unavailable",
            Self::IntegrityFailure => "provenance_resolution.integrity_failure",
        }
    }
}

impl std::fmt::Display for ProvenanceResolutionError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(self.code())
    }
}

impl std::error::Error for ProvenanceResolutionError {}

/// Resolves trajectory identifiers against the application's trusted source
/// of record. Implementations must not construct results from the import file
/// alone; the returned group/source metadata must be authoritative.
pub trait PublishedTrajectoryResolver {
    fn resolve_published(
        &mut self,
        trajectory_id: &str,
    ) -> Result<Option<PublishedTrajectory>, ProvenanceResolutionError>;
}

/// Stable, payload-free failures from JSONL import.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DatasetImportError {
    InvalidOptions,
    InvalidConfiguration(DatasetError),
    Store(DatasetStoreError),
    Io { operation: &'static str },
    Database { operation: &'static str },
    RecordTooLarge { line: u64 },
    UnterminatedRecord { line: u64 },
    InvalidRecord { line: u64 },
    DuplicateTrajectoryId,
    EmptyDataset,
    CandidateNotFound,
    ResolverUnavailable,
    ProvenanceIntegrityFailure,
    CandidateNotPublished,
    ProvenanceMismatch { field: &'static str },
    SerializationFailed,
}

impl DatasetImportError {
    /// Returns a stable machine-readable error identifier.
    #[must_use]
    pub fn code(&self) -> &'static str {
        match self {
            Self::InvalidOptions => "dataset_import.invalid_options",
            Self::InvalidConfiguration(error) => error.code(),
            Self::Store(error) => error.code(),
            Self::Io { operation } => match *operation {
                "read_input" => "dataset_import.read_input_failed",
                "create_partition" => "dataset_import.create_partition_failed",
                "write_partition" => "dataset_import.write_partition_failed",
                "sync_partition" => "dataset_import.sync_partition_failed",
                "write_manifest" => "dataset_import.write_manifest_failed",
                "remove_database" => "dataset_import.remove_database_failed",
                _ => "dataset_import.io_failed",
            },
            Self::Database { operation } => match *operation {
                "open" => "dataset_import.database_open_failed",
                "configure" => "dataset_import.database_configure_failed",
                "schema" => "dataset_import.database_schema_failed",
                "transaction" => "dataset_import.database_transaction_failed",
                "seen_trajectory" => "dataset_import.database_seen_trajectory_failed",
                "deduplicate_lookup" => "dataset_import.database_deduplicate_lookup_failed",
                "deduplicate_insert" => "dataset_import.database_deduplicate_insert_failed",
                "deduplicate_update" => "dataset_import.database_deduplicate_update_failed",
                "prepare_output" => "dataset_import.database_prepare_output_failed",
                "read_output" => "dataset_import.database_read_output_failed",
                _ => "dataset_import.database_failed",
            },
            Self::RecordTooLarge { .. } => "dataset_import.record_too_large",
            Self::UnterminatedRecord { .. } => "dataset_import.unterminated_record",
            Self::InvalidRecord { .. } => "dataset_import.invalid_record",
            Self::DuplicateTrajectoryId => "dataset_import.duplicate_trajectory_id",
            Self::EmptyDataset => "dataset_import.empty_dataset",
            Self::CandidateNotFound => "dataset_import.candidate_not_found",
            Self::ResolverUnavailable => "dataset_import.resolver_unavailable",
            Self::ProvenanceIntegrityFailure => "dataset_import.provenance_integrity_failure",
            Self::CandidateNotPublished => "dataset_import.candidate_not_published",
            Self::ProvenanceMismatch { .. } => "dataset_import.provenance_mismatch",
            Self::SerializationFailed => "dataset_import.serialization_failed",
        }
    }
}

impl std::fmt::Display for DatasetImportError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(self.code())
    }
}

impl std::error::Error for DatasetImportError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::InvalidConfiguration(error) => Some(error),
            Self::Store(error) => Some(error),
            _ => None,
        }
    }
}

impl From<DatasetStoreError> for DatasetImportError {
    fn from(error: DatasetStoreError) -> Self {
        Self::Store(error)
    }
}

/// Streams validated trajectory claims into an immutable dataset version.
///
/// The temporary SQLite index is created inside the store's staging directory.
/// It uses a bounded page cache and file-backed temporary storage; no process
/// wide RSS limit is implied. Records are processed one at a time and the
/// complete dataset is never materialized in a Vec.
#[derive(Debug, Clone)]
pub struct DatasetImporter {
    store: DatasetStore,
    config: DatasetConfig,
    options: DatasetImportOptions,
}

impl DatasetImporter {
    #[must_use]
    pub fn new(store: DatasetStore, config: DatasetConfig, options: DatasetImportOptions) -> Self {
        Self {
            store,
            config,
            options,
        }
    }

    /// Imports one JSONL stream and atomically publishes its three partitions
    /// and manifest. Any malformed, unresolved, or mismatched record aborts the
    /// entire import; records are never silently skipped.
    pub fn import<R, Resolver>(
        &self,
        mut input: R,
        resolver: &mut Resolver,
    ) -> Result<(PathBuf, DatasetManifest), DatasetImportError>
    where
        R: BufRead,
        Resolver: PublishedTrajectoryResolver,
    {
        if self.options.max_record_bytes == 0 || self.options.sqlite_cache_kib == 0 {
            return Err(DatasetImportError::InvalidOptions);
        }
        self.config
            .validate()
            .map_err(DatasetImportError::InvalidConfiguration)?;

        self.store
            .publish_generated(&self.config.dataset_id, &self.config.version, |staging| {
                self.build_and_write(staging, &mut input, resolver)
            })
    }

    fn build_and_write<R, Resolver>(
        &self,
        staging: &Path,
        input: &mut R,
        resolver: &mut Resolver,
    ) -> Result<DatasetManifest, DatasetImportError>
    where
        R: BufRead,
        Resolver: PublishedTrajectoryResolver,
    {
        let database_path = staging.join(DATABASE_FILENAME);
        let mut connection = Connection::open(&database_path)
            .map_err(|_| DatasetImportError::Database { operation: "open" })?;
        connection
            .pragma_update(
                None,
                "cache_size",
                -i64::from(self.options.sqlite_cache_kib),
            )
            .map_err(|_| DatasetImportError::Database {
                operation: "configure",
            })?;
        connection
            .pragma_update(None, "temp_store", 1_i64)
            .map_err(|_| DatasetImportError::Database {
                operation: "configure",
            })?;
        connection
            .pragma_update(None, "mmap_size", 0_i64)
            .map_err(|_| DatasetImportError::Database {
                operation: "configure",
            })?;
        connection
            .pragma_update(None, "synchronous", 0_i64)
            .map_err(|_| DatasetImportError::Database {
                operation: "configure",
            })?;
        connection
            .execute_batch(
                "CREATE TABLE seen_trajectory_ids (
                    trajectory_id TEXT PRIMARY KEY NOT NULL
                 ) WITHOUT ROWID;
                 CREATE TABLE unique_examples (
                    trajectory_id TEXT PRIMARY KEY NOT NULL,
                    content_hash BLOB NOT NULL,
                    group_id TEXT NOT NULL,
                    task_type TEXT NOT NULL,
                    requested_capability TEXT NOT NULL,
                    input TEXT NOT NULL,
                    target TEXT NOT NULL,
                    source_ref TEXT NOT NULL,
                    payload_sha256 TEXT NOT NULL,
                    event_sequence_start TEXT NOT NULL,
                    event_sequence_end TEXT NOT NULL
                 ) WITHOUT ROWID;
                 CREATE INDEX unique_examples_by_content_hash
                    ON unique_examples(content_hash);",
            )
            .map_err(|_| DatasetImportError::Database {
                operation: "schema",
            })?;

        let (input_examples, duplicate_examples_removed) = {
            let transaction =
                connection
                    .transaction()
                    .map_err(|_| DatasetImportError::Database {
                        operation: "transaction",
                    })?;
            let counts = self.ingest_records(&transaction, input, resolver)?;
            transaction
                .commit()
                .map_err(|_| DatasetImportError::Database {
                    operation: "transaction",
                })?;
            counts
        };

        let manifest = self.write_partitions(
            &connection,
            staging,
            input_examples,
            duplicate_examples_removed,
        )?;
        drop(connection);

        fs::remove_file(&database_path).map_err(|_| DatasetImportError::Io {
            operation: "remove_database",
        })?;
        for suffix in ["-journal", "-wal", "-shm"] {
            let mut sidecar_name = database_path.as_os_str().to_os_string();
            sidecar_name.push(suffix);
            let sidecar = PathBuf::from(sidecar_name);
            match fs::remove_file(sidecar) {
                Ok(()) => {}
                Err(error) if error.kind() == io::ErrorKind::NotFound => {}
                Err(_) => {
                    return Err(DatasetImportError::Io {
                        operation: "remove_database",
                    });
                }
            }
        }
        write_synced_file(
            staging,
            "manifest.json",
            &serde_json::to_vec_pretty(&manifest)
                .map_err(|_| DatasetImportError::SerializationFailed)?,
        )?;
        Ok(manifest)
    }

    fn ingest_records<R, Resolver>(
        &self,
        transaction: &Transaction<'_>,
        input: &mut R,
        resolver: &mut Resolver,
    ) -> Result<(usize, usize), DatasetImportError>
    where
        R: BufRead,
        Resolver: PublishedTrajectoryResolver,
    {
        let mut line_number = 0_u64;
        let mut input_examples = 0_usize;
        let mut duplicate_examples_removed = 0_usize;

        while let Some((line, terminated)) = read_bounded_line(
            input,
            line_number.saturating_add(1),
            self.options.max_record_bytes,
        )? {
            line_number = line_number.saturating_add(1);
            if !terminated {
                return Err(DatasetImportError::UnterminatedRecord { line: line_number });
            }
            if line.len() <= 1 {
                return Err(DatasetImportError::InvalidRecord { line: line_number });
            }

            let record: ImportRecord = serde_json::from_slice(&line[..line.len() - 1])
                .map_err(|_| DatasetImportError::InvalidRecord { line: line_number })?;
            if !record.validate() {
                return Err(DatasetImportError::InvalidRecord { line: line_number });
            }

            let trajectory_exists: bool = transaction
                .query_row(
                    "SELECT EXISTS(
                        SELECT 1 FROM seen_trajectory_ids WHERE trajectory_id = ?1
                     )",
                    params![record.trajectory_id],
                    |row| row.get(0),
                )
                .map_err(|_| DatasetImportError::Database {
                    operation: "seen_trajectory",
                })?;
            if trajectory_exists {
                return Err(DatasetImportError::DuplicateTrajectoryId);
            }
            transaction
                .execute(
                    "INSERT INTO seen_trajectory_ids(trajectory_id) VALUES (?1)",
                    params![record.trajectory_id],
                )
                .map_err(|_| DatasetImportError::Database {
                    operation: "seen_trajectory",
                })?;

            let published = resolver
                .resolve_published(&record.trajectory_id)
                .map_err(|error| match error {
                    ProvenanceResolutionError::Unavailable => {
                        DatasetImportError::ResolverUnavailable
                    }
                    ProvenanceResolutionError::IntegrityFailure => {
                        DatasetImportError::ProvenanceIntegrityFailure
                    }
                })?
                .ok_or(DatasetImportError::CandidateNotFound)?;
            let candidate = published.candidate();

            if candidate.status() != crate::learning::EligibilityStatus::Published {
                return Err(DatasetImportError::CandidateNotPublished);
            }
            if candidate.trajectory_id() != record.trajectory_id {
                return Err(DatasetImportError::ProvenanceMismatch {
                    field: "trajectory_id",
                });
            }
            if candidate.task_type() != record.task_type {
                return Err(DatasetImportError::ProvenanceMismatch { field: "task_type" });
            }
            if candidate.requested_capability() != record.requested_capability {
                return Err(DatasetImportError::ProvenanceMismatch {
                    field: "requested_capability",
                });
            }
            if published.group_id() != record.group_id {
                return Err(DatasetImportError::ProvenanceMismatch { field: "group_id" });
            }
            if published.source_ref() != record.source_ref {
                return Err(DatasetImportError::ProvenanceMismatch {
                    field: "source_ref",
                });
            }
            if candidate.event_sequence_range()
                != (record.event_sequence_start, record.event_sequence_end)
            {
                return Err(DatasetImportError::ProvenanceMismatch {
                    field: "event_sequence_range",
                });
            }
            if published.payload_sha256() != training_payload_sha256(&record.input, &record.target)
            {
                return Err(DatasetImportError::ProvenanceMismatch {
                    field: "payload_sha256",
                });
            }

            crate::dataset::TrainingExample::from_published(
                candidate,
                published.group_id(),
                record.input.clone(),
                record.target.clone(),
            )
            .map_err(|_| DatasetImportError::InvalidRecord { line: line_number })?;

            let content_hash = content_hash(
                &record.task_type,
                &record.requested_capability,
                &record.input,
                &record.target,
            );
            let existing_trajectory_id: Option<String> = transaction
                .query_row(
                    "SELECT trajectory_id
                     FROM unique_examples
                     WHERE content_hash = ?1
                       AND task_type = ?2
                       AND requested_capability = ?3
                       AND input = ?4
                       AND target = ?5
                     LIMIT 1",
                    params![
                        content_hash.as_slice(),
                        record.task_type,
                        record.requested_capability,
                        record.input,
                        record.target
                    ],
                    |row| row.get(0),
                )
                .optional()
                .map_err(|_| DatasetImportError::Database {
                    operation: "deduplicate_lookup",
                })?;

            if let Some(existing_id) = existing_trajectory_id {
                duplicate_examples_removed = duplicate_examples_removed.checked_add(1).ok_or(
                    DatasetImportError::Database {
                        operation: "deduplicate_update",
                    },
                )?;
                if record.trajectory_id < existing_id {
                    transaction
                        .execute(
                            "UPDATE unique_examples
                             SET trajectory_id = ?1,
                                 group_id = ?2,
                                 source_ref = ?3,
                                 payload_sha256 = ?4,
                                 event_sequence_start = ?5,
                                 event_sequence_end = ?6
                             WHERE trajectory_id = ?7",
                            params![
                                record.trajectory_id,
                                record.group_id,
                                record.source_ref,
                                published.payload_sha256(),
                                record.event_sequence_start.to_string(),
                                record.event_sequence_end.to_string(),
                                existing_id
                            ],
                        )
                        .map_err(|_| DatasetImportError::Database {
                            operation: "deduplicate_update",
                        })?;
                }
            } else {
                transaction
                    .execute(
                        "INSERT INTO unique_examples (
                            trajectory_id, content_hash, group_id, task_type,
                            requested_capability, input, target, source_ref, payload_sha256,
                            event_sequence_start, event_sequence_end
                         ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
                        params![
                            record.trajectory_id,
                            content_hash.as_slice(),
                            record.group_id,
                            record.task_type,
                            record.requested_capability,
                            record.input,
                            record.target,
                            record.source_ref,
                            published.payload_sha256(),
                            record.event_sequence_start.to_string(),
                            record.event_sequence_end.to_string()
                        ],
                    )
                    .map_err(|_| DatasetImportError::Database {
                        operation: "deduplicate_insert",
                    })?;
            }

            input_examples = input_examples
                .checked_add(1)
                .ok_or(DatasetImportError::Database {
                    operation: "seen_trajectory",
                })?;
        }

        if input_examples == 0 {
            return Err(DatasetImportError::EmptyDataset);
        }
        Ok((input_examples, duplicate_examples_removed))
    }

    fn write_partitions(
        &self,
        connection: &Connection,
        staging: &Path,
        input_examples: usize,
        duplicate_examples_removed: usize,
    ) -> Result<DatasetManifest, DatasetImportError> {
        let mut train = SplitWriter::new(staging, "train.jsonl", self.options.max_record_bytes)?;
        let mut validation =
            SplitWriter::new(staging, "validation.jsonl", self.options.max_record_bytes)?;
        let mut test = SplitWriter::new(staging, "test.jsonl", self.options.max_record_bytes)?;

        {
            let mut statement = connection
                .prepare(
                    "SELECT trajectory_id, group_id, task_type, requested_capability,
                            input, target, source_ref, payload_sha256,
                            event_sequence_start, event_sequence_end
                     FROM unique_examples
                     ORDER BY trajectory_id",
                )
                .map_err(|_| DatasetImportError::Database {
                    operation: "prepare_output",
                })?;
            let rows = statement
                .query_map([], |row| {
                    Ok(StoredRecord {
                        trajectory_id: row.get(0)?,
                        group_id: row.get(1)?,
                        task_type: row.get(2)?,
                        requested_capability: row.get(3)?,
                        input: row.get(4)?,
                        target: row.get(5)?,
                        source_ref: row.get(6)?,
                        payload_sha256: row.get(7)?,
                        event_sequence_start: row.get(8)?,
                        event_sequence_end: row.get(9)?,
                    })
                })
                .map_err(|_| DatasetImportError::Database {
                    operation: "read_output",
                })?;

            let builder = crate::dataset::DatasetBuilder::new(self.config.clone());
            for row in rows {
                let record = row.map_err(|_| DatasetImportError::Database {
                    operation: "read_output",
                })?;
                let output = OwnedDatasetRecord::from_stored(record)?;
                match builder.assign_group(&output.group_id) {
                    DatasetSplit::Train => train.write(&output)?,
                    DatasetSplit::Validation => validation.write(&output)?,
                    DatasetSplit::Test => test.write(&output)?,
                }
            }
        }

        let (train_sha256, train_examples) = train.finish()?;
        let (validation_sha256, validation_examples) = validation.finish()?;
        let (test_sha256, test_examples) = test.finish()?;
        let unique_examples = train_examples
            .checked_add(validation_examples)
            .and_then(|count| count.checked_add(test_examples))
            .ok_or(DatasetImportError::Database {
                operation: "read_output",
            })?;

        if unique_examples == 0
            || input_examples.checked_sub(duplicate_examples_removed) != Some(unique_examples)
        {
            return Err(DatasetImportError::Database {
                operation: "read_output",
            });
        }

        Ok(DatasetManifest {
            dataset_id: self.config.dataset_id.clone(),
            version: self.config.version.clone(),
            schema_version: DATASET_SCHEMA_VERSION_V2.to_owned(),
            preprocessing_revision: self.config.preprocessing_revision.clone(),
            split_strategy: SPLIT_STRATEGY.to_owned(),
            deduplication_strategy: DEDUPLICATION_STRATEGY.to_owned(),
            seed: self.config.seed,
            input_examples,
            duplicate_examples_removed,
            unique_examples,
            train_examples,
            validation_examples,
            test_examples,
            train_sha256,
            validation_sha256,
            test_sha256,
        })
    }
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct ImportRecord {
    schema_version: String,
    trajectory_id: String,
    group_id: String,
    task_type: String,
    requested_capability: String,
    source_ref: String,
    event_sequence_start: u64,
    event_sequence_end: u64,
    input: String,
    target: String,
}

impl ImportRecord {
    fn validate(&self) -> bool {
        self.schema_version == DATASET_IMPORT_SCHEMA_VERSION
            && [
                self.trajectory_id.as_str(),
                self.group_id.as_str(),
                self.task_type.as_str(),
                self.requested_capability.as_str(),
                self.source_ref.as_str(),
                self.input.as_str(),
                self.target.as_str(),
            ]
            .iter()
            .all(|value| !value.trim().is_empty())
            && self.event_sequence_start > 0
            && self.event_sequence_end >= self.event_sequence_start
    }
}

#[derive(Debug)]
struct StoredRecord {
    trajectory_id: String,
    group_id: String,
    task_type: String,
    requested_capability: String,
    input: String,
    target: String,
    source_ref: String,
    payload_sha256: String,
    event_sequence_start: String,
    event_sequence_end: String,
}

#[derive(Debug, Serialize)]
struct DatasetRecordV2<'a> {
    schema_version: &'static str,
    trajectory_id: &'a str,
    group_id: &'a str,
    task_type: &'a str,
    requested_capability: &'a str,
    input: &'a str,
    target: &'a str,
    provenance: ProvenanceRecord<'a>,
}

#[derive(Debug, Serialize)]
struct ProvenanceRecord<'a> {
    source_ref: &'a str,
    payload_sha256: &'a str,
    event_sequence_start: u64,
    event_sequence_end: u64,
}

struct OwnedDatasetRecord {
    trajectory_id: String,
    group_id: String,
    task_type: String,
    requested_capability: String,
    input: String,
    target: String,
    source_ref: String,
    payload_sha256: String,
    event_sequence_start: u64,
    event_sequence_end: u64,
}

impl OwnedDatasetRecord {
    fn from_stored(record: StoredRecord) -> Result<Self, DatasetImportError> {
        let event_sequence_start = record.event_sequence_start.parse::<u64>().map_err(|_| {
            DatasetImportError::Database {
                operation: "read_output",
            }
        })?;
        let event_sequence_end =
            record
                .event_sequence_end
                .parse::<u64>()
                .map_err(|_| DatasetImportError::Database {
                    operation: "read_output",
                })?;
        if event_sequence_start == 0 || event_sequence_end < event_sequence_start {
            return Err(DatasetImportError::Database {
                operation: "read_output",
            });
        }
        Ok(Self {
            trajectory_id: record.trajectory_id,
            group_id: record.group_id,
            task_type: record.task_type,
            requested_capability: record.requested_capability,
            input: record.input,
            target: record.target,
            source_ref: record.source_ref,
            payload_sha256: record.payload_sha256,
            event_sequence_start,
            event_sequence_end,
        })
    }

    fn as_record(&self) -> DatasetRecordV2<'_> {
        DatasetRecordV2 {
            schema_version: DATASET_SCHEMA_VERSION_V2,
            trajectory_id: &self.trajectory_id,
            group_id: &self.group_id,
            task_type: &self.task_type,
            requested_capability: &self.requested_capability,
            input: &self.input,
            target: &self.target,
            provenance: ProvenanceRecord {
                source_ref: &self.source_ref,
                payload_sha256: &self.payload_sha256,
                event_sequence_start: self.event_sequence_start,
                event_sequence_end: self.event_sequence_end,
            },
        }
    }
}

struct SplitWriter {
    file: BufWriter<File>,
    hasher: Sha256,
    count: usize,
    max_record_bytes: usize,
}

impl SplitWriter {
    fn new(
        directory: &Path,
        filename: &str,
        max_record_bytes: usize,
    ) -> Result<Self, DatasetImportError> {
        let file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(directory.join(filename))
            .map_err(|_| DatasetImportError::Io {
                operation: "create_partition",
            })?;
        Ok(Self {
            file: BufWriter::new(file),
            hasher: Sha256::new(),
            count: 0,
            max_record_bytes,
        })
    }

    fn write(&mut self, record: &OwnedDatasetRecord) -> Result<(), DatasetImportError> {
        let bytes = serde_json::to_vec(&record.as_record())
            .map_err(|_| DatasetImportError::SerializationFailed)?;
        if bytes.len().saturating_add(1) > self.max_record_bytes {
            return Err(DatasetImportError::RecordTooLarge {
                line: self.count.saturating_add(1) as u64,
            });
        }
        self.file
            .write_all(&bytes)
            .and_then(|()| self.file.write_all(b"\n"))
            .map_err(|_| DatasetImportError::Io {
                operation: "write_partition",
            })?;
        self.hasher.update(&bytes);
        self.hasher.update(b"\n");
        self.count = self
            .count
            .checked_add(1)
            .ok_or(DatasetImportError::Database {
                operation: "read_output",
            })?;
        Ok(())
    }

    fn finish(mut self) -> Result<(String, usize), DatasetImportError> {
        self.file.flush().map_err(|_| DatasetImportError::Io {
            operation: "write_partition",
        })?;
        let file = self.file.into_inner().map_err(|_| DatasetImportError::Io {
            operation: "write_partition",
        })?;
        file.sync_all().map_err(|_| DatasetImportError::Io {
            operation: "sync_partition",
        })?;
        Ok((digest_hex(&self.hasher.finalize()), self.count))
    }
}

fn read_bounded_line<R: BufRead>(
    reader: &mut R,
    line_number: u64,
    max_record_bytes: usize,
) -> Result<Option<(Vec<u8>, bool)>, DatasetImportError> {
    let mut line = Vec::new();
    loop {
        let available = reader.fill_buf().map_err(|_| DatasetImportError::Io {
            operation: "read_input",
        })?;
        if available.is_empty() {
            return if line.is_empty() {
                Ok(None)
            } else {
                Ok(Some((line, false)))
            };
        }

        let newline = available.iter().position(|byte| *byte == b'\n');
        let take = newline.map_or(available.len(), |index| index + 1);
        if line.len().saturating_add(take) > max_record_bytes {
            return Err(DatasetImportError::RecordTooLarge { line: line_number });
        }
        line.extend_from_slice(&available[..take]);
        reader.consume(take);
        if newline.is_some() {
            return Ok(Some((line, true)));
        }
    }
}

fn content_hash(task_type: &str, capability: &str, input: &str, target: &str) -> [u8; 32] {
    let mut hasher = Sha256::new();
    for field in [task_type, capability, input, target] {
        let bytes = field.as_bytes();
        hasher.update((bytes.len() as u64).to_be_bytes());
        hasher.update(bytes);
    }
    hasher.finalize().into()
}

fn digest_hex(digest: &[u8]) -> String {
    let mut output = String::with_capacity(digest.len() * 2);
    for byte in digest {
        use std::fmt::Write as _;
        write!(&mut output, "{byte:02x}").expect("writing to String cannot fail");
    }
    output
}

fn write_synced_file(
    directory: &Path,
    filename: &str,
    contents: &[u8],
) -> Result<(), DatasetImportError> {
    let path = directory.join(filename);
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
        .map_err(|_| DatasetImportError::Io {
            operation: "write_manifest",
        })?;
    file.write_all(contents)
        .map_err(|_| DatasetImportError::Io {
            operation: "write_manifest",
        })?;
    file.sync_all().map_err(|_| DatasetImportError::Io {
        operation: "write_manifest",
    })
}
