//! Strict, fail-closed admission validation for governed tokenizer corpora.

use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::io::{BufRead, Read};
use std::path::{Path, PathBuf};

use crate::near_duplicate::{
    detect_near_duplicates, NearDuplicateConfig, NearDuplicateRecord, NearDuplicateReport,
    NearDuplicateReview, NearDuplicateReviewLedger, ReviewOutcome,
};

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

    /// Stream and audit the actual JSONL contents of all partitions.
    ///
    /// The audit derives record and per-language byte counts from content,
    /// rejects exact text/ID duplicates, and prevents a group ID from appearing
    /// in more than one split. Memory use is bounded by the configured index
    /// entry cap and maximum record size.
    pub fn audit_partition_contents(
        &self,
        root: impl AsRef<Path>,
        options: &CorpusAuditOptions,
    ) -> Result<CorpusAuditReport, CorpusManifestError> {
        if options.max_record_bytes == 0 || options.max_index_entries == 0 {
            return Err(CorpusManifestError::InvalidAuditOptions);
        }
        self.validate()?;
        let root = root
            .as_ref()
            .canonicalize()
            .map_err(|_| CorpusManifestError::InvalidPartitionRoot)?;
        self.verify_partition_files(&root)?;
        let partitions = [
            &self.partitions.train,
            &self.partitions.validation,
            &self.partitions.test,
        ];
        let mut report = CorpusAuditReport::default();
        let mut ids = HashSet::new();
        let mut content_hashes = HashSet::new();
        let mut group_splits = HashMap::<[u8; 32], usize>::new();
        let mut indexed_records = 0_usize;

        for (split_index, partition) in partitions.iter().enumerate() {
            let path = checked_partition_path(&root, &partition.path)?;
            let file =
                std::fs::File::open(path).map_err(|_| CorpusManifestError::PartitionFileMissing)?;
            let mut reader = std::io::BufReader::new(file);
            let mut line = Vec::new();
            let mut split_records = 0_u64;
            loop {
                match read_bounded_line(&mut reader, &mut line, options.max_record_bytes) {
                    Ok(false) => break,
                    Ok(true) => {}
                    Err(BoundedLineError::TooLarge) => {
                        return Err(CorpusManifestError::RecordTooLarge);
                    }
                    Err(BoundedLineError::Io) => {
                        return Err(CorpusManifestError::PartitionFileMissing);
                    }
                }
                if line.iter().all(u8::is_ascii_whitespace) {
                    return Err(CorpusManifestError::InvalidRecord);
                }
                partition_hasher.update(&line);
                let record: CorpusTextRecord = serde_json::from_slice(&line)
                    .map_err(|_| CorpusManifestError::InvalidRecord)?;
                if record.id.trim().is_empty()
                    || record.id.len() > 256
                    || record.language.trim().is_empty()
                    || record.language.len() > 64
                    || record.text.is_empty()
                    || record.group_id.trim().is_empty()
                    || record.group_id.len() > 256
                {
                    return Err(CorpusManifestError::InvalidRecord);
                }
                if indexed_records >= options.max_index_entries {
                    return Err(CorpusManifestError::IndexLimitExceeded);
                }
                indexed_records += 1;
                let id_digest: [u8; 32] = Sha256::digest(record.id.as_bytes()).into();
                if !ids.insert(id_digest) {
                    return Err(CorpusManifestError::DuplicateRecordId);
                }
                let digest: [u8; 32] = Sha256::digest(record.text.as_bytes()).into();
                if !content_hashes.insert(digest) {
                    return Err(CorpusManifestError::DuplicateContent);
                }
                let group_digest: [u8; 32] = Sha256::digest(record.group_id.as_bytes()).into();
                if let Some(previous_split) = group_splits.get(&group_digest) {
                    if *previous_split != split_index {
                        return Err(CorpusManifestError::GroupLeakage);
                    }
                } else {
                    group_splits.insert(group_digest, split_index);
                }

                let language =
                    report
                        .by_language
                        .entry(record.language)
                        .or_insert(LanguageDistribution {
                            records: 0,
                            utf8_bytes: 0,
                        });
                language.records = language
                    .records
                    .checked_add(1)
                    .ok_or(CorpusManifestError::CountOverflow)?;
                language.utf8_bytes = language
                    .utf8_bytes
                    .checked_add(record.text.len() as u64)
                    .ok_or(CorpusManifestError::CountOverflow)?;
                split_records = split_records
                    .checked_add(1)
                    .ok_or(CorpusManifestError::CountOverflow)?;
                report.total_records = report
                    .total_records
                    .checked_add(1)
                    .ok_or(CorpusManifestError::CountOverflow)?;
                line.clear();
            }

            if split_records != partition.records {
                return Err(CorpusManifestError::RecordCountMismatch);
            }
            report.partition_records[split_index] = split_records;
        }

        if report.by_language != self.languages {
            return Err(CorpusManifestError::LanguageDistributionMismatch);
        }
        Ok(report)
    }

    /// Stable SHA-256 binding for human near-duplicate decisions.
    ///
    /// The value changes whenever dataset identity or any partition path,
    /// checksum, or declared record count changes.
    #[must_use]
    pub fn near_duplicate_review_fingerprint(&self) -> String {
        let mut hasher = Sha256::new();
        for value in [
            self.dataset_id.as_str(),
            self.version.as_str(),
            self.partitions.train.path.as_str(),
            self.partitions.train.sha256.as_str(),
            self.partitions.validation.path.as_str(),
            self.partitions.validation.sha256.as_str(),
            self.partitions.test.path.as_str(),
            self.partitions.test.sha256.as_str(),
        ] {
            hasher.update((value.len() as u64).to_le_bytes());
            hasher.update(value.as_bytes());
        }
        for count in [
            self.partitions.train.records,
            self.partitions.validation.records,
            self.partitions.test.records,
        ] {
            hasher.update(count.to_le_bytes());
        }
        format!("{:x}", hasher.finalize())
    }

    /// Audit exact corpus integrity and require a complete human review for every
    /// detected near-duplicate pair before allowing this corpus audit to succeed.
    ///
    /// Confirmed-related records must already share the same group ID. This method
    /// never assigns group IDs or edits source data.
    pub fn audit_partition_near_duplicates(
        &self,
        root: impl AsRef<Path>,
        options: &CorpusNearDuplicateAuditOptions,
        ledger: &NearDuplicateReviewLedger,
    ) -> Result<CorpusNearDuplicateAuditReport, CorpusManifestError> {
        let root_path = root.as_ref();
        if options.max_total_text_bytes == 0
            || ledger.reviews.len() > options.detector.max_candidate_pairs
        {
            return Err(CorpusManifestError::NearDuplicateAuditLimitExceeded);
        }
        let content = self.audit_partition_contents(root_path, &options.content)?;
        if ledger.corpus_fingerprint != self.near_duplicate_review_fingerprint() {
            return Err(CorpusManifestError::NearDuplicateReviewCorpusMismatch);
        }
        let root = root_path
            .canonicalize()
            .map_err(|_| CorpusManifestError::InvalidPartitionRoot)?;
        let partitions = [
            &self.partitions.train,
            &self.partitions.validation,
            &self.partitions.test,
        ];
        let mut records = Vec::new();
        let mut total_text_bytes = 0_usize;
        let mut group_ids = BTreeMap::<String, String>::new();

        for partition in partitions {
            let path = checked_partition_path(&root, &partition.path)?;
            let file =
                std::fs::File::open(path).map_err(|_| CorpusManifestError::PartitionFileMissing)?;
            let mut reader = std::io::BufReader::new(file);
            let mut line = Vec::new();
            let mut partition_hasher = Sha256::new();
            loop {
                match read_bounded_line(&mut reader, &mut line, options.content.max_record_bytes) {
                    Ok(false) => break,
                    Ok(true) => {}
                    Err(BoundedLineError::TooLarge) => {
                        return Err(CorpusManifestError::RecordTooLarge);
                    }
                    Err(BoundedLineError::Io) => {
                        return Err(CorpusManifestError::PartitionFileMissing);
                    }
                }
                partition_hasher.update(&line);
                let record: CorpusTextRecord = serde_json::from_slice(&line)
                    .map_err(|_| CorpusManifestError::InvalidRecord)?;
                total_text_bytes = total_text_bytes
                    .checked_add(record.text.len())
                    .ok_or(CorpusManifestError::NearDuplicateAuditLimitExceeded)?;
                if total_text_bytes > options.max_total_text_bytes {
                    return Err(CorpusManifestError::NearDuplicateAuditLimitExceeded);
                }
                group_ids.insert(record.id.clone(), record.group_id);
                records.push(NearDuplicateRecord {
                    id: record.id,
                    text: record.text,
                });
            }
            if format!("{:x}", partition_hasher.finalize()) != partition.sha256 {
                return Err(CorpusManifestError::PartitionChecksumMismatch);
            }
        }

        let mut near_duplicates = detect_near_duplicates(&records, &options.detector)
            .map_err(|_| CorpusManifestError::NearDuplicateDetectionFailed)?;
        if ledger.method != near_duplicates.method || ledger.version != near_duplicates.version {
            return Err(CorpusManifestError::NearDuplicateReviewMethodMismatch);
        }

        let mut review_map = BTreeMap::<(String, String), &NearDuplicateReview>::new();
        for review in &ledger.reviews {
            if review.left_id.trim().is_empty()
                || review.right_id.trim().is_empty()
                || review.left_id >= review.right_id
                || review.left_id.len() > 256
                || review.right_id.len() > 256
                || review.reviewer.trim().is_empty()
                || review.reviewer.len() > 128
                || review.reviewed_at.len() > 25
                || !looks_like_timestamp(&review.reviewed_at)
            {
                return Err(CorpusManifestError::InvalidNearDuplicateReviewLedger);
            }
            let key = (review.left_id.clone(), review.right_id.clone());
            if review_map.insert(key, review).is_some() {
                return Err(CorpusManifestError::InvalidNearDuplicateReviewLedger);
            }
        }

        let detected_pairs = near_duplicates
            .pairs
            .iter()
            .map(|pair| (pair.left_id.clone(), pair.right_id.clone()))
            .collect::<BTreeSet<_>>();
        if review_map.keys().any(|key| !detected_pairs.contains(key)) {
            return Err(CorpusManifestError::NearDuplicateUnknownReview);
        }

        for pair in &mut near_duplicates.pairs {
            let key = (pair.left_id.clone(), pair.right_id.clone());
            let review = review_map
                .get(&key)
                .ok_or(CorpusManifestError::NearDuplicateReviewRequired)?;
            if review.outcome == ReviewOutcome::Unresolved {
                return Err(CorpusManifestError::NearDuplicateReviewRequired);
            }
            pair.review = review.outcome;
            if review.outcome == ReviewOutcome::ConfirmedRelated
                && group_ids.get(&pair.left_id) != group_ids.get(&pair.right_id)
            {
                return Err(CorpusManifestError::NearDuplicateGroupMismatch);
            }
        }

        Ok(CorpusNearDuplicateAuditReport {
            content,
            near_duplicates,
        })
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

/// Resource limits for content-level corpus auditing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CorpusAuditOptions {
    pub max_record_bytes: usize,
    pub max_index_entries: usize,
}

