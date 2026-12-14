//! Deterministic, bounded near-duplicate candidate detection for corpus review.
//!
//! This module is a review aid only. It never mutates source text, assigns group
//! IDs, removes records, or approves corpus admission.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use unicode_normalization::UnicodeNormalization;

pub const NEAR_DUPLICATE_METHOD: &str = "sakura.char5-minhash-lsh-jaccard";
pub const NEAR_DUPLICATE_VERSION: &str = "0.1.0";
const MIN_RECORD_SCALARS: usize = 40;
const SHINGLE_WIDTH: usize = 5;
const MINHASH_COMPONENTS: usize = 64;
const LSH_BANDS: usize = 16;
const ROWS_PER_BAND: usize = 4;
const MINHASH_SEED: u64 = 0x5341_4B55_5241_0001;
const JACCARD_NUMERATOR: u64 = 9;
const JACCARD_DENOMINATOR: u64 = 10;

/// One record to compare. Source text is never copied into the report.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NearDuplicateRecord {
    pub id: String,
    pub text: String,
}

/// Explicit resource limits. Exceeding any limit fails closed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NearDuplicateConfig {
    pub max_record_bytes: usize,
    pub max_total_input_bytes: usize,
    pub max_shingles_per_record: usize,
    pub max_total_shingles: usize,
    pub max_candidate_pairs: usize,
    pub max_index_entries: usize,
}

impl Default for NearDuplicateConfig {
    fn default() -> Self {
        Self {
            max_record_bytes: 1024 * 1024,
            max_total_input_bytes: 8 * 1024 * 1024,
            max_shingles_per_record: 100_000,
            max_total_shingles: 1_000_000,
            max_candidate_pairs: 100_000,
            max_index_entries: 1_000_000,
        }
    }
}

/// Human review state for a candidate pair.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ReviewOutcome {
    Unresolved,
    ConfirmedRelated,
    Distinct,
}

/// A candidate pair that crossed the exact Jaccard threshold.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NearDuplicatePair {
    pub left_id: String,
    pub right_id: String,
    pub intersection: u64,
    pub union: u64,
    pub review: ReviewOutcome,
}

impl NearDuplicatePair {
    /// Return the exact Jaccard ratio as a display-friendly floating value.
    #[must_use]
    pub fn similarity(&self) -> f64 {
        if self.union == 0 {
            0.0
        } else {
            self.intersection as f64 / self.union as f64
        }
    }
}

/// Deterministic detector output. It contains IDs and scores, never source text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NearDuplicateReport {
    pub method: &'static str,
    pub version: &'static str,
    pub pairs: Vec<NearDuplicatePair>,
    pub excluded_short_records: Vec<String>,
}

impl NearDuplicateReport {
    /// Whether a human decision is still required for any reported pair.
    #[must_use]
    pub fn has_unresolved_reviews(&self) -> bool {
        self.pairs
            .iter()
            .any(|pair| pair.review == ReviewOutcome::Unresolved)
    }

    /// Set a human decision for one pair, accepting either ID order.
    pub fn set_review(
        &mut self,
        first_id: &str,
        second_id: &str,
        outcome: ReviewOutcome,
    ) -> Result<(), NearDuplicateError> {
        if outcome == ReviewOutcome::Unresolved {
            return Err(NearDuplicateError::InvalidReviewOutcome);
        }
        let (left, right) = ordered_ids(first_id, second_id);
        let pair = self
            .pairs
            .iter_mut()
            .find(|pair| pair.left_id == left && pair.right_id == right)
            .ok_or(NearDuplicateError::UnknownPair)?;
        pair.review = outcome;
        Ok(())
    }
}

/// Stable, machine-readable detector failures.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NearDuplicateError {
    InvalidConfig,
    InvalidRecord,
    DuplicateRecordId,
    RecordTooLarge,
    TotalInputLimitExceeded,
    ShingleLimitExceeded,
    TotalShingleLimitExceeded,
    CandidateLimitExceeded,
    IndexLimitExceeded,
    UnknownPair,
    InvalidReviewOutcome,
    InvalidReview,
    DuplicateReview,
}

