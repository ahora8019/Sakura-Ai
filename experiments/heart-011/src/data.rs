use crate::run_manifest::{RunManifestError, TrainingRunManifest};
use crate::{
    HEART009_BYTE_TOKENIZER_ID, HEART009_BYTE_TOKENIZER_PROFILE, HEART009_BYTE_TOKENIZER_SHA256,
};
use sha2::{Digest, Sha256};
use std::collections::{HashMap, HashSet, VecDeque};

pub const DATA_LOADER_VERSION: u32 = 2;
pub const SPLIT_ALGORITHM: &str = "fnv1a-seeded-splitmix64-group-key-sort-v2";
pub const SHUFFLE_ALGORITHM: &str = "splitmix64-fisher-yates-v1";
const FNV_OFFSET: u64 = 0xcbf2_9ce4_8422_2325;
const FNV_PRIME: u64 = 0x0000_0100_0000_01b3;
const SPLITMIX_INCREMENT: u64 = 0x9E37_79B9_7F4A_7C15;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DataPipelineError {
    InvalidConfiguration,
    TooFewDocuments,
    InvalidDocumentId,
    DuplicateDocumentId,
    DuplicateDocumentContent,
    EmptyDocument,
    SampleCountOverflow,
    InvalidManifest,
    CursorMismatch,
    ProgressRegression,
    ProgressStepMismatch,
    ProgressStateMismatch,
    EpochOverflow,
    InvalidSimilarityConfig,
    SimilarityBudgetExceeded,
    InvalidReviewRecord,
    IncompleteReview,
    ReviewAuditMismatch,
    ReviewQuarantinesAllDocuments,
    ConflictingReviewDecisions,
    TooFewSplitGroups,
    InvalidSplitGroups,
}

impl std::fmt::Display for DataPipelineError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let message = match self {
            Self::InvalidConfiguration => "invalid corpus or loader configuration",
            Self::TooFewDocuments => "at least three documents are required for disjoint splits",
            Self::InvalidDocumentId => "document identifier is invalid",
            Self::DuplicateDocumentId => "document identifiers must be unique",
            Self::DuplicateDocumentContent => {
                "documents must not contain exact duplicate UTF-8 content"
            }
            Self::EmptyDocument => "documents must contain at least two bytes",
            Self::SampleCountOverflow => "dataset sample count exceeds the supported range",
            Self::InvalidManifest => "training manifest does not match this dataset or loader",
            Self::CursorMismatch => "training cursor is not valid for this batch configuration",
            Self::ProgressRegression => "completed optimizer step count cannot move backwards",
            Self::ProgressStepMismatch => {
                "optimizer update count must match the number of consumed batches"
            }
            Self::ProgressStateMismatch => {
                "manifest progress does not match the batcher's last persisted state"
            }
            Self::EpochOverflow => "training epoch counter overflowed",
            Self::InvalidSimilarityConfig => "near-duplicate review configuration is invalid",
            Self::SimilarityBudgetExceeded => {
                "near-duplicate review exceeded its bounded document or shingle budget"
            }
            Self::InvalidReviewRecord => "curator review record is invalid",
            Self::IncompleteReview => {
                "every similarity candidate requires exactly one curator decision"
            }
            Self::ReviewAuditMismatch => "curator review does not match the current corpus audit",
            Self::ReviewQuarantinesAllDocuments => {
                "curator review quarantines every source document"
            }
            Self::ConflictingReviewDecisions => {
                "a document cannot be both explicitly kept and quarantined"
            }
            Self::TooFewSplitGroups => {
                "near-duplicate grouping leaves fewer than three disjoint dataset splits"
            }
            Self::InvalidSplitGroups => "reviewed split groups do not match unique source documents",
        };
        formatter.write_str(message)
    }
}

impl std::error::Error for DataPipelineError {}

impl From<RunManifestError> for DataPipelineError {
    fn from(_: RunManifestError) -> Self {
        Self::InvalidManifest
    }
}

/// Maximum documents accepted by the opt-in corpus similarity audit.
pub const MAX_REVIEW_DOCUMENTS: usize = 2_048;
/// Maximum total UTF-8 bytes accepted by one similarity audit.
pub const MAX_REVIEW_BYTES: usize = 32 * 1024 * 1024;
/// Maximum number of distinct word shingles retained for one document.
pub const MAX_REVIEW_SHINGLES_PER_DOCUMENT: usize = 8_192;
/// Maximum number of distinct word shingles retained across the audit.
pub const MAX_REVIEW_TOTAL_SHINGLES: usize = 250_000;
/// Maximum document-pair increments performed by one audit.
pub const MAX_REVIEW_PAIR_UPDATES: usize = 2_000_000;
/// Shingles occurring in more than this many documents are ignored as boilerplate.
pub const MAX_SHINGLE_DOCUMENT_FREQUENCY: usize = 64;
const SIMILARITY_SCALE: u64 = 1_000_000;

/// Deterministic, bounded settings for the curator-facing near-duplicate audit.
///
/// Similarity scores use parts per million. The default threshold is 0.80.
/// The audit only reports candidates; it never mutates source text or blocks
/// dataset construction by itself.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NearDuplicateConfig {
    pub shingle_size: usize,
    pub threshold_ppm: u32,
}

impl Default for NearDuplicateConfig {
    fn default() -> Self {
        Self {
            shingle_size: 5,
            threshold_ppm: 800_000,
        }
    }
}

/// One possible near-duplicate or substantial-overlap pair for human review.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NearDuplicatePair {
    pub document_id_a: String,
    pub document_id_b: String,
    pub shared_shingles: usize,
    pub informative_shingles_a: usize,
    pub informative_shingles_b: usize,
    pub jaccard_ppm: u32,
    pub smaller_side_coverage_ppm: u32,
}

/// Stable output from a corpus similarity audit.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct NearDuplicateReport {
    pub documents_reviewed: usize,
    pub informative_shingles: usize,
    pub ignored_common_shingles: usize,
    pub candidates: Vec<NearDuplicatePair>,
    /// Exact source-document fingerprint, independent of input ordering.
    pub source_documents_sha256: [u8; 32],
    /// Parameters that produced this report.
    pub config: NearDuplicateConfig,
    /// Fingerprint of the exact source documents, config, report counters, and candidate pairs.
    pub audit_sha256: [u8; 32],
}

const REVIEW_RECORD_MAGIC: &[u8; 8] = b"SKV01101";
const MAX_REVIEWER_ID_BYTES: usize = 128;
const MAX_REVIEW_RECORD_ID_BYTES: usize = 256;
const MAX_REVIEW_RATIONALE_BYTES: usize = 1_024;
const MAX_REVIEW_DECISIONS: usize = 10_000;
const MAX_REVIEW_RECORD_BYTES: usize = 16 * 1024 * 1024;

