//! Versioned tokenizer contract and model compatibility checks.

/// Stable tokenizer identity and vocabulary fingerprint shared with a model.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TokenizerBinding {
    pub tokenizer_id: String,
    pub tokenizer_version: String,
    pub vocabulary_fingerprint: String,
}

impl TokenizerBinding {
    #[must_use]
    pub fn new(
        tokenizer_id: impl Into<String>,
        tokenizer_version: impl Into<String>,
        vocabulary_fingerprint: impl Into<String>,
    ) -> Self {
        Self {
            tokenizer_id: tokenizer_id.into(),
            tokenizer_version: tokenizer_version.into(),
            vocabulary_fingerprint: vocabulary_fingerprint.into(),
        }
    }

    fn is_valid(&self) -> bool {
        !self.tokenizer_id.trim().is_empty()
            && !self.tokenizer_version.trim().is_empty()
            && !self.vocabulary_fingerprint.trim().is_empty()
    }
}

/// Token and resource limits advertised by a tokenizer implementation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TokenizerDescriptor {
    pub id: String,
    pub version: String,
    pub vocabulary_size: u32,
    pub max_input_bytes: usize,
    pub max_output_bytes: usize,
    pub max_tokens: usize,
    pub binding: TokenizerBinding,
}

impl TokenizerDescriptor {
    #[must_use]
    pub fn new(
        id: impl Into<String>,
        version: impl Into<String>,
        vocabulary_size: u32,
        max_input_bytes: usize,
        max_output_bytes: usize,
        max_tokens: usize,
        binding: TokenizerBinding,
    ) -> Self {
        Self {
            id: id.into(),
            version: version.into(),
            vocabulary_size,
            max_input_bytes,
            max_output_bytes,
            max_tokens,
            binding,
        }
    }
}

/// Vocabulary and context requirements declared by a model backend.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModelTokenContract {
    pub vocabulary_size: u32,
    pub max_context_tokens: usize,
    pub tokenizer: TokenizerBinding,
}

impl ModelTokenContract {
    #[must_use]
    pub fn new(
        vocabulary_size: u32,
        max_context_tokens: usize,
        tokenizer: TokenizerBinding,
    ) -> Self {
        Self {
            vocabulary_size,
            max_context_tokens,
            tokenizer,
        }
    }
}

/// Implementation-specific tokenizer operations.
pub trait TokenizerBackend {
    fn descriptor(&self) -> TokenizerDescriptor;

    fn encode(&self, text: &str) -> Result<Vec<u32>, TokenizerError>;

    fn decode(&self, token_ids: &[u32]) -> Result<String, TokenizerError>;
}

/// Stable tokenizer and compatibility failures.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TokenizerError {
    InvalidDescriptor,
    InvalidArtifact,
    VocabularyMismatch,
    ContextMismatch {
        tokenizer_limit: usize,
        model_limit: usize,
    },
    BindingMismatch,
    InputTooLarge {
        limit: usize,
        actual: usize,
    },
    OutputTooLarge {
        limit: usize,
        actual: usize,
    },
    TokenLimitExceeded {
        limit: usize,
        actual: usize,
    },
    EmptyInput,
    TokenOutOfVocabulary {
        token_id: u32,
    },
    InvalidTokenId {
        token_id: u32,
    },
    InvalidEncodedText,
    BackendFailure {
        code: String,
    },
}

impl TokenizerError {
    #[must_use]
    pub const fn code(&self) -> &'static str {
        match self {
            Self::InvalidDescriptor => "tokenizer.invalid_descriptor",
            Self::InvalidArtifact => "tokenizer.invalid_artifact",
            Self::VocabularyMismatch => "tokenizer.vocabulary_mismatch",
            Self::ContextMismatch { .. } => "tokenizer.context_mismatch",
            Self::BindingMismatch => "tokenizer.binding_mismatch",
            Self::InputTooLarge { .. } => "tokenizer.input_too_large",
            Self::OutputTooLarge { .. } => "tokenizer.output_too_large",
            Self::TokenLimitExceeded { .. } => "tokenizer.token_limit_exceeded",
            Self::EmptyInput => "tokenizer.empty_input",
            Self::TokenOutOfVocabulary { .. } => "tokenizer.token_out_of_vocabulary",
            Self::InvalidTokenId { .. } => "tokenizer.invalid_token_id",
            Self::InvalidEncodedText => "tokenizer.invalid_encoded_text",
            Self::BackendFailure { .. } => "tokenizer.backend_failure",
        }
    }
}

