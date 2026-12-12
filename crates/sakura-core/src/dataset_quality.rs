//! Deterministic quality reports and append-only decisions for immutable datasets.
//!
//! The auditor verifies persisted bytes before and after scanning. It does not
//! rewrite dataset files or act as a second dataset builder.

use std::collections::{BTreeMap, BTreeSet};
use std::fs::{self, File, OpenOptions};
use std::io::{self, BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::time::Duration;

use rusqlite::{params, Connection, OpenFlags, OptionalExtension, TransactionBehavior};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::dataset::{DatasetManifest, DatasetSplit};
use crate::dataset_store::{DatasetStore, DatasetStoreError, DEFAULT_MAX_JSONL_RECORD_BYTES};

const QUALITY_DB_FILENAME: &str = ".sakura-dataset-quality.sqlite3";
const QUALITY_DB_APPLICATION_ID: i64 = 0x5341_4B51;
const QUALITY_DB_SCHEMA_VERSION: i64 = 1;
const QUALITY_DB_BUSY_TIMEOUT: Duration = Duration::from_secs(5);
const NORMALIZATION_ALGORITHM: &str = "normalized-whitespace-lowercase-v1";

const CREATE_QUALITY_SCHEMA: &str = "
CREATE TABLE dataset_quality_decisions (
    dataset_id TEXT NOT NULL CHECK(length(trim(dataset_id)) > 0),
    version TEXT NOT NULL CHECK(length(trim(version)) > 0),
    decision TEXT NOT NULL CHECK(decision IN ('accepted', 'quarantined', 'rejected')),
    reason TEXT NOT NULL CHECK(length(trim(reason)) > 0),
    report_sha256 TEXT NOT NULL
        CHECK(length(report_sha256) = 64 AND report_sha256 NOT GLOB '*[^0-9a-f]*'),
    report_json BLOB NOT NULL,
    PRIMARY KEY(dataset_id, version)
) WITHOUT ROWID;

CREATE TRIGGER dataset_quality_decisions_no_update
BEFORE UPDATE ON dataset_quality_decisions
BEGIN
    SELECT RAISE(ABORT, 'dataset quality decisions are immutable');
END;

CREATE TRIGGER dataset_quality_decisions_no_delete
BEFORE DELETE ON dataset_quality_decisions
BEGIN
    SELECT RAISE(ABORT, 'dataset quality decisions are immutable');
END;
";

/// The explicit terminal quality decision for one immutable dataset version.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DatasetQualityDecision {
    Accepted,
    Quarantined,
    Rejected,
}

impl DatasetQualityDecision {
    fn as_str(self) -> &'static str {
        match self {
            Self::Accepted => "accepted",
            Self::Quarantined => "quarantined",
            Self::Rejected => "rejected",
        }
    }
}

/// One partition's verified manifest summary.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DatasetSplitQuality {
    pub count: usize,
    pub sha256: String,
}

/// A normalized-equality collision between two different partitions.
///
/// Text is deliberately omitted; the report retains only split and trajectory
/// references.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct CrossSplitCollision {
    pub left_split: String,
    pub left_trajectory_id: String,
    pub right_split: String,
    pub right_trajectory_id: String,
}

/// Stable, canonical quality report for one verified dataset version.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DatasetQualityReport {
    pub dataset_id: String,
    pub version: String,
    pub manifest_schema_version: String,
    pub seed: u64,
    pub preprocessing_revision: String,
    pub train: DatasetSplitQuality,
    pub validation: DatasetSplitQuality,
    pub test: DatasetSplitQuality,
    pub trajectory_ids_unique: bool,
    pub group_split_isolated: bool,
    pub near_duplicate_algorithm: String,
    pub cross_split_collision_count: usize,
    pub collisions: Vec<CrossSplitCollision>,
    pub decision: DatasetQualityDecision,
    pub reason: String,
    pub report_sha256: String,
}