/// Resolution selected by a human curator for one candidate pair.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NearDuplicateResolution {
    /// The pair was checked and both documents are retained.
    KeepBoth,
    /// The selected document is removed from the curated corpus before splitting.
    QuarantineDocument { document_id: String },
}

/// One explicit decision tied to an exact candidate pair.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NearDuplicateReviewDecision {
    pub document_id_a: String,
    pub document_id_b: String,
    pub resolution: NearDuplicateResolution,
    pub rationale: String,
}

/// Human curator review metadata. This is a declared identity and record reference,
/// not an authenticated reviewer signature.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NearDuplicateReview {
    pub audit_sha256: [u8; 32],
    pub reviewer_id: String,
    pub record_id: String,
    pub decisions: Vec<NearDuplicateReviewDecision>,
}

impl NearDuplicateReview {
    /// Encode a deterministic, versioned review artifact with an internal SHA-256 checksum.
    pub fn to_bytes(&self) -> Result<Vec<u8>, DataPipelineError> {
        if self.audit_sha256 == [0; 32]
            || !valid_review_text(&self.reviewer_id, MAX_REVIEWER_ID_BYTES)
            || !valid_review_text(&self.record_id, MAX_REVIEW_RECORD_ID_BYTES)
            || self.decisions.len() > MAX_REVIEW_DECISIONS
        {
            return Err(DataPipelineError::InvalidReviewRecord);
        }

        let mut bytes = Vec::new();
        bytes.extend_from_slice(REVIEW_RECORD_MAGIC);
        bytes.extend_from_slice(&self.audit_sha256);
        append_review_string(&mut bytes, &self.reviewer_id)?;
        append_review_string(&mut bytes, &self.record_id)?;
        let decision_count = u32::try_from(self.decisions.len())
            .map_err(|_| DataPipelineError::InvalidReviewRecord)?;
        bytes.extend_from_slice(&decision_count.to_le_bytes());

        let mut previous_pair: Option<(&str, &str)> = None;
        for decision in &self.decisions {
            if !valid_review_text(&decision.document_id_a, 512)
                || !valid_review_text(&decision.document_id_b, 512)
                || decision.document_id_a >= decision.document_id_b
                || !valid_review_text(&decision.rationale, MAX_REVIEW_RATIONALE_BYTES)
            {
                return Err(DataPipelineError::InvalidReviewRecord);
            }
            if previous_pair.is_some_and(|pair| {
                pair.0 > decision.document_id_a.as_str()
                    || (pair.0 == decision.document_id_a
                        && pair.1 >= decision.document_id_b.as_str())
            }) {
                return Err(DataPipelineError::InvalidReviewRecord);
            }
            previous_pair = Some((&decision.document_id_a, &decision.document_id_b));

            append_review_string(&mut bytes, &decision.document_id_a)?;
            append_review_string(&mut bytes, &decision.document_id_b)?;
            match &decision.resolution {
                NearDuplicateResolution::KeepBoth => bytes.push(0),
                NearDuplicateResolution::QuarantineDocument { document_id }
                    if document_id == &decision.document_id_a =>
                {
                    bytes.push(1);
                }
                NearDuplicateResolution::QuarantineDocument { document_id }
                    if document_id == &decision.document_id_b =>
                {
                    bytes.push(2);
                }
                NearDuplicateResolution::QuarantineDocument { .. } => {
                    return Err(DataPipelineError::InvalidReviewRecord);
                }
            }
            append_review_string(&mut bytes, &decision.rationale)?;
            if bytes.len() + 32 > MAX_REVIEW_RECORD_BYTES {
                return Err(DataPipelineError::InvalidReviewRecord);
            }
        }

        let checksum: [u8; 32] = Sha256::digest(&bytes).into();
        bytes.extend_from_slice(&checksum);
        if bytes.len() > MAX_REVIEW_RECORD_BYTES {
            return Err(DataPipelineError::InvalidReviewRecord);
        }
        Ok(bytes)
    }

    /// Decode a strict review artifact, rejecting unknown versions, invalid fields,
    /// truncation, checksum mismatches, and trailing data.
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, DataPipelineError> {
        if bytes.len() < REVIEW_RECORD_MAGIC.len() + 32 + 32
            || bytes.len() > MAX_REVIEW_RECORD_BYTES
            || &bytes[..8] != REVIEW_RECORD_MAGIC
        {
            return Err(DataPipelineError::InvalidReviewRecord);
        }
        let payload_length = bytes.len() - 32;
        let expected_checksum: [u8; 32] = Sha256::digest(&bytes[..payload_length]).into();
        if bytes[payload_length..] != expected_checksum {
            return Err(DataPipelineError::InvalidReviewRecord);
        }

        let mut cursor = 8;
        let audit_sha256 = take_review(bytes, &mut cursor, payload_length, 32)?
            .try_into()
            .map_err(|_| DataPipelineError::InvalidReviewRecord)?;
        let reviewer_id =
            read_review_string(bytes, &mut cursor, payload_length, MAX_REVIEWER_ID_BYTES)?;
        let record_id = read_review_string(
            bytes,
            &mut cursor,
            payload_length,
            MAX_REVIEW_RECORD_ID_BYTES,
        )?;
        let decision_count = usize::try_from(read_review_u32(bytes, &mut cursor, payload_length)?)
            .map_err(|_| DataPipelineError::InvalidReviewRecord)?;
        if decision_count > MAX_REVIEW_DECISIONS {
            return Err(DataPipelineError::InvalidReviewRecord);
        }

        let mut decisions = Vec::with_capacity(decision_count);
        for _ in 0..decision_count {
            let document_id_a = read_review_string(bytes, &mut cursor, payload_length, 512)?;
            let document_id_b = read_review_string(bytes, &mut cursor, payload_length, 512)?;
            let resolution = match take_review(bytes, &mut cursor, payload_length, 1)?[0] {
                0 => NearDuplicateResolution::KeepBoth,
                1 => NearDuplicateResolution::QuarantineDocument {
                    document_id: document_id_a.clone(),
                },
                2 => NearDuplicateResolution::QuarantineDocument {
                    document_id: document_id_b.clone(),
                },
                _ => return Err(DataPipelineError::InvalidReviewRecord),
            };
            let rationale = read_review_string(
                bytes,
                &mut cursor,
                payload_length,
                MAX_REVIEW_RATIONALE_BYTES,
            )?;
            decisions.push(NearDuplicateReviewDecision {
                document_id_a,
                document_id_b,
                resolution,
                rationale,
            });
        }

        if cursor != payload_length {
            return Err(DataPipelineError::InvalidReviewRecord);
        }
        let review = Self {
            audit_sha256,
            reviewer_id,
            record_id,
            decisions,
        };
        if review.to_bytes()?.as_slice() != bytes {
            return Err(DataPipelineError::InvalidReviewRecord);
        }
        Ok(review)
    }

