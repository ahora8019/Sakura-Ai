use crate::run_manifest::{RunManifestError, TrainingRunManifest};
use crate::{
    HEART009_BYTE_TOKENIZER_ID, HEART009_BYTE_TOKENIZER_PROFILE, HEART009_BYTE_TOKENIZER_SHA256,
};
use sha2::{Digest, Sha256};
use std::collections::HashSet;

pub const DATA_LOADER_VERSION: u32 = 1;
pub const SPLIT_ALGORITHM: &str = "fnv1a-seeded-splitmix64-key-sort-v1";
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
        let corpus_sha256 = digest_documents(&canonical_documents);

        let mut split_order: Vec<usize> = (0..canonical_documents.len()).collect();
        split_order.sort_by_key(|&index| {
            let document = &canonical_documents[index];
            (
                keyed_document_hash(config.split_seed, &document.document_id),
                document.document_id.as_str(),
            )
        });

        let document_count = canonical_documents.len();
        let train_count = ((document_count * 80) / 100).max(1).min(document_count - 2);
        let validation_count = ((document_count * 10) / 100)
            .max(1)
            .min(document_count - train_count - 1);

        let mut train_documents = Vec::with_capacity(train_count);
        let mut validation_documents = Vec::with_capacity(validation_count);
        let mut test_documents =
            Vec::with_capacity(document_count - train_count - validation_count);

        for (rank, index) in split_order.into_iter().enumerate() {
            let document = canonical_documents[index].clone();
            if rank < train_count {
                train_documents.push(document);
            } else if rank < train_count + validation_count {
                validation_documents.push(document);
            } else {
                test_documents.push(document);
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