impl DatasetQualityReport {
    /// Returns deterministic compact JSON bytes, including the report digest.
    pub fn canonical_bytes(&self) -> Result<Vec<u8>, DatasetQualityError> {
        serde_json::to_vec(self).map_err(|_| DatasetQualityError::SerializationFailed)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DatasetQualityError {
    DatasetStore(DatasetStoreError),
    EmptyReason,
    InvalidTransition,
    CorruptReport,
    InvalidRecord { split: &'static str },
    RecordTooLarge { split: &'static str },
    Io { operation: &'static str },
    Database { operation: &'static str },
    SerializationFailed,
}

impl DatasetQualityError {
    /// Stable machine-readable error identifier.
    #[must_use]
    pub fn code(&self) -> &'static str {
        match self {
            Self::DatasetStore(error) => error.code(),
            Self::EmptyReason => "dataset_quality.empty_reason",
            Self::InvalidTransition => "dataset_quality.invalid_transition",
            Self::CorruptReport => "dataset_quality.corrupt_report",
            Self::InvalidRecord { .. } => "dataset_quality.invalid_record",
            Self::RecordTooLarge { .. } => "dataset_quality.record_too_large",
            Self::Io { operation } => match *operation {
                "open_partition" => "dataset_quality.open_partition_failed",
                "read_partition" => "dataset_quality.read_partition_failed",
                "open_database" => "dataset_quality.open_database_failed",
                _ => "dataset_quality.io_failed",
            },
            Self::Database { operation } => match *operation {
                "schema" => "dataset_quality.database_schema_failed",
                "insert" => "dataset_quality.database_insert_failed",
                "query" => "dataset_quality.database_query_failed",
                _ => "dataset_quality.database_failed",
            },
            Self::SerializationFailed => "dataset_quality.serialization_failed",
        }
    }
}

impl std::fmt::Display for DatasetQualityError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(self.code())
    }
}

impl std::error::Error for DatasetQualityError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::DatasetStore(error) => Some(error),
            _ => None,
        }
    }
}

impl From<DatasetStoreError> for DatasetQualityError {
    fn from(error: DatasetStoreError) -> Self {
        Self::DatasetStore(error)
    }
}

/// Audits an already-published dataset version and records one immutable
/// Accepted, Quarantined, or Rejected decision in a separate SQLite sidecar.
#[derive(Debug, Clone)]
pub struct DatasetQualityService {
    store: DatasetStore,
}

impl DatasetQualityService {
    #[must_use]
    pub fn new(store: DatasetStore) -> Self {
        Self { store }
    }

    /// Verifies and audits a version, then explicitly records its decision.
    ///
    /// Repeated evaluation is idempotent only when it produces the exact same
    /// canonical report. A different decision or report is an invalid
    /// transition; dataset files are never modified.
    pub fn evaluate(
        &self,
        dataset_id: &str,
        version: &str,
    ) -> Result<DatasetQualityReport, DatasetQualityError> {
        let manifest = self.store.verify(dataset_id, version)?;
        let scan = self.scan_version(dataset_id, version)?;
        self.store.verify(dataset_id, version)?;

        let (decision, reason) = if !scan.trajectory_ids_unique {
            (
                DatasetQualityDecision::Quarantined,
                "duplicate_trajectory_id",
            )
        } else if !scan.group_split_isolated {
            (DatasetQualityDecision::Quarantined, "group_split_leakage")
        } else if !scan.collisions.is_empty() {
            (
                DatasetQualityDecision::Quarantined,
                "cross_split_normalized_collision",
            )
        } else {
            (
                DatasetQualityDecision::Accepted,
                "all_quality_checks_passed",
            )
        };

        let report = build_report(&manifest, scan, decision, reason.to_owned())?;
        self.record_decision(&report)?;
        Ok(report)
    }

    /// Records an explicit rejection after verifying and scanning the version.
    ///
    /// A rejected version cannot later transition to Accepted or Quarantined.
    pub fn reject(
        &self,
        dataset_id: &str,
        version: &str,
        reason: &str,
    ) -> Result<DatasetQualityReport, DatasetQualityError> {
        if reason.trim().is_empty() {
            return Err(DatasetQualityError::EmptyReason);
        }
        let manifest = self.store.verify(dataset_id, version)?;
        let scan = self.scan_version(dataset_id, version)?;
        self.store.verify(dataset_id, version)?;
        let report = build_report(
            &manifest,
            scan,
            DatasetQualityDecision::Rejected,
            reason.trim().to_owned(),
        )?;
        self.record_decision(&report)?;
        Ok(report)
    }