    pub fn sha256(&self) -> Result<[u8; 32], DataPipelineError> {
        Ok(Sha256::digest(self.to_bytes()?).into())
    }
}

/// A source corpus after all reported similarity candidates have explicit decisions.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CuratedCorpus {
    pub documents: Vec<CorpusDocument>,
    pub quarantined_document_ids: Vec<String>,
    pub source_documents_sha256: [u8; 32],
    pub curated_documents_sha256: [u8; 32],
    pub audit_sha256: [u8; 32],
    pub review_sha256: [u8; 32],
    keep_together_groups: Vec<Vec<String>>,
}

impl CuratedCorpus {
    /// Recompute the audit against the exact current documents, require one ordered
    /// decision for every candidate, and return a corpus with quarantine decisions
    /// applied. No source text is rewritten.
    pub fn apply_near_duplicate_review(
        documents: &[CorpusDocument],
        report: &NearDuplicateReport,
        review: &NearDuplicateReview,
    ) -> Result<Self, DataPipelineError> {
        let current_report = audit_near_duplicate_documents(documents, report.config)?;
        if &current_report != report || review.audit_sha256 != report.audit_sha256 {
            return Err(DataPipelineError::ReviewAuditMismatch);
        }
        let review_bytes = review.to_bytes()?;
        if review.decisions.len() != report.candidates.len() {
            return Err(DataPipelineError::IncompleteReview);
        }

        let candidate_pairs: HashSet<(&str, &str)> = report
            .candidates
            .iter()
            .map(|pair| (pair.document_id_a.as_str(), pair.document_id_b.as_str()))
            .collect();
        let mut decisions_seen = HashSet::with_capacity(review.decisions.len());
        let mut quarantined = HashSet::new();
        let mut explicitly_kept = HashSet::new();
        for decision in &review.decisions {
            let pair = (
                decision.document_id_a.as_str(),
                decision.document_id_b.as_str(),
            );
            if !candidate_pairs.contains(&pair) || !decisions_seen.insert(pair) {
                return Err(DataPipelineError::InvalidReviewRecord);
            }
            match &decision.resolution {
                NearDuplicateResolution::KeepBoth => {
                    explicitly_kept.insert(decision.document_id_a.as_str());
                    explicitly_kept.insert(decision.document_id_b.as_str());
                }
                NearDuplicateResolution::QuarantineDocument { document_id } => {
                    quarantined.insert(document_id.as_str());
                }
            }
        }
        if decisions_seen.len() != candidate_pairs.len() {
            return Err(DataPipelineError::IncompleteReview);
        }
        if quarantined
            .iter()
            .any(|document_id| explicitly_kept.contains(document_id))
        {
            return Err(DataPipelineError::ConflictingReviewDecisions);
        }

        let mut curated_documents: Vec<CorpusDocument> = documents
            .iter()
            .filter(|document| !quarantined.contains(document.document_id.as_str()))
            .cloned()
            .collect();
        curated_documents.sort_by(|left, right| left.document_id.cmp(&right.document_id));
        if curated_documents.is_empty() {
            return Err(DataPipelineError::ReviewQuarantinesAllDocuments);
        }

        let mut quarantined_document_ids: Vec<String> =
            quarantined.into_iter().map(str::to_owned).collect();
        quarantined_document_ids.sort();

        // A KeepBoth decision retains both documents but does not make them
        // independent evaluation examples. Build connected components from all
        // KeepBoth pairs so every transitively related document stays in one split.
        let mut keep_graph = HashMap::<&str, Vec<&str>>::new();
        for decision in &review.decisions {
            if matches!(&decision.resolution, NearDuplicateResolution::KeepBoth) {
                keep_graph
                    .entry(&decision.document_id_a)
                    .or_default()
                    .push(&decision.document_id_b);
                keep_graph
                    .entry(&decision.document_id_b)
                    .or_default()
                    .push(&decision.document_id_a);
            }
        }

        let mut visited = HashSet::with_capacity(curated_documents.len());
        let mut keep_together_groups = Vec::new();
        for document in &curated_documents {
            let start = document.document_id.as_str();
            if !visited.insert(start) {
                continue;
            }

            let mut pending = vec![start];
            let mut component = Vec::new();
            while let Some(document_id) = pending.pop() {
                component.push(document_id.to_owned());
                if let Some(neighbors) = keep_graph.get(document_id) {
                    for &neighbor in neighbors {
                        if visited.insert(neighbor) {
                            pending.push(neighbor);
                        }
                    }
                }
            }

            if component.len() > 1 {
                component.sort();
                keep_together_groups.push(component);
            }
        }
        keep_together_groups.sort_by(|left, right| left[0].cmp(&right[0]));

        let curated_documents_sha256 = digest_documents(&curated_documents);
        Ok(Self {
            documents: curated_documents,
            quarantined_document_ids,
            source_documents_sha256: report.source_documents_sha256,
            curated_documents_sha256,
            audit_sha256: report.audit_sha256,
            review_sha256: Sha256::digest(&review_bytes).into(),
            keep_together_groups,
        })
    }

    /// Build the training dataset only from the reviewed document set and retain
    /// the review artifact hash separately from the external source-manifest hash.
    pub fn build_training_dataset(
        self,
        config: CorpusBuildConfig,
        source_manifest_sha256: [u8; 32],
    ) -> Result<TrainingDataset, DataPipelineError> {
        if self.review_sha256 == [0; 32]
            || self.audit_sha256 == [0; 32]
            || self.source_documents_sha256 == [0; 32]
            || digest_documents(&self.documents) != self.curated_documents_sha256
        {
            return Err(DataPipelineError::ReviewAuditMismatch);
        }
        let keep_together_groups = self.keep_together_groups.clone();
        let mut dataset = TrainingDataset::build_with_source_manifest_sha256_and_groups(
            self.documents,
            config,
            source_manifest_sha256,
            &keep_together_groups,
        )?;
        dataset.curation_review_sha256 = self.review_sha256;
        Ok(dataset)
    }
}

fn valid_review_text(value: &str, maximum_bytes: usize) -> bool {
    !value.trim().is_empty() && value.len() <= maximum_bytes && !value.chars().any(char::is_control)
}

