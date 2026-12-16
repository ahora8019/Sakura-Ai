use sakura_transformer::{
    DecoderModel, DecoderTrainer, ModelError, HEART009_BYTE_TOKENIZER_ID,
    HEART009_BYTE_TOKENIZER_PROFILE, HEART009_BYTE_TOKENIZER_SHA256,
};

const MANIFEST_MAGIC: &[u8; 8] = b"SKM01105";
const RUN_CHECKPOINT_MAGIC: &[u8; 8] = b"SKR01105";
const MAX_CORPUS_ID_BYTES: usize = 256;
const MAX_LICENSE_BYTES: usize = 256;
const MAX_SPLIT_ALGORITHM_BYTES: usize = 128;
const MAX_SHUFFLE_ALGORITHM_BYTES: usize = 128;
const MAX_TOKENIZER_ID_BYTES: usize = 128;
const MAX_TOKENIZER_PROFILE_BYTES: usize = 128;

/// Errors produced while validating or reading reproducible training metadata.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RunManifestError {
    InvalidManifest,
    InvalidFormat,
    StepMismatch,
    TrainingCheckpoint(ModelError),
}

impl std::fmt::Display for RunManifestError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidManifest => formatter.write_str("training run manifest is invalid"),
            Self::InvalidFormat => formatter.write_str("training run checkpoint format is invalid"),
            Self::StepMismatch => {
                formatter.write_str("manifest update count does not match trainer state")
            }
            Self::TrainingCheckpoint(error) => {
                write!(formatter, "model/optimizer checkpoint error: {error}")
            }
        }
    }
}

impl std::error::Error for RunManifestError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::TrainingCheckpoint(error) => Some(error),
            _ => None,
        }
    }
}

/// Metadata required to reproduce the position and ordering of a training run.
///
/// Hashes are raw SHA-256 digests supplied by the dataset pipeline. This type
/// stores and validates their representation; it does not read or hash a corpus.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TrainingRunManifest {
    /// Stable corpus name and immutable revision identifier.
    pub corpus_id: String,
    /// License identifier or documented license reference for this exact corpus.
    pub corpus_license: String,
    /// SHA-256 of the canonical corpus artifact.
    pub corpus_sha256: [u8; 32],
    /// SHA-256 of the curator-supplied file/source manifest; zero means no external manifest.
    pub source_manifest_sha256: [u8; 32],
    /// SHA-256 of the explicit near-duplicate curator review record; zero means no such review.
    pub curation_review_sha256: [u8; 32],
    /// Stable identifier for the exact tokenizer artifact used to interpret input bytes.
    pub tokenizer_id: String,
    /// Preprocessing profile that maps source text into model token IDs.
    pub tokenizer_profile: String,
    /// SHA-256 of the exact serialized tokenizer artifact bytes.
    pub tokenizer_sha256: [u8; 32],
    /// SHA-256 of the canonical ordered training-split membership.
    pub train_split_sha256: [u8; 32],
    /// SHA-256 of the canonical ordered validation-split membership.
    pub validation_split_sha256: [u8; 32],
    /// SHA-256 of the canonical ordered test-split membership.
    pub test_split_sha256: [u8; 32],
    /// Stable identifier for document-level train/validation/test assignment.
    pub split_algorithm: String,
    /// Seed used to assign whole documents to their dataset splits.
    pub split_seed: u64,
    /// Stable identifier for the deterministic mini-batch shuffle implementation.
    pub shuffle_algorithm: String,
    /// Seed passed to the selected shuffle implementation.
    pub shuffle_seed: u64,
    /// Version of the data-loader ordering and batching contract.
    pub data_loader_version: u32,
    /// Number of samples in one training batch.
    pub batch_size: u32,
    /// Whether a final incomplete batch is discarded.
    pub drop_last: bool,
    /// Number of samples in the training split.
    pub train_sample_count: u64,
    /// Zero-based epoch currently being processed.
    pub epoch: u64,
    /// Number of training samples already consumed in this epoch's shuffled order.
    pub next_sample_index: u64,
    /// Number of optimizer updates completed; must match the trainer checkpoint.
    pub completed_steps: u64,
}