impl Default for CorpusAuditOptions {
    fn default() -> Self {
        Self {
            max_record_bytes: 1024 * 1024,
            max_index_entries: 100_000,
        }
    }
}

/// One strict JSONL record in a tokenizer corpus partition.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CorpusTextRecord {
    pub id: String,
    pub language: String,
    pub text: String,
    pub group_id: String,
}

/// Content-derived corpus statistics returned after a successful audit.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CorpusAuditReport {
    pub total_records: u64,
    pub partition_records: [u64; 3],
    pub by_language: BTreeMap<String, LanguageDistribution>,
}

/// Limits for the combined exact-content and near-duplicate corpus audit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CorpusNearDuplicateAuditOptions {
    pub content: CorpusAuditOptions,
    pub detector: NearDuplicateConfig,
    pub max_total_text_bytes: usize,
}

impl Default for CorpusNearDuplicateAuditOptions {
    fn default() -> Self {
        Self {
            content: CorpusAuditOptions::default(),
            detector: NearDuplicateConfig::default(),
            max_total_text_bytes: 8 * 1024 * 1024,
        }
    }
}

/// Combined content-integrity and human-reviewed near-duplicate result.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CorpusNearDuplicateAuditReport {
    pub content: CorpusAuditReport,
    pub near_duplicates: NearDuplicateReport,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum BoundedLineError {
    TooLarge,
    Io,
}

