//! Deterministic, leakage-aware construction of versioned JSONL datasets.
//!
//! Only examples derived from published trajectory candidates are accepted.
//! Content supplied to this module must already have passed the upstream
//! redaction and rights-review process; this module does not perform PII
//! detection or grant permission to train on content.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::learning::{EligibilityStatus, TrajectoryCandidate};

const DATASET_SCHEMA_VERSION: &str = "sakura.dataset-example.v1";
pub(crate) const DATASET_SCHEMA_VERSION_V2: &str = "sakura.dataset-example.v2";
const BASIS_POINT_DENOMINATOR: u32 = 10_000;
const SPLIT_STRATEGY: &str = "sha256_seeded_group_v1";
const DEDUPLICATION_STRATEGY: &str = "exact_content_v1";

/// Stable error types returned by dataset construction.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DatasetError {
    EmptyField { field: &'static str },
    CandidateNotPublished,
    InvalidSplitRatios,
    EmptyDataset,
    ConflictingTrajectoryId,
    UnsupportedExampleSchema,
    SerializationFailed,
}

impl DatasetError {
    #[must_use]
    pub const fn code(&self) -> &'static str {
        match self {
            Self::EmptyField { .. } => "dataset.empty_field",
            Self::CandidateNotPublished => "dataset.candidate_not_published",
            Self::InvalidSplitRatios => "dataset.invalid_split_ratios",
            Self::EmptyDataset => "dataset.empty_dataset",
            Self::ConflictingTrajectoryId => "dataset.conflicting_trajectory_id",
            Self::UnsupportedExampleSchema => "dataset.unsupported_example_schema",
            Self::SerializationFailed => "dataset.serialization_failed",
        }
    }
}

/// The dataset partition assigned to an example's group.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum DatasetSplit {
    Train,
    Validation,
    Test,
}

/// Configuration for a deterministic dataset build.
///
/// Split proportions use basis points: 10,000 basis points equal 100%.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DatasetConfig {
    pub dataset_id: String,
    pub version: String,
    /// Revision of the preprocessing code/configuration used for this build.
    pub preprocessing_revision: String,
    pub seed: u64,
    pub train_basis_points: u32,
    pub validation_basis_points: u32,
    pub test_basis_points: u32,
}

impl DatasetConfig {
    pub(crate) fn validate(&self) -> Result<(), DatasetError> {
        if self.dataset_id.trim().is_empty() {
            return Err(DatasetError::EmptyField {
                field: "dataset_id",
            });
        }
        if self.version.trim().is_empty() {
            return Err(DatasetError::EmptyField { field: "version" });
        }
        if self.preprocessing_revision.trim().is_empty() {
            return Err(DatasetError::EmptyField {
                field: "preprocessing_revision",
            });
        }

        let total = self
            .train_basis_points
            .checked_add(self.validation_basis_points)
            .and_then(|value| value.checked_add(self.test_basis_points));

        if total != Some(BASIS_POINT_DENOMINATOR)
            || self.train_basis_points == 0
            || self.validation_basis_points == 0
            || self.test_basis_points == 0
        {
            return Err(DatasetError::InvalidSplitRatios);
        }
        Ok(())
    }
}

/// A training record created only from a published candidate trajectory.
///
/// Input and target text are preserved byte-for-byte. The upstream pipeline
/// remains responsible for redaction, consent, licensing, and quality review.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct TrainingExample {
    schema_version: String,
    trajectory_id: String,
    group_id: String,
    task_type: String,
    requested_capability: String,
    input: String,
    target: String,
}

impl TrainingExample {
    /// Creates a record only after the candidate has reached Published.
    ///
    /// The caller must pass already-reviewed and redacted content. `group_id`
    /// must be a stable source/conversation lineage key shared by related
    /// examples; changing it can invalidate the split-leakage guarantee.
    pub fn from_published(
        candidate: &TrajectoryCandidate,
        group_id: impl Into<String>,
        input: impl Into<String>,
        target: impl Into<String>,
    ) -> Result<Self, DatasetError> {
        if candidate.status() != EligibilityStatus::Published {
            return Err(DatasetError::CandidateNotPublished);
        }

        let group_id = group_id.into();
        let input = input.into();
        let target = target.into();

        if group_id.trim().is_empty() {
            return Err(DatasetError::EmptyField { field: "group_id" });
        }
        if input.trim().is_empty() {
            return Err(DatasetError::EmptyField { field: "input" });
        }
        if target.trim().is_empty() {
            return Err(DatasetError::EmptyField { field: "target" });
        }

        Ok(Self {
            schema_version: DATASET_SCHEMA_VERSION.to_owned(),
            trajectory_id: candidate.trajectory_id().to_owned(),
            group_id: group_id.trim().to_owned(),
            task_type: candidate.task_type().to_owned(),
            requested_capability: candidate.requested_capability().to_owned(),
            input,
            target,
        })
    }