impl TrainingRunManifest {
    /// Validate identifiers and ensure the recorded data-loader cursor is in range.
    pub fn validate(&self) -> Result<(), RunManifestError> {
        if !valid_text(&self.corpus_id, MAX_CORPUS_ID_BYTES)
            || !valid_text(&self.corpus_license, MAX_LICENSE_BYTES)
            || !valid_text(&self.tokenizer_id, MAX_TOKENIZER_ID_BYTES)
            || !valid_text(&self.tokenizer_profile, MAX_TOKENIZER_PROFILE_BYTES)
            || self.tokenizer_id != HEART009_BYTE_TOKENIZER_ID
            || self.tokenizer_profile != HEART009_BYTE_TOKENIZER_PROFILE
            || self.tokenizer_sha256 != HEART009_BYTE_TOKENIZER_SHA256
            || !valid_text(&self.split_algorithm, MAX_SPLIT_ALGORITHM_BYTES)
            || !valid_text(&self.shuffle_algorithm, MAX_SHUFFLE_ALGORITHM_BYTES)
            || self.data_loader_version == 0
            || self.batch_size == 0
            || self.train_sample_count == 0
            || self.next_sample_index > self.train_sample_count
        {
            return Err(RunManifestError::InvalidManifest);
        }
        Ok(())
    }

    /// Encode a strict, versioned binary manifest.
    pub fn to_bytes(&self) -> Result<Vec<u8>, RunManifestError> {
        self.validate()?;

        let mut bytes = Vec::new();
        bytes.extend_from_slice(MANIFEST_MAGIC);
        append_string(&mut bytes, &self.corpus_id)?;
        append_string(&mut bytes, &self.corpus_license)?;
        bytes.extend_from_slice(&self.corpus_sha256);
        bytes.extend_from_slice(&self.source_manifest_sha256);
        bytes.extend_from_slice(&self.curation_review_sha256);
        append_string(&mut bytes, &self.tokenizer_id)?;
        append_string(&mut bytes, &self.tokenizer_profile)?;
        bytes.extend_from_slice(&self.tokenizer_sha256);
        bytes.extend_from_slice(&self.train_split_sha256);
        bytes.extend_from_slice(&self.validation_split_sha256);
        bytes.extend_from_slice(&self.test_split_sha256);
        append_string(&mut bytes, &self.split_algorithm)?;
        bytes.extend_from_slice(&self.split_seed.to_le_bytes());
        append_string(&mut bytes, &self.shuffle_algorithm)?;
        bytes.extend_from_slice(&self.shuffle_seed.to_le_bytes());
        bytes.extend_from_slice(&self.data_loader_version.to_le_bytes());
        bytes.extend_from_slice(&self.batch_size.to_le_bytes());
        bytes.push(u8::from(self.drop_last));
        bytes.extend_from_slice(&self.train_sample_count.to_le_bytes());
        bytes.extend_from_slice(&self.epoch.to_le_bytes());
        bytes.extend_from_slice(&self.next_sample_index.to_le_bytes());
        bytes.extend_from_slice(&self.completed_steps.to_le_bytes());
        Ok(bytes)
    }