fn append_review_string(bytes: &mut Vec<u8>, value: &str) -> Result<(), DataPipelineError> {
    let length = u32::try_from(value.len()).map_err(|_| DataPipelineError::InvalidReviewRecord)?;
    bytes.extend_from_slice(&length.to_le_bytes());
    bytes.extend_from_slice(value.as_bytes());
    Ok(())
}

fn take_review<'a>(
    bytes: &'a [u8],
    cursor: &mut usize,
    limit: usize,
    length: usize,
) -> Result<&'a [u8], DataPipelineError> {
    let end = cursor
        .checked_add(length)
        .ok_or(DataPipelineError::InvalidReviewRecord)?;
    if end > limit {
        return Err(DataPipelineError::InvalidReviewRecord);
    }
    let value = bytes
        .get(*cursor..end)
        .ok_or(DataPipelineError::InvalidReviewRecord)?;
    *cursor = end;
    Ok(value)
}

fn read_review_u32(
    bytes: &[u8],
    cursor: &mut usize,
    limit: usize,
) -> Result<u32, DataPipelineError> {
    Ok(u32::from_le_bytes(
        take_review(bytes, cursor, limit, 4)?
            .try_into()
            .map_err(|_| DataPipelineError::InvalidReviewRecord)?,
    ))
}

fn read_review_string(
    bytes: &[u8],
    cursor: &mut usize,
    limit: usize,
    maximum_bytes: usize,
) -> Result<String, DataPipelineError> {
    let length = usize::try_from(read_review_u32(bytes, cursor, limit)?)
        .map_err(|_| DataPipelineError::InvalidReviewRecord)?;
    if length == 0 || length > maximum_bytes {
        return Err(DataPipelineError::InvalidReviewRecord);
    }
    let value = std::str::from_utf8(take_review(bytes, cursor, limit, length)?)
        .map_err(|_| DataPipelineError::InvalidReviewRecord)?;
    Ok(value.to_owned())
}

/// Identify near-duplicate documents and copied passages before train/validation/test
/// splitting. Documents are compared using deterministic normalized word shingles.
/// The Jaccard score finds generally similar documents; smaller-side coverage also
/// detects a short passage repeated inside a much longer document.
///
/// This is a review aid, not a legal/provenance checker or an automatic rejection
/// policy. High-frequency boilerplate shingles are ignored to limit common-template
/// matches. At least two shared informative shingles are required for a candidate.
pub fn audit_near_duplicate_documents(
    documents: &[CorpusDocument],
    config: NearDuplicateConfig,
) -> Result<NearDuplicateReport, DataPipelineError> {
    if !(2..=16).contains(&config.shingle_size)
        || config.threshold_ppm == 0
        || u64::from(config.threshold_ppm) > SIMILARITY_SCALE
    {
        return Err(DataPipelineError::InvalidSimilarityConfig);
    }
    if documents.len() > MAX_REVIEW_DOCUMENTS {
        return Err(DataPipelineError::SimilarityBudgetExceeded);
    }

    let total_bytes = documents.iter().try_fold(0usize, |total, document| {
        total.checked_add(document.text.len())
    });
    if total_bytes.is_none_or(|bytes| bytes > MAX_REVIEW_BYTES) {
        return Err(DataPipelineError::SimilarityBudgetExceeded);
    }

    let mut identifiers = HashSet::with_capacity(documents.len());
    for document in documents {
        if document.document_id.trim().is_empty()
            || document.document_id.len() > 512
            || document.document_id.chars().any(char::is_control)
        {
            return Err(DataPipelineError::InvalidDocumentId);
        }
        if !identifiers.insert(document.document_id.as_str()) {
            return Err(DataPipelineError::DuplicateDocumentId);
        }
        if document.text.len() < 2 {
            return Err(DataPipelineError::EmptyDocument);
        }
    }

    // Canonical ordering makes indices, pair ordering, and output stable regardless
    // of the order in which the caller supplied documents.
    let mut canonical_documents: Vec<&CorpusDocument> = documents.iter().collect();
    canonical_documents.sort_by(|left, right| left.document_id.cmp(&right.document_id));

    let mut document_shingles = Vec::with_capacity(canonical_documents.len());
    let mut total_shingles = 0usize;
    for document in &canonical_documents {
        let shingles = normalized_word_shingles(&document.text, config.shingle_size)?;
        total_shingles = total_shingles
            .checked_add(shingles.len())
            .ok_or(DataPipelineError::SimilarityBudgetExceeded)?;
        if total_shingles > MAX_REVIEW_TOTAL_SHINGLES {
            return Err(DataPipelineError::SimilarityBudgetExceeded);
        }
        document_shingles.push(shingles);
    }

    // Invert the document->shingle mapping. Every document contributes each
    // distinct shingle once, so shared counts are set intersections.
    let mut inverted: HashMap<[u8; 32], Vec<usize>> = HashMap::new();
    for (document_index, shingles) in document_shingles.iter().enumerate() {
        for shingle in shingles {
            inverted.entry(*shingle).or_default().push(document_index);
        }
    }

    let mut informative_counts = vec![0usize; canonical_documents.len()];
    let mut shared_counts = HashMap::<(usize, usize), usize>::new();
    let mut informative_shingles = 0usize;
    let mut ignored_common_shingles = 0usize;
    let mut pair_updates = 0usize;

    for document_indices in inverted.values() {
        if document_indices.len() > MAX_SHINGLE_DOCUMENT_FREQUENCY {
            ignored_common_shingles += 1;
            continue;
        }
        informative_shingles += 1;
        for &document_index in document_indices {
            informative_counts[document_index] += 1;
        }
        for left in 0..document_indices.len() {
            for right in (left + 1)..document_indices.len() {
                pair_updates = pair_updates
                    .checked_add(1)
                    .ok_or(DataPipelineError::SimilarityBudgetExceeded)?;
                if pair_updates > MAX_REVIEW_PAIR_UPDATES {
                    return Err(DataPipelineError::SimilarityBudgetExceeded);
                }
                let key = (document_indices[left], document_indices[right]);
                *shared_counts.entry(key).or_default() += 1;
            }
        }
    }

    let mut candidates = Vec::new();
    for ((left, right), shared) in shared_counts {
        let left_count = informative_counts[left];
        let right_count = informative_counts[right];
        let smaller_count = left_count.min(right_count);
        if shared < 2 || smaller_count == 0 {
            continue;
        }

        let union_count = left_count + right_count - shared;
        let jaccard_ppm = ratio_to_ppm(shared, union_count);
        let smaller_side_coverage_ppm = ratio_to_ppm(shared, smaller_count);
        if jaccard_ppm < config.threshold_ppm && smaller_side_coverage_ppm < config.threshold_ppm {
            continue;
        }

        candidates.push(NearDuplicatePair {
            document_id_a: canonical_documents[left].document_id.clone(),
            document_id_b: canonical_documents[right].document_id.clone(),
            shared_shingles: shared,
            informative_shingles_a: left_count,
            informative_shingles_b: right_count,
            jaccard_ppm,
            smaller_side_coverage_ppm,
        });
    }

    candidates.sort_by(|left, right| {
        left.document_id_a
            .cmp(&right.document_id_a)
            .then_with(|| left.document_id_b.cmp(&right.document_id_b))
    });

    let source_documents_sha256 = digest_documents(
        &canonical_documents
            .iter()
            .map(|document| (*document).clone())
            .collect::<Vec<_>>(),
    );
    let mut report = NearDuplicateReport {
        documents_reviewed: canonical_documents.len(),
        informative_shingles,
        ignored_common_shingles,
        candidates,
        source_documents_sha256,
        config,
        audit_sha256: [0; 32],
    };
    report.audit_sha256 = digest_near_duplicate_report(&report);
    Ok(report)
}