impl std::fmt::Display for TokenizerError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(self.code())
    }
}

impl std::error::Error for TokenizerError {}

/// Validates a tokenizer against a model before exposing encode/decode calls.
pub struct TokenizerRunner<T> {
    backend: T,
    descriptor: TokenizerDescriptor,
}

impl<T: TokenizerBackend> TokenizerRunner<T> {
    pub fn new(backend: T, model: &ModelTokenContract) -> Result<Self, TokenizerError> {
        let descriptor = backend.descriptor();
        if descriptor.id.trim().is_empty()
            || descriptor.version.trim().is_empty()
            || descriptor.vocabulary_size == 0
            || descriptor.max_input_bytes == 0
            || descriptor.max_output_bytes == 0
            || descriptor.max_tokens == 0
            || !descriptor.binding.is_valid()
            || descriptor.binding.tokenizer_id != descriptor.id
            || descriptor.binding.tokenizer_version != descriptor.version
            || model.vocabulary_size == 0
            || model.max_context_tokens == 0
            || !model.tokenizer.is_valid()
        {
            return Err(TokenizerError::InvalidDescriptor);
        }
        if descriptor.vocabulary_size != model.vocabulary_size {
            return Err(TokenizerError::VocabularyMismatch);
        }
        if descriptor.max_tokens > model.max_context_tokens {
            return Err(TokenizerError::ContextMismatch {
                tokenizer_limit: descriptor.max_tokens,
                model_limit: model.max_context_tokens,
            });
        }
        if descriptor.binding != model.tokenizer {
            return Err(TokenizerError::BindingMismatch);
        }

        Ok(Self {
            backend,
            descriptor,
        })
    }

    #[must_use]
    pub fn descriptor(&self) -> &TokenizerDescriptor {
        &self.descriptor
    }

    pub fn encode(&self, text: &str) -> Result<Vec<u32>, TokenizerError> {
        if text.is_empty() {
            return Err(TokenizerError::EmptyInput);
        }
        if text.len() > self.descriptor.max_input_bytes {
            return Err(TokenizerError::InputTooLarge {
                limit: self.descriptor.max_input_bytes,
                actual: text.len(),
            });
        }

        let token_ids = self.backend.encode(text)?;
        self.validate_token_ids(&token_ids)?;
        if token_ids.len() > self.descriptor.max_tokens {
            return Err(TokenizerError::TokenLimitExceeded {
                limit: self.descriptor.max_tokens,
                actual: token_ids.len(),
            });
        }
        Ok(token_ids)
    }

    pub fn decode(&self, token_ids: &[u32]) -> Result<String, TokenizerError> {
        if token_ids.is_empty() {
            return Err(TokenizerError::EmptyInput);
        }
        self.validate_token_ids(token_ids)?;
        if token_ids.len() > self.descriptor.max_tokens {
            return Err(TokenizerError::TokenLimitExceeded {
                limit: self.descriptor.max_tokens,
                actual: token_ids.len(),
            });
        }

        let text = self.backend.decode(token_ids)?;
        if text.len() > self.descriptor.max_output_bytes {
            return Err(TokenizerError::OutputTooLarge {
                limit: self.descriptor.max_output_bytes,
                actual: text.len(),
            });
        }
        Ok(text)
    }

    fn validate_token_ids(&self, token_ids: &[u32]) -> Result<(), TokenizerError> {
        if let Some(token_id) = token_ids
            .iter()
            .copied()
            .find(|token_id| *token_id >= self.descriptor.vocabulary_size)
        {
            return Err(TokenizerError::TokenOutOfVocabulary { token_id });
        }
        Ok(())
    }
}
