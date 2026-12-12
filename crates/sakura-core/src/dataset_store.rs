//! Durable, immutable publication of dataset artifacts.
//!
//! Publication uses a staging directory on the destination filesystem, syncs
//! each file, and atomically renames the completed directory into place.
//! This persists the already-built artifact; it does not make DatasetBuilder
//! bounded-memory.

use std::fs::{self, File, OpenOptions};
use std::io::{self, BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use serde::Deserialize;
use sha2::{Digest, Sha256};

use crate::dataset::{DatasetArtifact, DatasetManifest, DatasetSplit};

static NEXT_STAGING_ID: AtomicU64 = AtomicU64::new(0);

/// Default upper bound for one serialized JSONL record during verification.
pub const DEFAULT_MAX_JSONL_RECORD_BYTES: usize = 1024 * 1024;

const DATASET_RECORD_SCHEMA_VERSION: &str = "sakura.dataset-example.v1";
const DATASET_RECORD_SCHEMA_VERSION_V2: &str = "sakura.dataset-example.v2";

/// Stable failures from dataset publication.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DatasetStoreError {
    InvalidPathComponent,
    VersionAlreadyExists,
    ManifestMismatch,
    ChecksumMismatch { split: DatasetSplit },
    CountMismatch { split: DatasetSplit },
    RecordTooLarge { split: DatasetSplit },
    InvalidJsonlRecord { split: DatasetSplit },
    Io { operation: &'static str },
    DurabilityUncertain,
}

impl DatasetStoreError {
    /// Returns a stable machine-readable error identifier.
    #[must_use]
    pub fn code(self) -> &'static str {
        match self {
            Self::InvalidPathComponent => "dataset_store.invalid_path_component",
            Self::VersionAlreadyExists => "dataset_store.version_already_exists",
            Self::ManifestMismatch => "dataset_store.manifest_mismatch",
            Self::ChecksumMismatch { .. } => "dataset_store.checksum_mismatch",
            Self::CountMismatch { .. } => "dataset_store.count_mismatch",
            Self::RecordTooLarge { .. } => "dataset_store.record_too_large",
            Self::InvalidJsonlRecord { .. } => "dataset_store.invalid_jsonl_record",
            Self::Io { operation } => match operation {
                "create_root" => "dataset_store.create_root_failed",
                "create_parent" => "dataset_store.create_parent_failed",
                "create_staging" => "dataset_store.create_staging_failed",
                "create_file" => "dataset_store.create_file_failed",
                "write_file" => "dataset_store.write_file_failed",
                "sync_file" => "dataset_store.sync_file_failed",
                "sync_staging" => "dataset_store.sync_staging_failed",
                "publish" => "dataset_store.publish_failed",
                "read_manifest" => "dataset_store.read_manifest_failed",
                "read_split" => "dataset_store.read_split_failed",
                _ => "dataset_store.io_failed",
            },
            Self::DurabilityUncertain => "dataset_store.durability_uncertain",
        }
    }
}

/// Publishes immutable dataset versions beneath a caller-selected root.
#[derive(Debug, Clone)]
pub struct DatasetStore {
    root: PathBuf,
}