fn digest_near_duplicate_report(report: &NearDuplicateReport) -> [u8; 32] {
    let mut hasher = Sha256::new();
    hasher.update(report.source_documents_sha256);
    hasher.update((report.config.shingle_size as u64).to_le_bytes());
    hasher.update(report.config.threshold_ppm.to_le_bytes());
    hasher.update((report.documents_reviewed as u64).to_le_bytes());
    hasher.update((report.informative_shingles as u64).to_le_bytes());
    hasher.update((report.ignored_common_shingles as u64).to_le_bytes());
    hasher.update((report.candidates.len() as u64).to_le_bytes());
    for candidate in &report.candidates {
        hasher.update((candidate.document_id_a.len() as u64).to_le_bytes());
        hasher.update(candidate.document_id_a.as_bytes());
        hasher.update((candidate.document_id_b.len() as u64).to_le_bytes());
        hasher.update(candidate.document_id_b.as_bytes());
        hasher.update((candidate.shared_shingles as u64).to_le_bytes());
        hasher.update((candidate.informative_shingles_a as u64).to_le_bytes());
        hasher.update((candidate.informative_shingles_b as u64).to_le_bytes());
        hasher.update(candidate.jaccard_ppm.to_le_bytes());
        hasher.update(candidate.smaller_side_coverage_ppm.to_le_bytes());
    }
    hasher.finalize().into()
}

fn ratio_to_ppm(numerator: usize, denominator: usize) -> u32 {
    ((numerator as u128 * u128::from(SIMILARITY_SCALE)) / denominator as u128) as u32
}

fn normalized_word_shingles(
    text: &str,
    shingle_size: usize,
) -> Result<HashSet<[u8; 32]>, DataPipelineError> {
    let mut words = VecDeque::with_capacity(shingle_size);
    let mut current_word = String::new();
    let mut token_count = 0usize;
    let mut shingles = HashSet::new();

    for character in text.chars().chain(std::iter::once(' ')) {
        for lowered in character.to_lowercase() {
            if is_combining_mark(lowered) {
                continue;
            }
            let normalized = match lowered {
                'ي' | 'ى' => 'ی',
                'ك' => 'ک',
                'أ' | 'إ' | 'آ' | 'ٱ' => 'ا',
                'ة' => 'ه',
                _ => lowered,
            };
            if normalized.is_alphanumeric() {
                current_word.push(normalized);
            } else {
                push_review_word(
                    &mut current_word,
                    &mut words,
                    &mut token_count,
                    &mut shingles,
                    shingle_size,
                )?;
            }
        }
    }

    if token_count < shingle_size && words.len() >= 2 {
        insert_review_shingle(&words, &mut shingles)?;
    }
    Ok(shingles)
}

fn push_review_word(
    current_word: &mut String,
    words: &mut VecDeque<String>,
    token_count: &mut usize,
    shingles: &mut HashSet<[u8; 32]>,
    shingle_size: usize,
) -> Result<(), DataPipelineError> {
    if current_word.is_empty() {
        return Ok(());
    }

    words.push_back(std::mem::take(current_word));
    *token_count += 1;
    if words.len() > shingle_size {
        words.pop_front();
    }
    if words.len() == shingle_size {
        insert_review_shingle(words, shingles)?;
    }
    Ok(())
}

fn insert_review_shingle(
    words: &VecDeque<String>,
    shingles: &mut HashSet<[u8; 32]>,
) -> Result<(), DataPipelineError> {
    let mut hasher = Sha256::new();
    hasher.update((words.len() as u64).to_le_bytes());
    for word in words {
        hasher.update((word.len() as u64).to_le_bytes());
        hasher.update(word.as_bytes());
    }
    let digest: [u8; 32] = hasher.finalize().into();
    shingles.insert(digest);
    if shingles.len() > MAX_REVIEW_SHINGLES_PER_DOCUMENT {
        return Err(DataPipelineError::SimilarityBudgetExceeded);
    }
    Ok(())
}

fn is_combining_mark(character: char) -> bool {
    matches!(
        character as u32,
        0x0300..=0x036F
            | 0x0591..=0x05BD
            | 0x0610..=0x061A
            | 0x064B..=0x065F
            | 0x0670
            | 0x06D6..=0x06ED
            | 0x1AB0..=0x1AFF
            | 0x1DC0..=0x1DFF
            | 0x20D0..=0x20FF
            | 0xFE20..=0xFE2F
    )
}

/// One source document supplied by a caller after rights and provenance review.
///
/// The pipeline records the license reference; it does not grant, verify, or
/// independently determine permission to use the document.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CorpusDocument {
    pub document_id: String,
    pub text: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CorpusBuildConfig {
    pub corpus_id: String,
    pub corpus_license: String,
    pub split_seed: u64,
    /// Maximum number of input bytes passed to the decoder per training sample.
    pub context_length: usize,
}

/// A contiguous byte sequence taken from exactly one source document.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TrainingSample {
    pub document_id: String,
    /// Byte offset of the first token in the original UTF-8 document.
    pub start_byte: usize,
    pub tokens: Vec<u16>,
}

