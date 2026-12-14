//! Concrete HEART-011 Transformer adapter for Sakura Core inference contracts.
//!
//! This adapter exposes the final sequence position as next-token logits. It
//! does not add training, sampling, text generation, or language capability.

use heart011_transformer::DecoderConfig;
use heart011_transformer::DecoderModel;
use heart011_transformer::ModelError as Heart011Error;
use heart011_transformer::BYTE_VOCAB_SIZE;
use sakura_core::sha256_hex;
use sakura_core::ModelBackend;
use sakura_core::ModelDescriptor;
use sakura_core::ModelError;
use sakura_core::VerifiedModelPackage;

/// Adapter around the isolated HEART-011 decoder-only Transformer prototype.
pub struct Heart011ModelAdapter {
    model: DecoderModel,
    descriptor: ModelDescriptor,
}

impl Heart011ModelAdapter {
    /// Construct a deterministic HEART-011 instance with the requested seed.
    pub fn new(seed: u64, config: DecoderConfig) -> Result<Self, Heart011Error> {
        let model = DecoderModel::new(seed, config)?;
        let descriptor = ModelDescriptor::new(
            "heart011.transformer",
            "0.1.0",
            BYTE_VOCAB_SIZE as u32,
            config.context_length,
        );

        Ok(Self { model, descriptor })
    }

    /// Load a model from a previously verified HEART-011 checkpoint byte stream.
    pub fn from_checkpoint_bytes(bytes: &[u8]) -> Result<Self, Heart011Error> {
        let model = DecoderModel::from_checkpoint_bytes(bytes)?;
        let config = model.config();
        let descriptor = ModelDescriptor::new(
            "heart011.transformer",
            "0.1.0",
            BYTE_VOCAB_SIZE as u32,
            config.context_length,
        );
        Ok(Self { model, descriptor })
    }

    /// Serialize the current parameters in the versioned HEART-011 checkpoint format.
    pub fn checkpoint_bytes(&self) -> Result<Vec<u8>, Heart011Error> {
        self.model.to_checkpoint_bytes()
    }

    /// Load only bytes matching a Core-verified package and this adapter's format.
    pub fn from_verified_checkpoint_bytes(
        bytes: &[u8],
        package: &VerifiedModelPackage,
    ) -> Result<Self, Heart011Error> {
        let manifest = package.manifest();
        if sha256_hex(bytes) != package.checkpoint_sha256()
            || manifest.checkpoint_format != "SKH01101"
            || manifest.model_id != "heart011.transformer"
            || manifest.model_version != "0.1.0"
            || manifest.vocabulary_size != BYTE_VOCAB_SIZE as u32
        {
            return Err(Heart011Error::InvalidCheckpoint);
        }

        let adapter = Self::from_checkpoint_bytes(bytes)?;
        let descriptor = adapter.descriptor();
        if descriptor.max_context_tokens != manifest.max_context_tokens {
            return Err(Heart011Error::InvalidCheckpoint);
        }
        Ok(adapter)
    }
}

impl ModelBackend for Heart011ModelAdapter {
    fn descriptor(&self) -> ModelDescriptor {
        self.descriptor.clone()
    }

    fn infer_next_logits(&self, token_ids: &[u32]) -> Result<Vec<f32>, ModelError> {
        if token_ids.is_empty() {
            return Err(ModelError::EmptyInput);
        }
        if token_ids.len() > self.descriptor.max_context_tokens {
            return Err(ModelError::ContextTooLong {
                limit: self.descriptor.max_context_tokens,
                actual: token_ids.len(),
            });
        }

        let mut byte_ids = Vec::with_capacity(token_ids.len());
        for &token_id in token_ids {
            if token_id >= BYTE_VOCAB_SIZE as u32 {
                return Err(ModelError::TokenOutOfVocabulary { token_id });
            }
            let byte_id = u16::try_from(token_id)
                .map_err(|_| ModelError::TokenOutOfVocabulary { token_id })?;
            byte_ids.push(byte_id);
        }

        let positions = self.model.forward(&byte_ids).map_err(map_model_error)?;
        let last_position = positions.last().ok_or(ModelError::InvalidLogits)?;

        last_position
            .iter()
            .map(|&value| {
                if !value.is_finite() || value > f64::from(f32::MAX) || value < -f64::from(f32::MAX)
                {
                    return Err(ModelError::InvalidLogits);
                }

                let narrowed = value as f32;
                if narrowed.is_finite() {
                    Ok(narrowed)
                } else {
                    Err(ModelError::InvalidLogits)
                }
            })
            .collect()
    }
}

fn map_model_error(error: Heart011Error) -> ModelError {
    match error {
        Heart011Error::EmptyInput => ModelError::EmptyInput,
        Heart011Error::ContextTooLong => ModelError::BackendFailure {
            code: "heart011.context_validation_failed".into(),
        },
        Heart011Error::TokenOutOfRange => ModelError::BackendFailure {
            code: "heart011.token_validation_failed".into(),
        },
        Heart011Error::InvalidCheckpoint => ModelError::BackendFailure {
            code: "heart011.invalid_checkpoint".into(),
        },
        Heart011Error::InvalidConfiguration => ModelError::BackendFailure {
            code: "heart011.invalid_configuration".into(),
        },
        _ => ModelError::BackendFailure {
            code: "heart011.invalid_model_state".into(),
        },
    }
}