impl DatasetStore {
    /// Creates a store rooted at `root`. The directory is created on publish.
    #[must_use]
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self { root: root.into() }
    }

    pub(crate) fn root_path(&self) -> &Path {
        &self.root
    }

    /// Loads a published manifest and verifies every persisted partition.
    ///
    /// Verification is streaming and uses a 1 MiB default record limit. It
    /// does not deserialize records into TrainingExample, so it cannot bypass
    /// the published-trajectory eligibility constructor.
    pub fn verify(
        &self,
        dataset_id: &str,
        version: &str,
    ) -> Result<DatasetManifest, DatasetStoreError> {
        self.verify_streaming(dataset_id, version, DEFAULT_MAX_JSONL_RECORD_BYTES)
    }

    /// Verifies persisted JSONL partitions with bounded per-record memory.
    ///
    /// The reader retains at most one record (up to max_record_bytes) plus
    /// parser state at a time. SHA-256 and record counts are updated
    /// incrementally. Every record must be newline-terminated, valid JSON,
    /// match the current dataset-example schema, and contain non-empty fields.
    /// This validates the persisted representation; it does not create
    /// TrainingExample values or grant training eligibility.
    pub fn verify_streaming(
        &self,
        dataset_id: &str,
        version: &str,
        max_record_bytes: usize,
    ) -> Result<DatasetManifest, DatasetStoreError> {
        validate_component(dataset_id)?;
        validate_component(version)?;

        let canonical_root = fs::canonicalize(&self.root).map_err(|_| DatasetStoreError::Io {
            operation: "create_root",
        })?;
        let dataset_parent = canonical_root.join(dataset_id);
        let parent_metadata =
            fs::symlink_metadata(&dataset_parent).map_err(|_| DatasetStoreError::Io {
                operation: "create_parent",
            })?;
        if parent_metadata.file_type().is_symlink() || !parent_metadata.is_dir() {
            return Err(DatasetStoreError::InvalidPathComponent);
        }
        let canonical_parent =
            fs::canonicalize(&dataset_parent).map_err(|_| DatasetStoreError::Io {
                operation: "create_parent",
            })?;
        if !canonical_parent.starts_with(&canonical_root) {
            return Err(DatasetStoreError::InvalidPathComponent);
        }

        let published_path = canonical_parent.join(version);
        let metadata =
            fs::symlink_metadata(&published_path).map_err(|_| DatasetStoreError::Io {
                operation: "read_manifest",
            })?;
        if metadata.file_type().is_symlink() || !metadata.is_dir() {
            return Err(DatasetStoreError::InvalidPathComponent);
        }

        let manifest_path = published_path.join("manifest.json");
        let manifest_metadata =
            fs::symlink_metadata(&manifest_path).map_err(|_| DatasetStoreError::Io {
                operation: "read_manifest",
            })?;
        if manifest_metadata.file_type().is_symlink() || !manifest_metadata.is_file() {
            return Err(DatasetStoreError::InvalidPathComponent);
        }
        let manifest_bytes = fs::read(manifest_path).map_err(|_| DatasetStoreError::Io {
            operation: "read_manifest",
        })?;
        let manifest: DatasetManifest = serde_json::from_slice(&manifest_bytes)
            .map_err(|_| DatasetStoreError::ManifestMismatch)?;
        let canonical_manifest = serde_json::to_vec_pretty(&manifest)
            .map_err(|_| DatasetStoreError::ManifestMismatch)?;
        if canonical_manifest != manifest_bytes
            || manifest.dataset_id != dataset_id
            || manifest.version != version
            || !matches!(
                manifest.schema_version.as_str(),
                DATASET_RECORD_SCHEMA_VERSION | DATASET_RECORD_SCHEMA_VERSION_V2
            )
        {
            return Err(DatasetStoreError::ManifestMismatch);
        }

        for (split, filename) in [
            (DatasetSplit::Train, "train.jsonl"),
            (DatasetSplit::Validation, "validation.jsonl"),
            (DatasetSplit::Test, "test.jsonl"),
        ] {
            let split_path = published_path.join(filename);
            let split_metadata =
                fs::symlink_metadata(&split_path).map_err(|_| DatasetStoreError::Io {
                    operation: "read_split",
                })?;
            if split_metadata.file_type().is_symlink() || !split_metadata.is_file() {
                return Err(DatasetStoreError::InvalidPathComponent);
            }
            verify_jsonl_partition(
                &split_path,
                split,
                &manifest.schema_version,
                manifest.split_sha256(split),
                manifest.split_count(split),
                max_record_bytes,
            )?;
        }
        Ok(manifest)
    }
    /// Runs a bounded-memory dataset writer inside a same-filesystem staging
    /// directory and atomically publishes the completed directory.
    ///
    /// The callback owns file creation and validation. Its result is returned
    /// only after the staging directory has been synced and renamed into the
    /// immutable dataset version path.
    pub(crate) fn publish_generated<T, E, F>(
        &self,
        dataset_id: &str,
        version: &str,
        build: F,
    ) -> Result<(PathBuf, T), E>
    where
        E: From<DatasetStoreError>,
        F: FnOnce(&Path) -> Result<T, E>,
    {
        validate_component(dataset_id).map_err(E::from)?;
        validate_component(version).map_err(E::from)?;

        fs::create_dir_all(&self.root).map_err(|_| {
            E::from(DatasetStoreError::Io {
                operation: "create_root",
            })
        })?;
        let canonical_root = fs::canonicalize(&self.root).map_err(|_| {
            E::from(DatasetStoreError::Io {
                operation: "create_root",
            })
        })?;
        let dataset_parent = canonical_root.join(dataset_id);
        fs::create_dir_all(&dataset_parent).map_err(|_| {
            E::from(DatasetStoreError::Io {
                operation: "create_parent",
            })
        })?;
        let parent_metadata = fs::symlink_metadata(&dataset_parent).map_err(|_| {
            E::from(DatasetStoreError::Io {
                operation: "create_parent",
            })
        })?;
        if parent_metadata.file_type().is_symlink() || !parent_metadata.is_dir() {
            return Err(E::from(DatasetStoreError::InvalidPathComponent));
        }
        let canonical_parent = fs::canonicalize(&dataset_parent).map_err(|_| {
            E::from(DatasetStoreError::Io {
                operation: "create_parent",
            })
        })?;
        if !canonical_parent.starts_with(&canonical_root) {
            return Err(E::from(DatasetStoreError::InvalidPathComponent));
        }

        let published_path = canonical_parent.join(version);
        match fs::symlink_metadata(&published_path) {
            Ok(_) => return Err(E::from(DatasetStoreError::VersionAlreadyExists)),
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            Err(_) => {
                return Err(E::from(DatasetStoreError::Io {
                    operation: "publish",
                }));
            }
        }

        let staging_path = create_staging_dir(&canonical_parent).map_err(E::from)?;
        let mut staging = StagingDirectory::new(staging_path.clone());
        let value = build(&staging_path)?;

        File::open(&staging_path)
            .and_then(|directory| directory.sync_all())
            .map_err(|_| {
                E::from(DatasetStoreError::Io {
                    operation: "sync_staging",
                })
            })?;

        fs::rename(staging.path(), &published_path).map_err(|error| {
            if error.kind() == io::ErrorKind::AlreadyExists || published_path.exists() {
                E::from(DatasetStoreError::VersionAlreadyExists)
            } else {
                E::from(DatasetStoreError::Io {
                    operation: "publish",
                })
            }
        })?;
        staging.disarm();

        File::open(&canonical_parent)
            .and_then(|directory| directory.sync_all())
            .map_err(|_| E::from(DatasetStoreError::DurabilityUncertain))?;

        Ok((published_path, value))
    }

    /// Writes and atomically publishes one complete dataset version.
    ///
    /// The returned path is visible only after all payload files have been
    /// written and synced. Existing versions are never overwritten.
    pub fn publish(&self, artifact: &DatasetArtifact) -> Result<PathBuf, DatasetStoreError> {
        let manifest = artifact.manifest();
        validate_component(&manifest.dataset_id)?;
        validate_component(&manifest.version)?;
        verify_artifact(artifact)?;

        fs::create_dir_all(&self.root).map_err(|_| DatasetStoreError::Io {
            operation: "create_root",
        })?;
        let canonical_root = fs::canonicalize(&self.root).map_err(|_| DatasetStoreError::Io {
            operation: "create_root",
        })?;

        let dataset_parent = canonical_root.join(&manifest.dataset_id);
        fs::create_dir_all(&dataset_parent).map_err(|_| DatasetStoreError::Io {
            operation: "create_parent",
        })?;
        let parent_metadata =
            fs::symlink_metadata(&dataset_parent).map_err(|_| DatasetStoreError::Io {
                operation: "create_parent",
            })?;
        if parent_metadata.file_type().is_symlink() || !parent_metadata.is_dir() {
            return Err(DatasetStoreError::InvalidPathComponent);
        }
        let canonical_parent =
            fs::canonicalize(&dataset_parent).map_err(|_| DatasetStoreError::Io {
                operation: "create_parent",
            })?;
        if !canonical_parent.starts_with(&canonical_root) {
            return Err(DatasetStoreError::InvalidPathComponent);
        }

        let published_path = canonical_parent.join(&manifest.version);
        if published_path.exists() {
            return Err(DatasetStoreError::VersionAlreadyExists);
        }

        let staging_path = create_staging_dir(&canonical_parent)?;
        let mut staging = StagingDirectory::new(staging_path.clone());

        write_synced_file(
            &staging_path,
            "train.jsonl",
            artifact.split_bytes(DatasetSplit::Train),
        )?;
        write_synced_file(
            &staging_path,
            "validation.jsonl",
            artifact.split_bytes(DatasetSplit::Validation),
        )?;
        write_synced_file(
            &staging_path,
            "test.jsonl",
            artifact.split_bytes(DatasetSplit::Test),
        )?;
        write_synced_file(&staging_path, "manifest.json", artifact.manifest_json())?;

        File::open(&staging_path)
            .and_then(|directory| directory.sync_all())
            .map_err(|_| DatasetStoreError::Io {
                operation: "sync_staging",
            })?;

        fs::rename(staging.path(), &published_path).map_err(|error| {
            if error.kind() == io::ErrorKind::AlreadyExists || published_path.exists() {
                DatasetStoreError::VersionAlreadyExists
            } else {
                DatasetStoreError::Io {
                    operation: "publish",
                }
            }
        })?;
        staging.disarm();

        File::open(&canonical_parent)
            .and_then(|directory| directory.sync_all())
            .map_err(|_| DatasetStoreError::DurabilityUncertain)?;

        Ok(published_path)
    }
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct DatasetRecordEnvelope {
    schema_version: String,
    trajectory_id: String,
    group_id: String,
    task_type: String,
    requested_capability: String,
    input: String,
    target: String,
    #[serde(default)]
    provenance: Option<DatasetProvenanceEnvelope>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct DatasetProvenanceEnvelope {
    source_ref: String,
    payload_sha256: String,
    event_sequence_start: u64,
    event_sequence_end: u64,
}

impl DatasetRecordEnvelope {
    fn validate(&self, expected_schema_version: &str) -> bool {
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

        if !fields_are_non_empty || self.schema_version != expected_schema_version {
            return false;
        }

        match (expected_schema_version, &self.provenance) {
            (DATASET_RECORD_SCHEMA_VERSION, None) => true,
            (DATASET_RECORD_SCHEMA_VERSION_V2, Some(provenance)) => {
                !provenance.source_ref.trim().is_empty()
                    && provenance.payload_sha256
                        == crate::dataset::training_payload_sha256(&self.input, &self.target)
                    && provenance.event_sequence_start > 0
                    && provenance.event_sequence_end >= provenance.event_sequence_start
            }
            _ => false,
        }
    }
}

fn verify_jsonl_partition(
    path: &Path,
    split: DatasetSplit,
    expected_schema_version: &str,
    expected_sha256: &str,
    expected_count: usize,
    max_record_bytes: usize,
) -> Result<(), DatasetStoreError> {
    let file = File::open(path).map_err(|_| DatasetStoreError::Io {
        operation: "read_split",
    })?;
    let mut reader = BufReader::new(file);
    let mut hasher = Sha256::new();
    let mut count = 0usize;
    let mut invalid_record = false;

    while let Some((line, terminated)) = read_bounded_line(&mut reader, split, max_record_bytes)? {
        if !terminated || line.len() <= 1 {
            invalid_record = true;
        } else {
            let record_bytes = &line[..line.len() - 1];
            let parsed = serde_json::from_slice::<DatasetRecordEnvelope>(record_bytes);
            match parsed {
                Ok(record) if record.validate(expected_schema_version) => {}
                _ => invalid_record = true,
            }
        }

        hasher.update(&line);
        if terminated {
            count = count
                .checked_add(1)
                .ok_or(DatasetStoreError::CountMismatch { split })?;
        }
    }

    let digest = hasher.finalize();
    if digest_hex(&digest) != expected_sha256 {
        return Err(DatasetStoreError::ChecksumMismatch { split });
    }
    if invalid_record {
        return Err(DatasetStoreError::InvalidJsonlRecord { split });
    }
    if count != expected_count {
        return Err(DatasetStoreError::CountMismatch { split });
    }
    Ok(())
}

fn read_bounded_line<R: BufRead>(
    reader: &mut R,
    split: DatasetSplit,
    max_record_bytes: usize,
) -> Result<Option<(Vec<u8>, bool)>, DatasetStoreError> {
    let mut line = Vec::new();
    loop {
        let available = reader.fill_buf().map_err(|_| DatasetStoreError::Io {
            operation: "read_split",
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
            return Err(DatasetStoreError::RecordTooLarge { split });
        }
        line.extend_from_slice(&available[..take]);
        reader.consume(take);

        if newline.is_some() {
            return Ok(Some((line, true)));
        }
    }
}

fn digest_hex(digest: &[u8]) -> String {
    let mut output = String::with_capacity(digest.len() * 2);
    for byte in digest {
        use std::fmt::Write as _;
        write!(&mut output, "{byte:02x}").expect("writing to String cannot fail");
    }
    output
}

fn validate_component(value: &str) -> Result<(), DatasetStoreError> {
    if value.is_empty()
        || value == "."
        || value == ".."
        || value.starts_with('.')
        || !value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.'))
    {
        return Err(DatasetStoreError::InvalidPathComponent);
    }
    Ok(())
}

fn verify_artifact(artifact: &DatasetArtifact) -> Result<(), DatasetStoreError> {
    let manifest = artifact.manifest();
    let serialized_manifest =
        serde_json::to_vec_pretty(manifest).map_err(|_| DatasetStoreError::ManifestMismatch)?;
    if serialized_manifest != artifact.manifest_json() {
        return Err(DatasetStoreError::ManifestMismatch);
    }

    for split in [
        DatasetSplit::Train,
        DatasetSplit::Validation,
        DatasetSplit::Test,
    ] {
        let bytes = artifact.split_bytes(split);
        if sha256_hex(bytes) != manifest.split_sha256(split) {
            return Err(DatasetStoreError::ChecksumMismatch { split });
        }
        let count = bytes.iter().filter(|byte| **byte == b'\n').count();
        if count != manifest.split_count(split) {
            return Err(DatasetStoreError::CountMismatch { split });
        }
    }
    Ok(())
}

fn create_staging_dir(parent: &Path) -> Result<PathBuf, DatasetStoreError> {
    for _ in 0..32 {
        let id = NEXT_STAGING_ID.fetch_add(1, Ordering::Relaxed);
        let path = parent.join(format!(".sakura-staging-{}-{id}", std::process::id()));
        match fs::create_dir(&path) {
            Ok(()) => {
                return Ok(path);
            }
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(_) => {
                return Err(DatasetStoreError::Io {
                    operation: "create_staging",
                })
            }
        }
    }
    Err(DatasetStoreError::Io {
        operation: "create_staging",
    })
}

fn write_synced_file(
    directory: &Path,
    name: &str,
    contents: &[u8],
) -> Result<(), DatasetStoreError> {
    let path = directory.join(name);
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
        .map_err(|_| DatasetStoreError::Io {
            operation: "create_file",
        })?;
    file.write_all(contents)
        .map_err(|_| DatasetStoreError::Io {
            operation: "write_file",
        })?;
    file.sync_all().map_err(|_| DatasetStoreError::Io {
        operation: "sync_file",
    })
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

struct StagingDirectory {
    path: PathBuf,
    armed: bool,
}

impl StagingDirectory {
    fn new(path: PathBuf) -> Self {
        Self { path, armed: true }
    }

    fn path(&self) -> &Path {
        &self.path
    }

    fn disarm(&mut self) {
        self.armed = false;
    }
}

impl Drop for StagingDirectory {
    fn drop(&mut self) {
        if self.armed {
            let _ = fs::remove_dir_all(&self.path);
        }
    }
}

impl std::fmt::Display for DatasetStoreError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(self.code())
    }
}

impl std::error::Error for DatasetStoreError {}