impl AsRef<[u16]> for TrainingSample {
    fn as_ref(&self) -> &[u16] {
        &self.tokens
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TrainingDataset {
    train: Vec<TrainingSample>,
    validation: Vec<TrainingSample>,
    test: Vec<TrainingSample>,
    corpus_id: String,
    corpus_license: String,
    corpus_sha256: [u8; 32],
    source_manifest_sha256: [u8; 32],
    curation_review_sha256: [u8; 32],
    train_split_sha256: [u8; 32],
    validation_split_sha256: [u8; 32],
    test_split_sha256: [u8; 32],
    split_seed: u64,
    context_length: usize,
}

impl TrainingDataset {
    /// Build deterministic document-level splits and byte-level next-token samples.
    ///
    /// Documents are assigned whole to one split. Input order does not affect the
    /// output. Samples never cross document boundaries, and adjacent chunks overlap
    /// by one byte so every within-document next-byte target is retained.
    pub fn build(
        documents: Vec<CorpusDocument>,
        config: CorpusBuildConfig,
    ) -> Result<Self, DataPipelineError> {
        Self::build_with_source_manifest_sha256(documents, config, [0; 32])
    }

    /// Build a dataset while binding a caller-verified source/provenance manifest digest.
    ///
    /// Pass zero only when documents were supplied without an external source manifest.
    pub fn build_with_source_manifest_sha256(
        documents: Vec<CorpusDocument>,
        config: CorpusBuildConfig,
        source_manifest_sha256: [u8; 32],
    ) -> Result<Self, DataPipelineError> {
        Self::build_with_source_manifest_sha256_and_groups(
            documents,
            config,
            source_manifest_sha256,
            &[],
        )
    }

    fn build_with_source_manifest_sha256_and_groups(
        documents: Vec<CorpusDocument>,
        config: CorpusBuildConfig,
        source_manifest_sha256: [u8; 32],
        keep_together_groups: &[Vec<String>],
    ) -> Result<Self, DataPipelineError> {
        if config.corpus_id.trim().is_empty()
            || config.corpus_license.trim().is_empty()
            || config.context_length == 0
            || config.context_length > 4096
        {
            return Err(DataPipelineError::InvalidConfiguration);
        }
        if documents.len() < 3 {
            return Err(DataPipelineError::TooFewDocuments);
        }

        let mut identifiers = HashSet::with_capacity(documents.len());
        let mut unique_contents = HashSet::with_capacity(documents.len());
        for document in &documents {
            if document.document_id.trim().is_empty()
                || document.document_id.len() > 512
                || document.document_id.chars().any(char::is_control)
            {
                return Err(DataPipelineError::InvalidDocumentId);
            }
            if !identifiers.insert(document.document_id.as_str()) {
                return Err(DataPipelineError::DuplicateDocumentId);
            }
            if document.text.len() < 2 {
                return Err(DataPipelineError::EmptyDocument);
            }
            if !unique_contents.insert(document.text.as_str()) {
                return Err(DataPipelineError::DuplicateDocumentContent);
            }
        }

        let mut canonical_documents = documents;
        canonical_documents.sort_by(|left, right| left.document_id.cmp(&right.document_id));
        let canonical_document_ids: HashSet<&str> = canonical_documents
            .iter()
            .map(|document| document.document_id.as_str())
            .collect();
        let corpus_sha256 = digest_documents(&canonical_documents);

        // A reviewed KeepBoth pair is one indivisible split group. Validate
        // group membership before deriving deterministic group-level order.
        let mut group_key_by_document = HashMap::<String, String>::new();
        for group in keep_together_groups {
            if group.len() < 2 {
                return Err(DataPipelineError::InvalidSplitGroups);
            }
            let mut members = group.clone();
            members.sort();
            if members.windows(2).any(|pair| pair[0] == pair[1])
                || members
                    .iter()
                    .any(|document_id| !canonical_document_ids.contains(document_id.as_str()))
            {
                return Err(DataPipelineError::InvalidSplitGroups);
            }
            let group_key = members[0].clone();
            for document_id in members {
                if group_key_by_document
                    .insert(document_id, group_key.clone())
                    .is_some()
                {
                    return Err(DataPipelineError::InvalidSplitGroups);
                }
            }
        }

        let mut groups_by_key = std::collections::BTreeMap::<String, Vec<usize>>::new();
        for (index, document) in canonical_documents.iter().enumerate() {
            let group_key = group_key_by_document
                .get(&document.document_id)
                .cloned()
                .unwrap_or_else(|| document.document_id.clone());
            groups_by_key.entry(group_key).or_default().push(index);
        }
        let mut split_groups = groups_by_key.into_iter().collect::<Vec<_>>();
        split_groups.sort_by(|(left_key, _), (right_key, _)| {
            keyed_document_hash(config.split_seed, left_key)
                .cmp(&keyed_document_hash(config.split_seed, right_key))
                .then_with(|| left_key.cmp(right_key))
        });

        let document_count = canonical_documents.len();
        let train_target_count = ((document_count * 80) / 100)
            .max(1)
            .min(document_count - 2);
        let validation_target_count = ((document_count * 10) / 100)
            .max(1)
            .min(document_count - train_target_count - 1);
        if split_groups.len() < 3 {
            return Err(DataPipelineError::TooFewSplitGroups);
        }

        let mut train_documents = Vec::with_capacity(train_target_count);
        let mut validation_documents = Vec::with_capacity(validation_target_count);
        let mut test_documents = Vec::new();
        let mut train_document_count = 0usize;
        let mut validation_document_count = 0usize;

        for (rank, (_, member_indices)) in split_groups.iter().enumerate() {
            let remaining_groups = split_groups.len() - rank;
            let destination = if train_document_count < train_target_count
                && remaining_groups > 2
            {
                0
            } else if validation_document_count < validation_target_count
                && remaining_groups > 1
            {
                1
            } else {
                2
            };

            for &index in member_indices {
                let document = canonical_documents[index].clone();
                match destination {
                    0 => train_documents.push(document),
                    1 => validation_documents.push(document),
                    _ => test_documents.push(document),
                }
            }
            match destination {
                0 => train_document_count += member_indices.len(),
                1 => validation_document_count += member_indices.len(),
                _ => {}
            }
        }

        train_documents.sort_by(|left, right| left.document_id.cmp(&right.document_id));
        validation_documents.sort_by(|left, right| left.document_id.cmp(&right.document_id));
        test_documents.sort_by(|left, right| left.document_id.cmp(&right.document_id));

        let train_split_sha256 = digest_documents(&train_documents);
        let validation_split_sha256 = digest_documents(&validation_documents);
        let test_split_sha256 = digest_documents(&test_documents);

        let train = build_samples(&train_documents, config.context_length)?;
        let validation = build_samples(&validation_documents, config.context_length)?;
        let test = build_samples(&test_documents, config.context_length)?;

        if train.is_empty() || validation.is_empty() || test.is_empty() {
            return Err(DataPipelineError::EmptyDocument);
        }

        Ok(Self {
            train,
            validation,
            test,
            corpus_id: config.corpus_id,
            corpus_license: config.corpus_license,
            corpus_sha256,
            source_manifest_sha256,
            curation_review_sha256: [0; 32],
            train_split_sha256,
            validation_split_sha256,
            test_split_sha256,
            split_seed: config.split_seed,
            context_length: config.context_length,
        })
    }

    pub fn epoch_batcher(
        &self,
        manifest: &TrainingRunManifest,
    ) -> Result<EpochBatcher<'_>, DataPipelineError> {
        EpochBatcher::from_dataset(self, manifest)
    }

    pub fn run_manifest(
        &self,
        batch_size: usize,
        drop_last: bool,
        shuffle_seed: u64,
    ) -> Result<TrainingRunManifest, DataPipelineError> {
        let batch_size =
            u32::try_from(batch_size).map_err(|_| DataPipelineError::InvalidConfiguration)?;
        let train_sample_count =
            u64::try_from(self.train.len()).map_err(|_| DataPipelineError::SampleCountOverflow)?;
        let manifest = TrainingRunManifest {
            corpus_id: self.corpus_id.clone(),
            corpus_license: self.corpus_license.clone(),
            corpus_sha256: self.corpus_sha256,
            source_manifest_sha256: self.source_manifest_sha256,
            curation_review_sha256: self.curation_review_sha256,
            tokenizer_id: HEART009_BYTE_TOKENIZER_ID.to_owned(),
            tokenizer_profile: HEART009_BYTE_TOKENIZER_PROFILE.to_owned(),
            tokenizer_sha256: HEART009_BYTE_TOKENIZER_SHA256,
            train_split_sha256: self.train_split_sha256,
            validation_split_sha256: self.validation_split_sha256,
            test_split_sha256: self.test_split_sha256,
            split_algorithm: SPLIT_ALGORITHM.to_owned(),
            split_seed: self.split_seed,
            shuffle_algorithm: SHUFFLE_ALGORITHM.to_owned(),
            shuffle_seed,
            data_loader_version: DATA_LOADER_VERSION,
            batch_size,
            drop_last,
            train_sample_count,
            epoch: 0,
            next_sample_index: 0,
            completed_steps: 0,
        };
        manifest.validate()?;
        Ok(manifest)
    }

    pub fn train_samples(&self) -> &[TrainingSample] {
        &self.train
    }

    pub fn validation_samples(&self) -> &[TrainingSample] {
        &self.validation
    }

    pub fn test_samples(&self) -> &[TrainingSample] {
        &self.test
    }

    pub fn corpus_sha256(&self) -> [u8; 32] {
        self.corpus_sha256
    }

    pub fn source_manifest_sha256(&self) -> [u8; 32] {
        self.source_manifest_sha256
    }

    pub fn curation_review_sha256(&self) -> [u8; 32] {
        self.curation_review_sha256
    }

    pub fn train_split_sha256(&self) -> [u8; 32] {
        self.train_split_sha256
    }

    pub fn validation_split_sha256(&self) -> [u8; 32] {
        self.validation_split_sha256
    }

    pub fn test_split_sha256(&self) -> [u8; 32] {
        self.test_split_sha256
    }

    pub fn split_seed(&self) -> u64 {
        self.split_seed
    }

    pub fn context_length(&self) -> usize {
        self.context_length
    }
}

/// Reconstructs the exact deterministic mini-batch order from a run manifest.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EpochBatcher<'a> {
    dataset: &'a TrainingDataset,
    order: Vec<usize>,
    cursor: usize,
    batch_size: usize,
    drop_last: bool,
    shuffle_seed: u64,
    epoch: u64,
    persisted_epoch: u64,
    persisted_cursor: usize,
    persisted_completed_steps: u64,
    pending_batches: u64,
}