    /// Decode a manifest, rejecting unknown versions, invalid UTF-8, truncation,
    /// invalid field values, and trailing bytes.
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, RunManifestError> {
        if bytes.len() < MANIFEST_MAGIC.len() || &bytes[..8] != MANIFEST_MAGIC {
            return Err(RunManifestError::InvalidFormat);
        }

        let mut cursor = 8;
        let corpus_id = read_string(bytes, &mut cursor, MAX_CORPUS_ID_BYTES)?;
        let corpus_license = read_string(bytes, &mut cursor, MAX_LICENSE_BYTES)?;
        let corpus_sha256 = read_hash(bytes, &mut cursor)?;
        let source_manifest_sha256 = read_hash(bytes, &mut cursor)?;
        let curation_review_sha256 = read_hash(bytes, &mut cursor)?;
        let tokenizer_id = read_string(bytes, &mut cursor, MAX_TOKENIZER_ID_BYTES)?;
        let tokenizer_profile = read_string(bytes, &mut cursor, MAX_TOKENIZER_PROFILE_BYTES)?;
        let tokenizer_sha256 = read_hash(bytes, &mut cursor)?;
        let train_split_sha256 = read_hash(bytes, &mut cursor)?;
        let validation_split_sha256 = read_hash(bytes, &mut cursor)?;
        let test_split_sha256 = read_hash(bytes, &mut cursor)?;
        let split_algorithm = read_string(bytes, &mut cursor, MAX_SPLIT_ALGORITHM_BYTES)?;
        let split_seed = read_u64(bytes, &mut cursor)?;
        let shuffle_algorithm = read_string(bytes, &mut cursor, MAX_SHUFFLE_ALGORITHM_BYTES)?;
        let shuffle_seed = read_u64(bytes, &mut cursor)?;
        let data_loader_version = read_u32(bytes, &mut cursor)?;
        let batch_size = read_u32(bytes, &mut cursor)?;
        let drop_last = match take(bytes, &mut cursor, 1)?[0] {
            0 => false,
            1 => true,
            _ => return Err(RunManifestError::InvalidFormat),
        };
        let train_sample_count = read_u64(bytes, &mut cursor)?;
        let epoch = read_u64(bytes, &mut cursor)?;
        let next_sample_index = read_u64(bytes, &mut cursor)?;
        let completed_steps = read_u64(bytes, &mut cursor)?;

        if cursor != bytes.len() {
            return Err(RunManifestError::InvalidFormat);
        }

        let manifest = Self {
            corpus_id,
            corpus_license,
            corpus_sha256,
            source_manifest_sha256,
            curation_review_sha256,
            tokenizer_id,
            tokenizer_profile,
            tokenizer_sha256,
            train_split_sha256,
            validation_split_sha256,
            test_split_sha256,
            split_algorithm,
            split_seed,
            shuffle_algorithm,
            shuffle_seed,
            data_loader_version,
            batch_size,
            drop_last,
            train_sample_count,
            epoch,
            next_sample_index,
            completed_steps,
        };
        manifest.validate()?;
        Ok(manifest)
    }
}

/// Combine model weights, AdamW state, and the run manifest into one resumable file.
///
/// The manifest's completed update count must equal trainer.step().
pub fn encode_training_run_checkpoint(
    model: &DecoderModel,
    trainer: &DecoderTrainer,
    manifest: &TrainingRunManifest,
) -> Result<Vec<u8>, RunManifestError> {
    manifest.validate()?;
    if manifest.completed_steps != trainer.step() {
        return Err(RunManifestError::StepMismatch);
    }

    let training_checkpoint = trainer
        .to_training_checkpoint_bytes(model)
        .map_err(RunManifestError::TrainingCheckpoint)?;
    let manifest_bytes = manifest.to_bytes()?;

    let mut bytes = Vec::new();
    bytes.extend_from_slice(RUN_CHECKPOINT_MAGIC);
    append_u64(&mut bytes, training_checkpoint.len())?;
    bytes.extend_from_slice(&training_checkpoint);
    append_u64(&mut bytes, manifest_bytes.len())?;
    bytes.extend_from_slice(&manifest_bytes);
    Ok(bytes)
}