fn read_bounded_line<R: BufRead>(
    reader: &mut R,
    output: &mut Vec<u8>,
    maximum: usize,
) -> Result<bool, BoundedLineError> {
    output.clear();
    loop {
        let available = reader.fill_buf().map_err(|_| BoundedLineError::Io)?;
        if available.is_empty() {
            return Ok(!output.is_empty());
        }
        let length = available
            .iter()
            .position(|byte| *byte == b'\n')
            .map_or(available.len(), |index| index + 1);
        if output.len().saturating_add(length) > maximum {
            return Err(BoundedLineError::TooLarge);
        }
        let has_newline = available[length - 1] == b'\n';
        output.extend_from_slice(&available[..length]);
        reader.consume(length);
        if has_newline {
            return Ok(true);
        }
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
    InvalidAuditOptions,
    RecordTooLarge,
    InvalidRecord,
    DuplicateRecordId,
    DuplicateContent,
    GroupLeakage,
    IndexLimitExceeded,
    RecordCountMismatch,
    LanguageDistributionMismatch,
    CountOverflow,
    NearDuplicateDetectionFailed,
    NearDuplicateReviewMethodMismatch,
    NearDuplicateReviewCorpusMismatch,
    InvalidNearDuplicateReviewLedger,
    NearDuplicateReviewRequired,
    NearDuplicateUnknownReview,
    NearDuplicateGroupMismatch,
    NearDuplicateAuditLimitExceeded,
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
            Self::InvalidAuditOptions => "corpus_manifest.invalid_audit_options",
            Self::RecordTooLarge => "corpus_manifest.record_too_large",
            Self::InvalidRecord => "corpus_manifest.invalid_record",
            Self::DuplicateRecordId => "corpus_manifest.duplicate_record_id",
            Self::DuplicateContent => "corpus_manifest.duplicate_content",
            Self::GroupLeakage => "corpus_manifest.group_leakage",
            Self::IndexLimitExceeded => "corpus_manifest.index_limit_exceeded",
            Self::RecordCountMismatch => "corpus_manifest.record_count_mismatch",
            Self::LanguageDistributionMismatch => "corpus_manifest.language_distribution_mismatch",
            Self::CountOverflow => "corpus_manifest.count_overflow",
            Self::NearDuplicateDetectionFailed => "corpus_manifest.near_duplicate_detection_failed",
            Self::NearDuplicateReviewMethodMismatch => {
                "corpus_manifest.near_duplicate_review_method_mismatch"
            }
            Self::NearDuplicateReviewCorpusMismatch => {
                "corpus_manifest.near_duplicate_review_corpus_mismatch"
            }
            Self::InvalidNearDuplicateReviewLedger => {
                "corpus_manifest.invalid_near_duplicate_review_ledger"
            }
            Self::NearDuplicateReviewRequired => "corpus_manifest.near_duplicate_review_required",
            Self::NearDuplicateUnknownReview => "corpus_manifest.near_duplicate_unknown_review",
            Self::NearDuplicateGroupMismatch => "corpus_manifest.near_duplicate_group_mismatch",
            Self::NearDuplicateAuditLimitExceeded => {
                "corpus_manifest.near_duplicate_audit_limit_exceeded"
            }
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