impl NearDuplicateError {
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::InvalidConfig => "near_duplicate.invalid_config",
            Self::InvalidRecord => "near_duplicate.invalid_record",
            Self::DuplicateRecordId => "near_duplicate.duplicate_record_id",
            Self::RecordTooLarge => "near_duplicate.record_too_large",
            Self::TotalInputLimitExceeded => "near_duplicate.total_input_limit_exceeded",
            Self::ShingleLimitExceeded => "near_duplicate.shingle_limit_exceeded",
            Self::TotalShingleLimitExceeded => "near_duplicate.total_shingle_limit_exceeded",
            Self::CandidateLimitExceeded => "near_duplicate.candidate_limit_exceeded",
            Self::IndexLimitExceeded => "near_duplicate.index_limit_exceeded",
            Self::UnknownPair => "near_duplicate.unknown_pair",
            Self::InvalidReviewOutcome => "near_duplicate.invalid_review_outcome",
            Self::InvalidReview => "near_duplicate.invalid_review",
            Self::DuplicateReview => "near_duplicate.duplicate_review",
        }
    }
}

/// Detect candidate near-duplicates using conservative Unicode comparison,
/// character 5-grams, deterministic MinHash/LSH, and exact Jaccard verification.
///
/// This function does not perform corpus admission and does not infer group IDs.
pub fn detect_near_duplicates(
    records: &[NearDuplicateRecord],
    config: &NearDuplicateConfig,
) -> Result<NearDuplicateReport, NearDuplicateError> {
    if config.max_record_bytes == 0
        || config.max_total_input_bytes == 0
        || config.max_shingles_per_record == 0
        || config.max_total_shingles == 0
        || config.max_candidate_pairs == 0
        || config.max_index_entries == 0
    {
        return Err(NearDuplicateError::InvalidConfig);
    }

    let mut ids = BTreeSet::new();
    let mut normalized = Vec::<(String, BTreeSet<Vec<u8>>)>::new();
    let mut excluded_short_records = Vec::new();
    let mut total_input_bytes = 0_usize;
    let mut total_shingle_windows = 0_usize;

    for record in records {
        if record.id.trim().is_empty() || record.text.is_empty() {
            return Err(NearDuplicateError::InvalidRecord);
        }
        if record.id.len() > 256 || record.text.len() > config.max_record_bytes {
            return Err(NearDuplicateError::RecordTooLarge);
        }
        total_input_bytes = total_input_bytes
            .checked_add(record.text.len())
            .ok_or(NearDuplicateError::TotalInputLimitExceeded)?;
        if total_input_bytes > config.max_total_input_bytes {
            return Err(NearDuplicateError::TotalInputLimitExceeded);
        }
        if !ids.insert(record.id.clone()) {
            return Err(NearDuplicateError::DuplicateRecordId);
        }

        let comparison = comparison_view(&record.text);
        let scalar_count = comparison.chars().count();
        if scalar_count < MIN_RECORD_SCALARS {
            excluded_short_records.push(record.id.clone());
            continue;
        }
        total_shingle_windows = total_shingle_windows
            .checked_add(scalar_count.saturating_sub(SHINGLE_WIDTH - 1))
            .ok_or(NearDuplicateError::TotalShingleLimitExceeded)?;
        if total_shingle_windows > config.max_total_shingles {
            return Err(NearDuplicateError::TotalShingleLimitExceeded);
        }

        let shingles = make_shingles(&comparison, config.max_shingles_per_record)?;
        if shingles.is_empty() {
            excluded_short_records.push(record.id.clone());
            continue;
        }
        normalized.push((record.id.clone(), shingles));
    }

    normalized.sort_by(|left, right| left.0.cmp(&right.0));
    excluded_short_records.sort();

    let mut buckets = BTreeMap::<(usize, [u64; ROWS_PER_BAND]), Vec<usize>>::new();
    let mut index_entries = 0_usize;

    for (record_index, (_, shingles)) in normalized.iter().enumerate() {
        let signature = minhash_signature(shingles);
        for band in 0..LSH_BANDS {
            let start = band * ROWS_PER_BAND;
            let key = (
                band,
                [
                    signature[start],
                    signature[start + 1],
                    signature[start + 2],
                    signature[start + 3],
                ],
            );
            index_entries = index_entries
                .checked_add(1)
                .ok_or(NearDuplicateError::IndexLimitExceeded)?;
            if index_entries > config.max_index_entries {
                return Err(NearDuplicateError::IndexLimitExceeded);
            }
            buckets.entry(key).or_default().push(record_index);
        }
    }

    let mut candidates = BTreeSet::<(usize, usize)>::new();
    for bucket in buckets.values() {
        for left_offset in 0..bucket.len() {
            for right_offset in (left_offset + 1)..bucket.len() {
                let pair = (bucket[left_offset], bucket[right_offset]);
                if candidates.insert(pair) && candidates.len() > config.max_candidate_pairs {
                    return Err(NearDuplicateError::CandidateLimitExceeded);
                }
            }
        }
    }

    let mut pairs = Vec::new();
    for (left_index, right_index) in candidates {
        let left_shingles = &normalized[left_index].1;
        let right_shingles = &normalized[right_index].1;
        let intersection = intersection_count(left_shingles, right_shingles);
        let union = left_shingles.len() + right_shingles.len() - intersection;
        if union == 0 {
            continue;
        }
        let intersection_u64 =
            u64::try_from(intersection).map_err(|_| NearDuplicateError::InvalidConfig)?;
        let union_u64 = u64::try_from(union).map_err(|_| NearDuplicateError::InvalidConfig)?;
        if intersection_u64.saturating_mul(JACCARD_DENOMINATOR)
            < union_u64.saturating_mul(JACCARD_NUMERATOR)
        {
            continue;
        }
        pairs.push(NearDuplicatePair {
            left_id: normalized[left_index].0.clone(),
            right_id: normalized[right_index].0.clone(),
            intersection: intersection_u64,
            union: union_u64,
            review: ReviewOutcome::Unresolved,
        });
    }

    pairs.sort_by(|left, right| {
        left.left_id
            .cmp(&right.left_id)
            .then_with(|| left.right_id.cmp(&right.right_id))
    });

    Ok(NearDuplicateReport {
        method: NEAR_DUPLICATE_METHOD,
        version: NEAR_DUPLICATE_VERSION,
        pairs,
        excluded_short_records,
    })
}

