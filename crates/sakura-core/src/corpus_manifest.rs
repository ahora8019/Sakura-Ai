//! Strict, fail-closed admission validation for governed tokenizer corpora.

use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::io::Read;
use std::path::{Path, PathBuf};

/// Current supported corpus manifest schema.
pub const CORPUS_MANIFEST_SCHEMA_VERSION: u32 = 1;

/// A machine-readable corpus manifest. Parsing is not sufficient for admission:
/// callers must use `parse_and_validate`, which enforces the approval gates.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CorpusManifest {
    pub schema_version: u32,
    pub dataset_id: String,
    pub version: String,
    pub purpose: String,
    pub approval_status: String,
    pub sources: Vec<CorpusSource>,
    pub pipeline: CorpusPipeline,
    pub partitions: CorpusPartitions,
    pub languages: std::collections::BTreeMap<String, LanguageDistribution>,
    pub deduplication: CorpusDeduplication,
    pub split: CorpusSplit,
    pub privacy_screening: PrivacyScreening,
    pub approval: CorpusApproval,
    pub retention_policy: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CorpusSource {
    pub publisher: String,
    pub canonical_id: String,
    pub retrieved_at: String,
    pub immutable_revision: String,
    pub license_id: String,
    pub license_version: String,
    pub license_text_sha256: String,
    pub permitted_uses: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CorpusPipeline {
    pub id: String,
    pub revision: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CorpusPartitions {
    pub train: CorpusPartition,
    pub validation: CorpusPartition,
    pub test: CorpusPartition,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CorpusPartition {
    pub path: String,
    pub sha256: String,
    pub records: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LanguageDistribution {
    pub records: u64,
    pub utf8_bytes: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CorpusDeduplication {
    pub exact_method: String,
    pub near_duplicate_method: String,
    pub group_id_policy: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CorpusSplit {
    pub algorithm: String,
    pub seed: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PrivacyScreening {
    pub method: String,
    pub reviewer: String,
    pub decision: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CorpusApproval {
    pub reviewer: String,
    pub product_owner: String,
    pub approved_at: String,
    pub scope: String,
}

impl CorpusManifest {
    /// Parse and validate a manifest. Any missing, unknown, or unapproved
    /// field fails closed; no implicit approval is inferred.
    pub fn parse_and_validate(json: &str) -> Result<Self, CorpusManifestError> {
        let manifest: Self =
            serde_json::from_str(json).map_err(|_| CorpusManifestError::InvalidJson)?;
        manifest.validate()?;
        Ok(manifest)
    }

    /// Validate all admission requirements represented by schema version 1.
    pub fn validate(&self) -> Result<(), CorpusManifestError> {
        if self.schema_version != CORPUS_MANIFEST_SCHEMA_VERSION {
            return Err(CorpusManifestError::UnsupportedSchema);
        }
        for value in [
            &self.dataset_id,
            &self.version,
            &self.purpose,
            &self.retention_policy,
        ] {
            if value.trim().is_empty() {
                return Err(CorpusManifestError::MissingRequiredField);
            }
        }
        if self.approval_status != "approved" {
            return Err(CorpusManifestError::NotApproved);
        }
        if self.sources.is_empty() {
            return Err(CorpusManifestError::MissingSources);
        }
        for source in &self.sources {
            if [
                &source.publisher,
                &source.canonical_id,
                &source.retrieved_at,
                &source.immutable_revision,
                &source.license_id,
                &source.license_version,
            ]
            .iter()
            .any(|value| value.trim().is_empty())
                || !looks_like_timestamp(&source.retrieved_at)
                || !is_sha256(&source.license_text_sha256)
                || source.permitted_uses.is_empty()
                || source
                    .permitted_uses
                    .iter()
                    .any(|usage| usage != "tokenizer_training" && usage != "tokenizer_evaluation")
            {
                return Err(CorpusManifestError::InvalidSourceRights);
            }
        }
        if self.pipeline.id.trim().is_empty() || self.pipeline.revision.trim().is_empty() {
            return Err(CorpusManifestError::MissingRequiredField);
        }
        for partition in [
            &self.partitions.train,
            &self.partitions.validation,
            &self.partitions.test,
        ] {
            if !is_safe_relative_path(&partition.path) {
                return Err(CorpusManifestError::InvalidPartitionPath);
            }
            if !is_sha256(&partition.sha256) {
                return Err(CorpusManifestError::InvalidChecksum);
            }
            if partition.records == 0 {
                return Err(CorpusManifestError::EmptyPartition);
            }
        }
        let paths = [
            &self.partitions.train.path,
            &self.partitions.validation.path,
            &self.partitions.test.path,
        ];
        if paths[0] == paths[1] || paths[0] == paths[2] || paths[1] == paths[2] {
            return Err(CorpusManifestError::DuplicatePartitionPath);
        }
        if self.languages.is_empty()
            || self.languages.iter().any(|(language, distribution)| {
                language.trim().is_empty()
                    || distribution.records == 0
                    || distribution.utf8_bytes == 0
            })
        {
            return Err(CorpusManifestError::InvalidLanguageDistribution);
        }
        if self.deduplication.exact_method.trim().is_empty()
            || self.deduplication.near_duplicate_method.trim().is_empty()
            || self.deduplication.group_id_policy.trim().is_empty()
            || self.split.algorithm.trim().is_empty()
        {
            return Err(CorpusManifestError::MissingRequiredField);
        }
        if self.privacy_screening.method.trim().is_empty()
            || self.privacy_screening.reviewer.trim().is_empty()
            || self.privacy_screening.decision != "passed"
        {
            return Err(CorpusManifestError::PrivacyScreeningFailed);
        }
        if self.approval.reviewer.trim().is_empty()
            || self.approval.product_owner.trim().is_empty()
            || !looks_like_timestamp(&self.approval.approved_at)
            || self.approval.scope != self.purpose
        {
            return Err(CorpusManifestError::InvalidApproval);
        }
        Ok(())
    }

    /// Verify all partition files against their declared SHA-256 values.
    ///
    /// The root and each path component are checked for symlinks, and files
    /// are hashed incrementally so large corpora are not loaded into memory.
    pub fn verify_partition_files(
        &self,
        root: impl AsRef<Path>,
    ) -> Result<(), CorpusManifestError> {
        let root = root
            .as_ref()
            .canonicalize()
            .map_err(|_| CorpusManifestError::InvalidPartitionRoot)?;
        for partition in [
            &self.partitions.train,
            &self.partitions.validation,
            &self.partitions.test,
        ] {
            let path = checked_partition_path(&root, &partition.path)?;
            let mut file =
                std::fs::File::open(path).map_err(|_| CorpusManifestError::PartitionFileMissing)?;
            let mut hasher = Sha256::new();
            let mut buffer = [0_u8; 64 * 1024];
            loop {
                let read = file
                    .read(&mut buffer)
                    .map_err(|_| CorpusManifestError::PartitionFileMissing)?;
                if read == 0 {
                    break;
                }
                hasher.update(&buffer[..read]);
            }
            let actual = format!("{:x}", hasher.finalize());
            if actual != partition.sha256 {
                return Err(CorpusManifestError::PartitionChecksumMismatch);
            }
        }
        Ok(())
    }

    /// Total records across the three disjoint partitions.
    #[must_use]
    pub fn total_partition_records(&self) -> u64 {
        self.partitions
            .train
            .records
            .saturating_add(self.partitions.validation.records)
            .saturating_add(self.partitions.test.records)
    }
}

/// Stable validation failures suitable for logs and admission reports.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CorpusManifestError {
    InvalidJson,
    UnsupportedSchema,
    MissingRequiredField,
    NotApproved,
    MissingSources,
    InvalidSourceRights,
    InvalidPartitionPath,
    InvalidChecksum,
    EmptyPartition,
    DuplicatePartitionPath,
    InvalidLanguageDistribution,
    PrivacyScreeningFailed,
    InvalidApproval,
    InvalidPartitionRoot,
    PartitionFileMissing,
    PartitionFileNotRegular,
    PartitionChecksumMismatch,
}

impl CorpusManifestError {
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::InvalidJson => "corpus_manifest.invalid_json",
            Self::UnsupportedSchema => "corpus_manifest.unsupported_schema",
            Self::MissingRequiredField => "corpus_manifest.missing_required_field",
            Self::NotApproved => "corpus_manifest.not_approved",
            Self::MissingSources => "corpus_manifest.missing_sources",
            Self::InvalidSourceRights => "corpus_manifest.invalid_source_rights",
            Self::InvalidPartitionPath => "corpus_manifest.invalid_partition_path",
            Self::InvalidChecksum => "corpus_manifest.invalid_checksum",
            Self::EmptyPartition => "corpus_manifest.empty_partition",
            Self::DuplicatePartitionPath => "corpus_manifest.duplicate_partition_path",
            Self::InvalidLanguageDistribution => "corpus_manifest.invalid_language_distribution",
            Self::PrivacyScreeningFailed => "corpus_manifest.privacy_screening_failed",
            Self::InvalidApproval => "corpus_manifest.invalid_approval",
            Self::InvalidPartitionRoot => "corpus_manifest.invalid_partition_root",
            Self::PartitionFileMissing => "corpus_manifest.partition_file_missing",
            Self::PartitionFileNotRegular => "corpus_manifest.partition_file_not_regular",
            Self::PartitionChecksumMismatch => "corpus_manifest.partition_checksum_mismatch",
        }
    }
}

fn is_sha256(value: &str) -> bool {
    value.len() == 64
        && value
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
}

fn is_safe_relative_path(value: &str) -> bool {
    if value.trim().is_empty()
        || value.starts_with('/')
        || value.starts_with('\\')
        || value.contains('\\')
        || value.contains(':')
    {
        return false;
    }
    value
        .split('/')
        .all(|component| !component.is_empty() && component != "." && component != "..")
}

fn looks_like_timestamp(value: &str) -> bool {
    let bytes = value.as_bytes();
    if bytes.len() < 20
        || bytes[4] != b'-'
        || bytes[7] != b'-'
        || bytes[10] != b'T'
        || bytes[13] != b':'
        || bytes[16] != b':'
    {
        return false;
    }
    for range in [0..4, 5..7, 8..10, 11..13, 14..16, 17..19] {
        if !bytes[range].iter().all(u8::is_ascii_digit) {
            return false;
        }
    }
    if bytes.len() == 20 {
        return bytes[19] == b'Z';
    }
    bytes.len() == 25
        && (bytes[19] == b'+' || bytes[19] == b'-')
        && bytes[22] == b':'
        && bytes[20..22].iter().all(u8::is_ascii_digit)
        && bytes[23..25].iter().all(u8::is_ascii_digit)
}

fn checked_partition_path(root: &Path, relative: &str) -> Result<PathBuf, CorpusManifestError> {
    if !is_safe_relative_path(relative) {
        return Err(CorpusManifestError::InvalidPartitionPath);
    }
    let mut current = root.to_path_buf();
    let components: Vec<&str> = relative.split('/').collect();
    for (index, component) in components.iter().enumerate() {
        current.push(component);
        let metadata = std::fs::symlink_metadata(&current)
            .map_err(|_| CorpusManifestError::PartitionFileMissing)?;
        if metadata.file_type().is_symlink() {
            return Err(CorpusManifestError::PartitionFileNotRegular);
        }
        let is_last = index + 1 == components.len();
        if (is_last && !metadata.file_type().is_file())
            || (!is_last && !metadata.file_type().is_dir())
        {
            return Err(CorpusManifestError::PartitionFileNotRegular);
        }
    }
    let canonical = current
        .canonicalize()
        .map_err(|_| CorpusManifestError::PartitionFileMissing)?;
    if !canonical.starts_with(root) {
        return Err(CorpusManifestError::InvalidPartitionPath);
    }
    Ok(canonical)
}