    fn validate(&self) -> Result<(), DatasetError> {
        if self.schema_version != DATASET_SCHEMA_VERSION {
            return Err(DatasetError::UnsupportedExampleSchema);
        }
        for (field, value) in [
            ("trajectory_id", self.trajectory_id.as_str()),
            ("group_id", self.group_id.as_str()),
            ("task_type", self.task_type.as_str()),
            ("requested_capability", self.requested_capability.as_str()),
            ("input", self.input.as_str()),
            ("target", self.target.as_str()),
        ] {
            if value.trim().is_empty() {
                return Err(DatasetError::EmptyField { field });
            }
        }
        Ok(())
    }

    #[must_use]
    pub fn trajectory_id(&self) -> &str {
        &self.trajectory_id
    }

    #[must_use]
    pub fn group_id(&self) -> &str {
        &self.group_id
    }
}

/// Auditable summary of one immutable dataset build.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DatasetManifest {
    pub dataset_id: String,
    pub version: String,
    pub schema_version: String,
    pub preprocessing_revision: String,
    pub split_strategy: String,
    pub deduplication_strategy: String,
    pub seed: u64,
    pub input_examples: usize,
    pub duplicate_examples_removed: usize,
    pub unique_examples: usize,
    pub train_examples: usize,
    pub validation_examples: usize,
    pub test_examples: usize,
    pub train_sha256: String,
    pub validation_sha256: String,
    pub test_sha256: String,
}

impl DatasetManifest {
    #[must_use]
    pub fn split_sha256(&self, split: DatasetSplit) -> &str {
        match split {
            DatasetSplit::Train => &self.train_sha256,
            DatasetSplit::Validation => &self.validation_sha256,
            DatasetSplit::Test => &self.test_sha256,
        }
    }

    #[must_use]
    pub const fn split_count(&self, split: DatasetSplit) -> usize {
        match split {
            DatasetSplit::Train => self.train_examples,
            DatasetSplit::Validation => self.validation_examples,
            DatasetSplit::Test => self.test_examples,
        }
    }
}

/// In-memory build artifact. The caller decides where and how to persist it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DatasetArtifact {
    manifest: DatasetManifest,
    splits: BTreeMap<DatasetSplit, Vec<u8>>,
    manifest_json: Vec<u8>,
}

impl DatasetArtifact {
    #[must_use]
    pub fn manifest(&self) -> &DatasetManifest {
        &self.manifest
    }

    #[must_use]
    pub fn split_bytes(&self, split: DatasetSplit) -> &[u8] {
        self.splits.get(&split).map_or(&[], Vec::as_slice)
    }

    #[must_use]
    pub fn manifest_json(&self) -> &[u8] {
        &self.manifest_json
    }
}

/// Builds deterministic JSONL partitions and a checksummed manifest.
#[derive(Debug, Clone)]
pub struct DatasetBuilder {
    config: DatasetConfig,
}

impl DatasetBuilder {
    #[must_use]
    pub fn new(config: DatasetConfig) -> Self {
        Self { config }
    }