fn comparison_view(text: &str) -> String {
    let nfc = text.nfc().collect::<String>();
    let lower = nfc.to_lowercase();
    let mut output = String::with_capacity(lower.len());
    let mut pending_space = false;
    for character in lower.chars() {
        if character.is_whitespace() {
            pending_space = !output.is_empty();
        } else {
            if pending_space {
                output.push(' ');
                pending_space = false;
            }
            output.push(character);
        }
    }
    output
}

fn make_shingles(text: &str, maximum: usize) -> Result<BTreeSet<Vec<u8>>, NearDuplicateError> {
    let characters: Vec<char> = text.chars().collect();
    let mut shingles = BTreeSet::new();
    let mut window_count = 0_usize;
    for window in characters.windows(SHINGLE_WIDTH) {
        window_count = window_count
            .checked_add(1)
            .ok_or(NearDuplicateError::ShingleLimitExceeded)?;
        if window_count > maximum {
            return Err(NearDuplicateError::ShingleLimitExceeded);
        }
        let shingle = window.iter().collect::<String>().into_bytes();
        shingles.insert(shingle);
    }
    Ok(shingles)
}

fn minhash_signature(shingles: &BTreeSet<Vec<u8>>) -> [u64; MINHASH_COMPONENTS] {
    let mut signature = [u64::MAX; MINHASH_COMPONENTS];
    for (component, minimum) in signature.iter_mut().enumerate() {
        for shingle in shingles {
            let mut hasher = Sha256::new();
            hasher.update(b"sakura-near-duplicate-minhash-v1");
            hasher.update(MINHASH_SEED.to_le_bytes());
            hasher.update((component as u64).to_le_bytes());
            hasher.update((shingle.len() as u64).to_le_bytes());
            hasher.update(shingle);
            let digest = hasher.finalize();
            let value = u64::from_le_bytes(digest[..8].try_into().expect("SHA-256 prefix"));
            *minimum = (*minimum).min(value);
        }
    }
    signature
}