/// Restore model, optimizer, and manifest as one validated training state.
pub fn decode_training_run_checkpoint(
    bytes: &[u8],
) -> Result<(DecoderModel, DecoderTrainer, TrainingRunManifest), RunManifestError> {
    if bytes.len() < RUN_CHECKPOINT_MAGIC.len() || &bytes[..8] != RUN_CHECKPOINT_MAGIC {
        return Err(RunManifestError::InvalidFormat);
    }

    let mut cursor = 8;
    let training_length = read_length(bytes, &mut cursor)?;
    let training_bytes = take(bytes, &mut cursor, training_length)?;
    let manifest_length = read_length(bytes, &mut cursor)?;
    let manifest_bytes = take(bytes, &mut cursor, manifest_length)?;
    if cursor != bytes.len() {
        return Err(RunManifestError::InvalidFormat);
    }

    let (model, trainer) = DecoderTrainer::from_training_checkpoint_bytes(training_bytes)
        .map_err(RunManifestError::TrainingCheckpoint)?;
    let manifest = TrainingRunManifest::from_bytes(manifest_bytes)?;
    if manifest.completed_steps != trainer.step() {
        return Err(RunManifestError::StepMismatch);
    }
    Ok((model, trainer, manifest))
}

fn valid_text(value: &str, maximum_bytes: usize) -> bool {
    !value.trim().is_empty() && value.len() <= maximum_bytes && !value.chars().any(char::is_control)
}

fn append_string(bytes: &mut Vec<u8>, value: &str) -> Result<(), RunManifestError> {
    let length = u32::try_from(value.len()).map_err(|_| RunManifestError::InvalidManifest)?;
    bytes.extend_from_slice(&length.to_le_bytes());
    bytes.extend_from_slice(value.as_bytes());
    Ok(())
}

fn append_u64(bytes: &mut Vec<u8>, value: usize) -> Result<(), RunManifestError> {
    let value = u64::try_from(value).map_err(|_| RunManifestError::InvalidFormat)?;
    bytes.extend_from_slice(&value.to_le_bytes());
    Ok(())
}

fn take<'a>(
    bytes: &'a [u8],
    cursor: &mut usize,
    length: usize,
) -> Result<&'a [u8], RunManifestError> {
    let end = cursor
        .checked_add(length)
        .ok_or(RunManifestError::InvalidFormat)?;
    let value = bytes
        .get(*cursor..end)
        .ok_or(RunManifestError::InvalidFormat)?;
    *cursor = end;
    Ok(value)
}

fn read_string(
    bytes: &[u8],
    cursor: &mut usize,
    maximum_bytes: usize,
) -> Result<String, RunManifestError> {
    let length =
        usize::try_from(read_u32(bytes, cursor)?).map_err(|_| RunManifestError::InvalidFormat)?;
    if length == 0 || length > maximum_bytes {
        return Err(RunManifestError::InvalidFormat);
    }
    let value = std::str::from_utf8(take(bytes, cursor, length)?)
        .map_err(|_| RunManifestError::InvalidFormat)?;
    Ok(value.to_owned())
}

fn read_hash(bytes: &[u8], cursor: &mut usize) -> Result<[u8; 32], RunManifestError> {
    take(bytes, cursor, 32)?
        .try_into()
        .map_err(|_| RunManifestError::InvalidFormat)
}

fn read_u32(bytes: &[u8], cursor: &mut usize) -> Result<u32, RunManifestError> {
    let value = take(bytes, cursor, 4)?;
    Ok(u32::from_le_bytes(
        value
            .try_into()
            .map_err(|_| RunManifestError::InvalidFormat)?,
    ))
}

fn read_u64(bytes: &[u8], cursor: &mut usize) -> Result<u64, RunManifestError> {
    let value = take(bytes, cursor, 8)?;
    Ok(u64::from_le_bytes(
        value
            .try_into()
            .map_err(|_| RunManifestError::InvalidFormat)?,
    ))
}

fn read_length(bytes: &[u8], cursor: &mut usize) -> Result<usize, RunManifestError> {
    usize::try_from(read_u64(bytes, cursor)?).map_err(|_| RunManifestError::InvalidFormat)
}
