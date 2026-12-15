//! Backend-neutral inference boundary between Sakura Core and learned models.

/// Stable metadata describing a model backend's token and context constraints.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModelDescriptor {
    pub id: String,
    pub version: String,
    pub vocabulary_size: u32,
    pub max_context_tokens: usize,
}

impl ModelDescriptor {
    #[must_use]
    pub fn new(
        id: impl Into<String>,
        version: impl Into<String>,
        vocabulary_size: u32,
        max_context_tokens: usize,
    ) -> Self {
        Self {
            id: id.into(),
            version: version.into(),
            vocabulary_size,
            max_context_tokens,
        }
    }
}

/// A model implementation that maps token IDs to next-token logits.
///
/// Tokenization, sampling, training, checkpoint storage, and device placement
/// remain outside this interface. Implementations must not mutate shared model
/// state during inference unless their own synchronization contract permits it.
pub trait ModelBackend {
    fn descriptor(&self) -> ModelDescriptor;

    fn infer_next_logits(&self, token_ids: &[u32]) -> Result<Vec<f32>, ModelError>;
}

/// Validated logits for the next token.
#[derive(Debug, Clone, PartialEq)]
pub struct ModelOutput {
    pub logits: Vec<f32>,
    pub predicted_token_id: u32,
}

/// Stable failures at the model/Core boundary.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ModelError {
    InvalidDescriptor,
    EmptyInput,
    ContextTooLong { limit: usize, actual: usize },
    TokenOutOfVocabulary { token_id: u32 },
    InvalidLogits,
    BackendFailure { code: String },
}

impl ModelError {
    #[must_use]
    pub const fn code(&self) -> &'static str {
        match self {
            Self::InvalidDescriptor => "model.invalid_descriptor",
            Self::EmptyInput => "model.empty_input",
            Self::ContextTooLong { .. } => "model.context_too_long",
            Self::TokenOutOfVocabulary { .. } => "model.token_out_of_vocabulary",
            Self::InvalidLogits => "model.invalid_logits",
            Self::BackendFailure { .. } => "model.backend_failure",
        }
    }
}

impl std::fmt::Display for ModelError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(self.code())
    }
}

impl std::error::Error for ModelError {}

/// Applies common input/output validation around any model backend.
pub struct ModelRunner<B> {
    backend: B,
    descriptor: ModelDescriptor,
}

impl<B: ModelBackend> ModelRunner<B> {
    pub fn new(backend: B) -> Result<Self, ModelError> {
        let descriptor = backend.descriptor();
        if descriptor.id.trim().is_empty()
            || descriptor.version.trim().is_empty()
            || descriptor.vocabulary_size == 0
            || descriptor.max_context_tokens == 0
        {
            return Err(ModelError::InvalidDescriptor);
        }

        Ok(Self {
            backend,
            descriptor,
        })
    }

    #[must_use]
    pub fn descriptor(&self) -> &ModelDescriptor {
        &self.descriptor
    }

    pub fn infer_next(&self, token_ids: &[u32]) -> Result<ModelOutput, ModelError> {
        if token_ids.is_empty() {
            return Err(ModelError::EmptyInput);
        }
        if token_ids.len() > self.descriptor.max_context_tokens {
            return Err(ModelError::ContextTooLong {
                limit: self.descriptor.max_context_tokens,
                actual: token_ids.len(),
            });
        }
        if let Some(token_id) = token_ids
            .iter()
            .copied()
            .find(|token_id| *token_id >= self.descriptor.vocabulary_size)
        {
            return Err(ModelError::TokenOutOfVocabulary { token_id });
        }

        let logits = self.backend.infer_next_logits(token_ids)?;
        if logits.len() != self.descriptor.vocabulary_size as usize
            || logits.iter().any(|value| !value.is_finite())
        {
            return Err(ModelError::InvalidLogits);
        }

        let predicted_token_id = logits
            .iter()
            .enumerate()
            .max_by(|left, right| left.1.total_cmp(right.1))
            .map(|(index, _)| index as u32)
            .ok_or(ModelError::InvalidLogits)?;

        Ok(ModelOutput {
            logits,
            predicted_token_id,
        })
    }
}