    /// Returns the persisted decision. An unverified or missing version never
    /// receives an implicit Accepted result; no sidecar row means Unknown.
    pub fn decision(
        &self,
        dataset_id: &str,
        version: &str,
    ) -> Result<Option<DatasetQualityDecision>, DatasetQualityError> {
        let manifest = self.store.verify(dataset_id, version)?;
        let path = self.quality_database_path(false)?;
        if !path.exists() {
            return Ok(None);
        }
        let connection = open_quality_database(&path)?;
        let stored: Option<(String, String, String, Vec<u8>)> = connection
            .query_row(
                "SELECT decision, reason, report_sha256, report_json
                 FROM dataset_quality_decisions
                 WHERE dataset_id = ?1 AND version = ?2",
                params![dataset_id, version],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)),
            )
            .optional()
            .map_err(|_| DatasetQualityError::Database { operation: "query" })?;

        let Some((decision, reason, digest, report_bytes)) = stored else {
            return Ok(None);
        };
        let report: DatasetQualityReport = serde_json::from_slice(&report_bytes)
            .map_err(|_| DatasetQualityError::CorruptReport)?;
        if report.dataset_id != dataset_id
            || report.version != version
            || report.manifest_schema_version != manifest.schema_version
            || report.seed != manifest.seed
            || report.preprocessing_revision != manifest.preprocessing_revision
            || report.train.count != manifest.split_count(DatasetSplit::Train)
            || report.train.sha256 != manifest.split_sha256(DatasetSplit::Train)
            || report.validation.count != manifest.split_count(DatasetSplit::Validation)
            || report.validation.sha256 != manifest.split_sha256(DatasetSplit::Validation)
            || report.test.count != manifest.split_count(DatasetSplit::Test)
            || report.test.sha256 != manifest.split_sha256(DatasetSplit::Test)
            || report.decision.as_str() != decision
            || report.reason != reason
            || report.report_sha256 != digest
            || report.canonical_bytes()? != report_bytes
            || report.report_sha256 != report_digest(&report)?
            || report.cross_split_collision_count != report.collisions.len()
        {
            return Err(DatasetQualityError::CorruptReport);
        }
        Ok(Some(report.decision))
    }

    fn scan_version(
        &self,
        dataset_id: &str,
        version: &str,
    ) -> Result<QualityScan, DatasetQualityError> {
        let root =
            fs::canonicalize(self.store.root_path()).map_err(|_| DatasetQualityError::Io {
                operation: "open_partition",
            })?;
        let version_path = root.join(dataset_id).join(version);
        let mut trajectory_ids = BTreeSet::new();
        let mut groups = BTreeMap::<String, QualitySplit>::new();
        let mut normalized = BTreeMap::<(String, String), BTreeMap<QualitySplit, String>>::new();
        let mut collisions = BTreeSet::new();
        let mut ids_unique = true;
        let mut groups_isolated = true;

        for split in [
            QualitySplit::Train,
            QualitySplit::Validation,
            QualitySplit::Test,
        ] {
            let path = version_path.join(split.filename());
            let metadata = fs::symlink_metadata(&path).map_err(|_| DatasetQualityError::Io {
                operation: "open_partition",
            })?;
            if metadata.file_type().is_symlink() || !metadata.is_file() {
                return Err(DatasetQualityError::Io {
                    operation: "open_partition",
                });
            }
            let file = File::open(&path).map_err(|_| DatasetQualityError::Io {
                operation: "open_partition",
            })?;
            let mut reader = BufReader::new(file);
            while let Some(line) = read_bounded_line(&mut reader, split)? {
                if line.len() <= 1 || line.last() != Some(&b'\n') {
                    return Err(DatasetQualityError::InvalidRecord {
                        split: split.as_str(),
                    });
                }
                let record: QualityRecord = serde_json::from_slice(&line[..line.len() - 1])
                    .map_err(|_| DatasetQualityError::InvalidRecord {
                        split: split.as_str(),
                    })?;
                if !record.is_valid() {
                    return Err(DatasetQualityError::InvalidRecord {
                        split: split.as_str(),
                    });
                }

                if !trajectory_ids.insert(record.trajectory_id.clone()) {
                    ids_unique = false;
                }
                match groups.get(&record.group_id) {
                    Some(existing) if *existing != split => groups_isolated = false,
                    Some(_) => {}
                    None => {
                        groups.insert(record.group_id.clone(), split);
                    }
                }

                let key = (
                    normalize_text(&record.input),
                    normalize_text(&record.target),
                );
                let occurrences = normalized.entry(key).or_default();
                for (other_split, other_id) in occurrences.iter() {
                    if *other_split != split {
                        collisions.insert(CrossSplitCollision {
                            left_split: other_split.as_str().to_owned(),
                            left_trajectory_id: other_id.clone(),
                            right_split: split.as_str().to_owned(),
                            right_trajectory_id: record.trajectory_id.clone(),
                        });
                    }
                }
                occurrences
                    .entry(split)
                    .or_insert_with(|| record.trajectory_id);
            }
        }

        Ok(QualityScan {
            trajectory_ids_unique: ids_unique,
            group_split_isolated: groups_isolated,
            collisions: collisions.into_iter().collect(),
        })
    }

    fn record_decision(&self, report: &DatasetQualityReport) -> Result<(), DatasetQualityError> {
        let path = self.quality_database_path(true)?;
        let mut connection = open_quality_database(&path)?;
        let bytes = report.canonical_bytes()?;
        let transaction = connection
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(|_| DatasetQualityError::Database {
                operation: "insert",
            })?;
        let existing: Option<(String, String, String, Vec<u8>)> = transaction
            .query_row(
                "SELECT decision, reason, report_sha256, report_json
                 FROM dataset_quality_decisions
                 WHERE dataset_id = ?1 AND version = ?2",
                params![report.dataset_id, report.version],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)),
            )
            .optional()
            .map_err(|_| DatasetQualityError::Database { operation: "query" })?;

        if let Some((decision, reason, digest, existing_bytes)) = existing {
            if decision == report.decision.as_str()
                && reason == report.reason
                && digest == report.report_sha256
                && existing_bytes == bytes
            {
                return Ok(());
            }
            return Err(DatasetQualityError::InvalidTransition);
        }

        transaction
            .execute(
                "INSERT INTO dataset_quality_decisions (
                    dataset_id, version, decision, reason, report_sha256, report_json
                 ) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                params![
                    report.dataset_id,
                    report.version,
                    report.decision.as_str(),
                    report.reason,
                    report.report_sha256,
                    bytes
                ],
            )
            .map_err(|_| DatasetQualityError::Database {
                operation: "insert",
            })?;
        transaction
            .commit()
            .map_err(|_| DatasetQualityError::Database {
                operation: "insert",
            })?;
        Ok(())
    }

    fn quality_database_path(&self, create: bool) -> Result<PathBuf, DatasetQualityError> {
        let root =
            fs::canonicalize(self.store.root_path()).map_err(|_| DatasetQualityError::Io {
                operation: "open_database",
            })?;
        let path = root.join(QUALITY_DB_FILENAME);
        match fs::symlink_metadata(&path) {
            Ok(metadata) => {
                if metadata.file_type().is_symlink() || !metadata.is_file() {
                    return Err(DatasetQualityError::Io {
                        operation: "open_database",
                    });
                }
            }
            Err(error) if error.kind() == io::ErrorKind::NotFound && create => {
                match OpenOptions::new().write(true).create_new(true).open(&path) {
                    Ok(_) => {}
                    Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {}
                    Err(_) => {
                        return Err(DatasetQualityError::Io {
                            operation: "open_database",
                        });
                    }
                }
            }
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            Err(_) => {
                return Err(DatasetQualityError::Io {
                    operation: "open_database",
                });
            }
        }
        Ok(path)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum QualitySplit {
    Train,
    Validation,
    Test,
}

impl QualitySplit {
    const fn filename(self) -> &'static str {
        match self {
            Self::Train => "train.jsonl",
            Self::Validation => "validation.jsonl",
            Self::Test => "test.jsonl",
        }
    }

    const fn as_str(self) -> &'static str {
        match self {
            Self::Train => "train",
            Self::Validation => "validation",
            Self::Test => "test",
        }
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct QualityRecord {
    schema_version: String,
    trajectory_id: String,
    group_id: String,
    task_type: String,
    requested_capability: String,
    input: String,
    target: String,
    #[serde(default)]
    provenance: Option<QualityProvenance>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct QualityProvenance {
    source_ref: String,
    payload_sha256: String,
    event_sequence_start: u64,
    event_sequence_end: u64,
}

impl QualityRecord {
    fn is_valid(&self) -> bool {
        let fields_are_non_empty = [
            self.trajectory_id.as_str(),
            self.group_id.as_str(),
            self.task_type.as_str(),
            self.requested_capability.as_str(),
            self.input.as_str(),
            self.target.as_str(),
        ]
        .iter()
        .all(|value| !value.trim().is_empty());

        if !fields_are_non_empty {
            return false;
        }

        match (self.schema_version.as_str(), &self.provenance) {
            ("sakura.dataset-example.v1", None) => true,
            ("sakura.dataset-example.v2", Some(provenance)) => {
                !provenance.source_ref.trim().is_empty()
                    && is_sha256_hex(&provenance.payload_sha256)
                    && provenance.event_sequence_start > 0
                    && provenance.event_sequence_end >= provenance.event_sequence_start
            }
            _ => false,
        }
    }
}

struct QualityScan {
    trajectory_ids_unique: bool,
    group_split_isolated: bool,
    collisions: Vec<CrossSplitCollision>,
}

#[derive(Serialize)]
struct QualityReportBody {
    dataset_id: String,
    version: String,
    manifest_schema_version: String,
    seed: u64,
    preprocessing_revision: String,
    train: DatasetSplitQuality,
    validation: DatasetSplitQuality,
    test: DatasetSplitQuality,
    trajectory_ids_unique: bool,
    group_split_isolated: bool,
    near_duplicate_algorithm: String,
    cross_split_collision_count: usize,
    collisions: Vec<CrossSplitCollision>,
    decision: DatasetQualityDecision,
    reason: String,
}

fn build_report(
    manifest: &DatasetManifest,
    scan: QualityScan,
    decision: DatasetQualityDecision,
    reason: String,
) -> Result<DatasetQualityReport, DatasetQualityError> {
    let body = QualityReportBody {
        dataset_id: manifest.dataset_id.clone(),
        version: manifest.version.clone(),
        manifest_schema_version: manifest.schema_version.clone(),
        seed: manifest.seed,
        preprocessing_revision: manifest.preprocessing_revision.clone(),
        train: DatasetSplitQuality {
            count: manifest.split_count(DatasetSplit::Train),
            sha256: manifest.split_sha256(DatasetSplit::Train).to_owned(),
        },
        validation: DatasetSplitQuality {
            count: manifest.split_count(DatasetSplit::Validation),
            sha256: manifest.split_sha256(DatasetSplit::Validation).to_owned(),
        },
        test: DatasetSplitQuality {
            count: manifest.split_count(DatasetSplit::Test),
            sha256: manifest.split_sha256(DatasetSplit::Test).to_owned(),
        },
        trajectory_ids_unique: scan.trajectory_ids_unique,
        group_split_isolated: scan.group_split_isolated,
        near_duplicate_algorithm: NORMALIZATION_ALGORITHM.to_owned(),
        cross_split_collision_count: scan.collisions.len(),
        collisions: scan.collisions,
        decision,
        reason,
    };
    let body_bytes =
        serde_json::to_vec(&body).map_err(|_| DatasetQualityError::SerializationFailed)?;
    let report_sha256 = sha256_hex(&body_bytes);
    Ok(DatasetQualityReport {
        dataset_id: body.dataset_id,
        version: body.version,
        manifest_schema_version: body.manifest_schema_version,
        seed: body.seed,
        preprocessing_revision: body.preprocessing_revision,
        train: body.train,
        validation: body.validation,
        test: body.test,
        trajectory_ids_unique: body.trajectory_ids_unique,
        group_split_isolated: body.group_split_isolated,
        near_duplicate_algorithm: body.near_duplicate_algorithm,
        cross_split_collision_count: body.cross_split_collision_count,
        collisions: body.collisions,
        decision: body.decision,
        reason: body.reason,
        report_sha256,
    })
}

fn report_digest(report: &DatasetQualityReport) -> Result<String, DatasetQualityError> {
    let body = QualityReportBody {
        dataset_id: report.dataset_id.clone(),
        version: report.version.clone(),
        manifest_schema_version: report.manifest_schema_version.clone(),
        seed: report.seed,
        preprocessing_revision: report.preprocessing_revision.clone(),
        train: report.train.clone(),
        validation: report.validation.clone(),
        test: report.test.clone(),
        trajectory_ids_unique: report.trajectory_ids_unique,
        group_split_isolated: report.group_split_isolated,
        near_duplicate_algorithm: report.near_duplicate_algorithm.clone(),
        cross_split_collision_count: report.cross_split_collision_count,
        collisions: report.collisions.clone(),
        decision: report.decision,
        reason: report.reason.clone(),
    };
    let bytes = serde_json::to_vec(&body).map_err(|_| DatasetQualityError::SerializationFailed)?;
    Ok(sha256_hex(&bytes))
}

fn normalize_text(value: &str) -> String {
    let mut normalized = String::new();
    for (index, word) in value.split_whitespace().enumerate() {
        if index > 0 {
            normalized.push(' ');
        }
        for character in word.chars() {
            normalized.extend(character.to_lowercase());
        }
    }
    normalized
}

fn read_bounded_line<R: BufRead>(
    reader: &mut R,
    split: QualitySplit,
) -> Result<Option<Vec<u8>>, DatasetQualityError> {
    let mut line = Vec::new();
    loop {
        let available = reader.fill_buf().map_err(|_| DatasetQualityError::Io {
            operation: "read_partition",
        })?;
        if available.is_empty() {
            return if line.is_empty() {
                Ok(None)
            } else {
                Ok(Some(line))
            };
        }
        let newline = available.iter().position(|byte| *byte == b'\n');
        let take = newline.map_or(available.len(), |index| index + 1);
        if line.len().saturating_add(take) > DEFAULT_MAX_JSONL_RECORD_BYTES {
            return Err(DatasetQualityError::RecordTooLarge {
                split: split.as_str(),
            });
        }
        line.extend_from_slice(&available[..take]);
        reader.consume(take);
        if newline.is_some() {
            return Ok(Some(line));
        }
    }
}

fn open_quality_database(path: &Path) -> Result<Connection, DatasetQualityError> {
    let metadata = fs::symlink_metadata(path).map_err(|_| DatasetQualityError::Io {
        operation: "open_database",
    })?;
    if metadata.file_type().is_symlink() || !metadata.is_file() {
        return Err(DatasetQualityError::Io {
            operation: "open_database",
        });
    }
    let connection =
        Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_WRITE).map_err(|_| {
            DatasetQualityError::Io {
                operation: "open_database",
            }
        })?;
    connection
        .busy_timeout(QUALITY_DB_BUSY_TIMEOUT)
        .map_err(|_| DatasetQualityError::Database {
            operation: "schema",
        })?;
    connection
        .pragma_update(None, "trusted_schema", "OFF")
        .and_then(|()| connection.pragma_update(None, "journal_mode", "DELETE"))
        .and_then(|()| connection.pragma_update(None, "synchronous", "FULL"))
        .and_then(|()| connection.pragma_update(None, "mmap_size", 0_i64))
        .and_then(|()| connection.pragma_update(None, "temp_store", 1_i64))
        .map_err(|_| DatasetQualityError::Database {
            operation: "schema",
        })?;

    let schema_version: i64 = connection
        .pragma_query_value(None, "user_version", |row| row.get(0))
        .map_err(|_| DatasetQualityError::Database {
            operation: "schema",
        })?;
    let application_id: i64 = connection
        .pragma_query_value(None, "application_id", |row| row.get(0))
        .map_err(|_| DatasetQualityError::Database {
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
                .map_err(|_| DatasetQualityError::Database {
                    operation: "schema",
                })?;
            if existing_tables != 0 {
                return Err(DatasetQualityError::Database {
                    operation: "schema",
                });
            }
            connection
                .execute_batch(CREATE_QUALITY_SCHEMA)
                .and_then(|()| {
                    connection.execute_batch(&format!(
                        "PRAGMA application_id = {QUALITY_DB_APPLICATION_ID};
                         PRAGMA user_version = {QUALITY_DB_SCHEMA_VERSION};"
                    ))
                })
                .map_err(|_| DatasetQualityError::Database {
                    operation: "schema",
                })?;
        }
        (QUALITY_DB_SCHEMA_VERSION, QUALITY_DB_APPLICATION_ID) => {
            let required_objects: i64 = connection
                .query_row(
                    "SELECT COUNT(*) FROM sqlite_master
                     WHERE (type = 'table' AND name = 'dataset_quality_decisions')
                        OR (type = 'trigger' AND name IN (
                            'dataset_quality_decisions_no_update',
                            'dataset_quality_decisions_no_delete'
                        ))",
                    [],
                    |row| row.get(0),
                )
                .map_err(|_| DatasetQualityError::Database {
                    operation: "schema",
                })?;
            if required_objects != 3 {
                return Err(DatasetQualityError::Database {
                    operation: "schema",
                });
            }
        }
        _ => {
            return Err(DatasetQualityError::Database {
                operation: "schema",
            });
        }
    }

    let integrity: String = connection
        .query_row("PRAGMA quick_check(1)", [], |row| row.get(0))
        .map_err(|_| DatasetQualityError::Database {
            operation: "schema",
        })?;
    if integrity != "ok" {
        return Err(DatasetQualityError::Database {
            operation: "schema",
        });
    }
    Ok(connection)
}

fn is_sha256_hex(value: &str) -> bool {
    value.len() == 64
        && value
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
}

fn sha256_hex(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    let mut output = String::with_capacity(64);
    for byte in digest {
        use std::fmt::Write as _;
        write!(&mut output, "{byte:02x}").expect("writing to String cannot fail");
    }
    output
}