impl<'a> EpochBatcher<'a> {
    fn from_dataset(
        dataset: &'a TrainingDataset,
        manifest: &TrainingRunManifest,
    ) -> Result<Self, DataPipelineError> {
        manifest.validate()?;
        if manifest.data_loader_version != DATA_LOADER_VERSION
            || manifest.split_algorithm != SPLIT_ALGORITHM
            || manifest.split_seed != dataset.split_seed
            || manifest.shuffle_algorithm != SHUFFLE_ALGORITHM
            || manifest.corpus_id != dataset.corpus_id
            || manifest.corpus_license != dataset.corpus_license
            || manifest.corpus_sha256 != dataset.corpus_sha256
            || manifest.source_manifest_sha256 != dataset.source_manifest_sha256
            || manifest.curation_review_sha256 != dataset.curation_review_sha256
            || manifest.tokenizer_id != HEART009_BYTE_TOKENIZER_ID
            || manifest.tokenizer_profile != HEART009_BYTE_TOKENIZER_PROFILE
            || manifest.tokenizer_sha256 != HEART009_BYTE_TOKENIZER_SHA256
            || manifest.train_split_sha256 != dataset.train_split_sha256
            || manifest.validation_split_sha256 != dataset.validation_split_sha256
            || manifest.test_split_sha256 != dataset.test_split_sha256
            || usize::try_from(manifest.train_sample_count).ok() != Some(dataset.train.len())
        {
            return Err(DataPipelineError::InvalidManifest);
        }

        let batch_size =
            usize::try_from(manifest.batch_size).map_err(|_| DataPipelineError::InvalidManifest)?;
        let cursor = usize::try_from(manifest.next_sample_index)
            .map_err(|_| DataPipelineError::InvalidManifest)?;
        let sample_count = dataset.train.len();
        if batch_size == 0
            || cursor > sample_count
            || (cursor != sample_count && cursor % batch_size != 0)
        {
            return Err(DataPipelineError::CursorMismatch);
        }

        let order = shuffled_indices(sample_count, manifest.shuffle_seed, manifest.epoch);

        Ok(Self {
            dataset,
            order,
            cursor,
            batch_size,
            drop_last: manifest.drop_last,
            shuffle_seed: manifest.shuffle_seed,
            epoch: manifest.epoch,
            persisted_epoch: manifest.epoch,
            persisted_cursor: cursor,
            persisted_completed_steps: manifest.completed_steps,
            pending_batches: 0,
        })
    }

    /// Returns references to the next batch and advances the cursor only when a
    /// batch is actually consumed. An incomplete drop-last tail is marked consumed.
    pub fn next_batch(&mut self) -> Result<Option<Vec<&'a [u16]>>, DataPipelineError> {
        if self.cursor >= self.order.len() {
            return Ok(None);
        }

        let remaining = self.order.len() - self.cursor;
        if self.drop_last && remaining < self.batch_size {
            self.cursor = self.order.len();
            return Ok(None);
        }