    pub fn build(
        &self,
        mut examples: Vec<TrainingExample>,
    ) -> Result<DatasetArtifact, DatasetError> {
        self.config.validate()?;
        if examples.is_empty() {
            return Err(DatasetError::EmptyDataset);
        }

        let input_examples = examples.len();
        for example in &examples {
            example.validate()?;
        }
        examples.sort_by(|left, right| left.trajectory_id.cmp(&right.trajectory_id));

        let mut trajectory_ids = BTreeSet::new();
        for example in &examples {
            if !trajectory_ids.insert(example.trajectory_id.as_str()) {
                return Err(DatasetError::ConflictingTrajectoryId);
            }
        }
        drop(trajectory_ids);

        // Deduplicate exact training content globally before assigning splits.
        // Sorting by trajectory ID makes the retained representative stable.
        let mut seen_content = BTreeSet::new();
        let mut unique_examples = Vec::with_capacity(examples.len());
        for example in examples {
            let content_key = (
                example.task_type.clone(),
                example.requested_capability.clone(),
                example.input.clone(),
                example.target.clone(),
            );
            if seen_content.insert(content_key) {
                unique_examples.push(example);
            }
        }
        let examples = unique_examples;

        let duplicate_examples_removed = input_examples - examples.len();
        if examples.is_empty() {
            return Err(DatasetError::EmptyDataset);
        }

        let mut split_records: BTreeMap<DatasetSplit, Vec<u8>> = BTreeMap::new();
        for split in [
            DatasetSplit::Train,
            DatasetSplit::Validation,
            DatasetSplit::Test,
        ] {
            split_records.insert(split, Vec::new());
        }

        for example in &examples {
            let split = self.assign_group(&example.group_id);
            let output = split_records
                .get_mut(&split)
                .expect("all dataset splits are initialized");
            serde_json::to_writer(&mut *output, example)
                .map_err(|_| DatasetError::SerializationFailed)?;
            output.push(b'\n');
        }

        let train = split_records
            .get(&DatasetSplit::Train)
            .expect("train split exists");
        let validation = split_records
            .get(&DatasetSplit::Validation)
            .expect("validation split exists");
        let test = split_records
            .get(&DatasetSplit::Test)
            .expect("test split exists");

        let manifest = DatasetManifest {
            dataset_id: self.config.dataset_id.clone(),
            version: self.config.version.clone(),
            schema_version: DATASET_SCHEMA_VERSION.to_owned(),
            preprocessing_revision: self.config.preprocessing_revision.clone(),
            split_strategy: SPLIT_STRATEGY.to_owned(),
            deduplication_strategy: DEDUPLICATION_STRATEGY.to_owned(),
            seed: self.config.seed,
            input_examples,
            duplicate_examples_removed,
            unique_examples: examples.len(),
            train_examples: count_lines(train),
            validation_examples: count_lines(validation),
            test_examples: count_lines(test),
            train_sha256: sha256_hex(train),
            validation_sha256: sha256_hex(validation),
            test_sha256: sha256_hex(test),
        };
        let manifest_json =
            serde_json::to_vec_pretty(&manifest).map_err(|_| DatasetError::SerializationFailed)?;

        Ok(DatasetArtifact {
            manifest,
            splits: split_records,
            manifest_json,
        })
    }

    pub(crate) fn assign_group(&self, group_id: &str) -> DatasetSplit {
        let mut hasher = Sha256::new();
        hasher.update(self.config.seed.to_be_bytes());
        hasher.update((group_id.len() as u64).to_be_bytes());
        hasher.update(group_id.as_bytes());
        let digest = hasher.finalize();
        let bucket = u64::from_be_bytes(
            digest[..8]
                .try_into()
                .expect("SHA-256 digest has at least eight bytes"),
        ) % u64::from(BASIS_POINT_DENOMINATOR);

        let train_end = u64::from(self.config.train_basis_points);
        let validation_end = train_end + u64::from(self.config.validation_basis_points);

        if bucket < train_end {
            DatasetSplit::Train
        } else if bucket < validation_end {
            DatasetSplit::Validation
        } else {
            DatasetSplit::Test
        }
    }
}

/// Computes the canonical digest for a reviewed training input/target pair.
///
/// Each UTF-8 field is length-prefixed before hashing, so pairs such as
/// ("ab", "c") and ("a", "bc") have distinct encodings.
#[must_use]
pub fn training_payload_sha256(input: &str, target: &str) -> String {
    let mut hasher = Sha256::new();
    for field in [input, target] {
        let bytes = field.as_bytes();
        hasher.update((bytes.len() as u64).to_be_bytes());
        hasher.update(bytes);
    }
    sha256_hex(&hasher.finalize())
}

fn count_lines(bytes: &[u8]) -> usize {
    bytes.iter().filter(|byte| **byte == b'\n').count()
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

impl std::fmt::Display for DatasetError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(self.code())
    }
}

impl std::error::Error for DatasetError {}

#[cfg(test)]
mod tests {
    use super::{sha256_hex, DatasetSplit};

    #[test]
    fn sha256_uses_the_standard_empty_input_digest() {
        assert_eq!(
            sha256_hex(&[]),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
    }

    #[test]
    fn split_variants_are_orderable_for_stable_maps() {
        assert!(DatasetSplit::Train < DatasetSplit::Validation);
        assert!(DatasetSplit::Validation < DatasetSplit::Test);
    }
}