fn intersection_count(left: &BTreeSet<Vec<u8>>, right: &BTreeSet<Vec<u8>>) -> usize {
    let (smaller, larger) = if left.len() <= right.len() {
        (left, right)
    } else {
        (right, left)
    };
    smaller
        .iter()
        .filter(|shingle| larger.contains(*shingle))
        .count()
}

/// One human decision for a canonical, ordered candidate pair.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NearDuplicateReview {
    pub left_id: String,
    pub right_id: String,
    pub outcome: ReviewOutcome,
    pub reviewer: String,
    pub reviewed_at: String,
}

/// Version-bound, serializable human-review ledger for one detector method.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NearDuplicateReviewLedger {
    pub method: String,
    pub version: String,
    pub corpus_fingerprint: String,
    pub reviews: Vec<NearDuplicateReview>,
}

impl NearDuplicateReviewLedger {
    /// Create an empty ledger bound to the current detector implementation.
    #[must_use]
    pub fn new() -> Self {
        Self {
            method: NEAR_DUPLICATE_METHOD.to_owned(),
            version: NEAR_DUPLICATE_VERSION.to_owned(),
            corpus_fingerprint: String::new(),
            reviews: Vec::new(),
        }
    }

    /// Bind decisions to the exact immutable corpus partition fingerprint.
    pub fn bind_to_corpus_fingerprint(
        &mut self,
        fingerprint: impl Into<String>,
    ) -> Result<(), NearDuplicateError> {
        let fingerprint = fingerprint.into();
        if fingerprint.len() != 64
            || !fingerprint
                .bytes()
                .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
        {
            return Err(NearDuplicateError::InvalidReview);
        }
        self.corpus_fingerprint = fingerprint;
        Ok(())
    }

    /// Append a human decision. Pair IDs are canonicalized for stable lookup.
    pub fn record_review(
        &mut self,
        first_id: impl Into<String>,
        second_id: impl Into<String>,
        outcome: ReviewOutcome,
        reviewer: impl Into<String>,
        reviewed_at: impl Into<String>,
    ) -> Result<(), NearDuplicateError> {
        let first_id = first_id.into();
        let second_id = second_id.into();
        let reviewer = reviewer.into();
        let reviewed_at = reviewed_at.into();
        if first_id.trim().is_empty()
            || second_id.trim().is_empty()
            || first_id == second_id
            || reviewer.trim().is_empty()
            || reviewed_at.trim().is_empty()
        {
            return Err(NearDuplicateError::InvalidReview);
        }
        let (left_id, right_id) = ordered_ids(&first_id, &second_id);
        if self
            .reviews
            .iter()
            .any(|review| review.left_id == left_id && review.right_id == right_id)
        {
            return Err(NearDuplicateError::DuplicateReview);
        }
        self.reviews.push(NearDuplicateReview {
            left_id,
            right_id,
            outcome,
            reviewer,
            reviewed_at,
        });
        self.reviews.sort_by(|left, right| {
            left.left_id
                .cmp(&right.left_id)
                .then_with(|| left.right_id.cmp(&right.right_id))
        });
        Ok(())
    }
}

impl Default for NearDuplicateReviewLedger {
    fn default() -> Self {
        Self::new()
    }
}

fn ordered_ids(first: &str, second: &str) -> (String, String) {
    if first <= second {
        (first.to_owned(), second.to_owned())
    } else {
        (second.to_owned(), first.to_owned())
    }
}
