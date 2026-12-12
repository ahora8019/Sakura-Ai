//! Durable, immutable publication of dataset artifacts.
//!
//! Publication uses a staging directory on the destination filesystem, syncs
//! each file, and atomically renames the completed directory into place.
//! This persists the already-built artifact; it does not make DatasetBuilder
//! bounded-memory.

use std::fs::{self, File, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use sha2::{Digest, Sha256};

use crate::dataset::{DatasetArtifact, DatasetManifest, DatasetSplit};

static NEXT_STAGING_ID: AtomicU64 = AtomicU64::new(0);

/// Stable failures from dataset publication.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DatasetStoreError {
    InvalidPathComponent,
    VersionAlreadyExists,
    ManifestMismatch,
    ChecksumMismatch { split: DatasetSplit },
    CountMismatch { split: DatasetSplit },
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

    /// Loads a published manifest and verifies every persisted partition.
    ///
    /// This detects content changes after publication; it does not authenticate
    /// the manifest against an external signing key.
    pub fn verify(
        &self,
        dataset_id: &str,
        version: &str,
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
            let bytes = fs::read(split_path).map_err(|_| DatasetStoreError::Io {
                operation: "read_split",
            })?;
            if sha256_hex(&bytes) != manifest.split_sha256(split) {
                return Err(DatasetStoreError::ChecksumMismatch { split });
            }
            let count = bytes.iter().filter(|byte| **byte == b'\n').count();
            if count != manifest.split_count(split) {
                return Err(DatasetStoreError::CountMismatch { split });
            }
        }
        Ok(manifest)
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