        let end = self
            .cursor
            .saturating_add(self.batch_size)
            .min(self.order.len());
        let batch = self.order[self.cursor..end]
            .iter()
            .map(|&index| self.dataset.train[index].as_ref())
            .collect();
        self.pending_batches = self
            .pending_batches
            .checked_add(1)
            .ok_or(DataPipelineError::ProgressStepMismatch)?;
        self.cursor = end;
        Ok(Some(batch))
    }

    pub fn write_progress(
        &mut self,
        manifest: &mut TrainingRunManifest,
        completed_steps: u64,
    ) -> Result<(), DataPipelineError> {
        if manifest.data_loader_version != DATA_LOADER_VERSION
            || manifest.split_algorithm != SPLIT_ALGORITHM
            || manifest.split_seed != self.dataset.split_seed
            || manifest.shuffle_algorithm != SHUFFLE_ALGORITHM
            || manifest.corpus_id != self.dataset.corpus_id
            || manifest.corpus_license != self.dataset.corpus_license
            || manifest.corpus_sha256 != self.dataset.corpus_sha256
            || manifest.source_manifest_sha256 != self.dataset.source_manifest_sha256
            || manifest.curation_review_sha256 != self.dataset.curation_review_sha256
            || manifest.tokenizer_id != HEART009_BYTE_TOKENIZER_ID
            || manifest.tokenizer_profile != HEART009_BYTE_TOKENIZER_PROFILE
            || manifest.tokenizer_sha256 != HEART009_BYTE_TOKENIZER_SHA256
            || manifest.train_split_sha256 != self.dataset.train_split_sha256
            || manifest.validation_split_sha256 != self.dataset.validation_split_sha256
            || manifest.test_split_sha256 != self.dataset.test_split_sha256
            || usize::try_from(manifest.train_sample_count).ok() != Some(self.order.len())
            || usize::try_from(manifest.batch_size).ok() != Some(self.batch_size)
            || manifest.drop_last != self.drop_last
            || manifest.shuffle_seed != self.shuffle_seed
        {
            return Err(DataPipelineError::InvalidManifest);
        }
        if manifest.epoch != self.persisted_epoch
            || usize::try_from(manifest.next_sample_index).ok() != Some(self.persisted_cursor)
            || manifest.completed_steps != self.persisted_completed_steps
        {
            return Err(DataPipelineError::ProgressStateMismatch);
        }
        if completed_steps < self.persisted_completed_steps {
            return Err(DataPipelineError::ProgressRegression);
        }
        let expected_completed_steps = self
            .persisted_completed_steps
            .checked_add(self.pending_batches)
            .ok_or(DataPipelineError::ProgressStepMismatch)?;
        if completed_steps != expected_completed_steps {
            return Err(DataPipelineError::ProgressStepMismatch);
        }

        let same_epoch_progress =
            self.epoch == self.persisted_epoch && self.cursor >= self.persisted_cursor;
        let next_epoch_progress = self.persisted_epoch.checked_add(1) == Some(self.epoch);
        if !same_epoch_progress && !next_epoch_progress {
            return Err(DataPipelineError::ProgressStateMismatch);
        }

        manifest.epoch = self.epoch;
        manifest.next_sample_index =
            u64::try_from(self.cursor).map_err(|_| DataPipelineError::SampleCountOverflow)?;
        manifest.completed_steps = completed_steps;
        manifest.validate()?;

        self.persisted_epoch = manifest.epoch;
        self.persisted_cursor = self.cursor;
        self.persisted_completed_steps = manifest.completed_steps;
        self.pending_batches = 0;
        Ok(())
    }

    /// Advance only after all samples in the epoch have been consumed or dropped.
    pub fn advance_epoch(&mut self) -> Result<(), DataPipelineError> {
        if self.cursor != self.order.len() {
            return Err(DataPipelineError::CursorMismatch);
        }
        self.epoch = self
            .epoch
            .checked_add(1)
            .ok_or(DataPipelineError::EpochOverflow)?;
        self.cursor = 0;
        self.order = shuffled_indices(self.order.len(), self.shuffle_seed, self.epoch);
        Ok(())
    }

    pub fn cursor(&self) -> usize {
        self.cursor
    }

    pub fn epoch(&self) -> u64 {
        self.epoch
    }
}

fn shuffled_indices(sample_count: usize, seed: u64, epoch: u64) -> Vec<usize> {
    let mut order: Vec<usize> = (0..sample_count).collect();
    let epoch_seed = seed.wrapping_add(epoch.wrapping_mul(SPLITMIX_INCREMENT));
    let mut random = SplitMix64(epoch_seed);
    for index in (1..order.len()).rev() {
        let selected = (random.next() % (index as u64 + 1)) as usize;
        order.swap(index, selected);
    }
    order
}

fn build_samples(
    documents: &[CorpusDocument],
    context_length: usize,
) -> Result<Vec<TrainingSample>, DataPipelineError> {
    let mut samples = Vec::new();
    let window_length = context_length
        .checked_add(1)
        .ok_or(DataPipelineError::InvalidConfiguration)?;

    for document in documents {
        let bytes = document.text.as_bytes();
        let mut start = 0usize;
        while start + 1 < bytes.len() {
            let end = start.saturating_add(window_length).min(bytes.len());
            if end <= start + 1 {
                return Err(DataPipelineError::InvalidConfiguration);
            }
            samples.push(TrainingSample {
                document_id: document.document_id.clone(),
                start_byte: start,
                tokens: bytes[start..end]
                    .iter()
                    .map(|byte| u16::from(*byte))
                    .collect(),
            });
            if end == bytes.len() {
                break;
            }
            start = end - 1;
        }
    }

    Ok(samples)
}

fn digest_documents(documents: &[CorpusDocument]) -> [u8; 32] {
    let mut hasher = Sha256::new();
    for document in documents {
        hasher.update((document.document_id.len() as u64).to_le_bytes());
        hasher.update(document.document_id.as_bytes());
        hasher.update((document.text.len() as u64).to_le_bytes());
        hasher.update(document.text.as_bytes());
    }
    hasher.finalize().into()
}

fn keyed_document_hash(seed: u64, identifier: &str) -> u64 {
    let mut hash = FNV_OFFSET ^ seed;
    for byte in identifier.as_bytes() {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(FNV_PRIME);
    }
    let mut random = SplitMix64(hash);
    random.next()
}

struct SplitMix64(u64);

impl SplitMix64 {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(SPLITMIX_INCREMENT);
        let mut value = self.0;
        value = (value ^ (value >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        value = (value ^ (value >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        value ^ (value >> 31)
    }
}
