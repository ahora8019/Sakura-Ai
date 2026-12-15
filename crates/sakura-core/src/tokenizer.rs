//! Artifact-bound tokenizer interface for the Sakura Core inference pipeline.

use crate::model_backend::ModelDescriptor;
use sha2::{Digest, Sha256};

/// SHA-256 digest encoded as 64 lowercase hexadecimal characters.
#[must_use]
pub fn sha256_hex(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    let mut output = String::with_capacity(64);
    for byte in digest {
        use std::fmt::Write as _;
        let _ = write!(&mut output, "{byte:02x}");
    }
    output
}

/// Runtime-visible tokenizer identity and resource limits.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TokenizerDescriptor {
    pub id: String,
    pub version: String,
    pub format_version: u16,
    pub vocabulary_size: u32,
    pub preprocessing_profile: String,
    pub max_input_bytes: usize,
    pub max_context_tokens: usize,
    pub max_decode_bytes: usize,
}

/// Manifest binding a tokenizer artifact to its exact interpretation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TokenizerManifest {
    pub tokenizer_id: String,
    pub tokenizer_version: String,
    pub artifact_format_version: u16,
    pub artifact_sha256: String,
    pub vocabulary_size: u32,
    pub preprocessing_profile: String,
    pub max_input_bytes: usize,
    pub max_context_tokens: usize,
    pub max_decode_bytes: usize,
}

/// Implemented by a concrete tokenizer package or adapter.
pub trait TokenizerBackend {
    fn descriptor(&self) -> TokenizerDescriptor;

    /// Exact serialized bytes whose digest is recorded in the manifest.
    fn artifact_bytes(&self) -> &[u8];

    fn encode(&self, text: &str) -> Result<Vec<u32>, String>;

    fn decode(&self, token_ids: &[u32]) -> Result<String, String>;
}

/// Failures detected before or during a bounded tokenizer operation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TokenizerError {
    InvalidManifest,
    ArtifactDigestMismatch,
    DescriptorMismatch,
    InputTooLarge { limit: usize, actual: usize },
    ContextTooLong { limit: usize, actual: usize },
    DecodedOutputTooLarge { limit: usize, actual: usize },
    TokenOutOfVocabulary { token_id: u32 },
    BackendFailure,
    ModelIncompatible,
}

impl TokenizerError {
    #[must_use]
    pub const fn code(&self) -> &'static str {
        match self {
            Self::InvalidManifest => "tokenizer.invalid_manifest",
            Self::ArtifactDigestMismatch => "tokenizer.artifact_digest_mismatch",
            Self::DescriptorMismatch => "tokenizer.descriptor_mismatch",
            Self::InputTooLarge { .. } => "tokenizer.input_too_large",
            Self::ContextTooLong { .. } => "tokenizer.context_too_long",
            Self::DecodedOutputTooLarge { .. } => "tokenizer.decoded_output_too_large",
            Self::TokenOutOfVocabulary { .. } => "tokenizer.token_out_of_vocabulary",
            Self::BackendFailure => "tokenizer.backend_failure",
            Self::ModelIncompatible => "tokenizer.model_incompatible",
        }
    }
}

impl std::fmt::Display for TokenizerError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(self.code())
    }
}

impl std::error::Error for TokenizerError {}

/// Validates the artifact once, then enforces the declared limits on each call.
#[derive(Debug)]
pub struct TokenizerRunner<B> {
    backend: B,
    descriptor: TokenizerDescriptor,
    artifact_sha256: String,
}

impl<B: TokenizerBackend> TokenizerRunner<B> {
    pub fn new(backend: B, manifest: TokenizerManifest) -> Result<Self, TokenizerError> {
        let descriptor = backend.descriptor();
        if manifest.tokenizer_id.trim().is_empty()
            || manifest.tokenizer_version.trim().is_empty()
            || manifest.tokenizer_id.len() > 128
            || manifest.tokenizer_version.len() > 128
            || manifest.artifact_format_version == 0
            || manifest.artifact_sha256.len() != 64
            || !manifest
                .artifact_sha256
                .bytes()
                .all(|byte| byte.is_ascii_hexdigit())
            || manifest.vocabulary_size == 0
            || manifest.preprocessing_profile.trim().is_empty()
            || manifest.max_input_bytes == 0
            || manifest.max_context_tokens == 0
            || manifest.max_decode_bytes == 0
        {
            return Err(TokenizerError::InvalidManifest);
        }

        if sha256_hex(backend.artifact_bytes()) != manifest.artifact_sha256.to_ascii_lowercase() {
            return Err(TokenizerError::ArtifactDigestMismatch);
        }

        if descriptor.id != manifest.tokenizer_id
            || descriptor.version != manifest.tokenizer_version
            || descriptor.format_version != manifest.artifact_format_version
            || descriptor.vocabulary_size != manifest.vocabulary_size
            || descriptor.preprocessing_profile != manifest.preprocessing_profile
            || descriptor.max_input_bytes != manifest.max_input_bytes
            || descriptor.max_context_tokens != manifest.max_context_tokens
            || descriptor.max_decode_bytes != manifest.max_decode_bytes
        {
            return Err(TokenizerError::DescriptorMismatch);
        }

        let artifact_sha256 = sha256_hex(backend.artifact_bytes());
        Ok(Self {
            backend,
            descriptor,
            artifact_sha256,
        })
    }

    #[must_use]
    pub fn descriptor(&self) -> &TokenizerDescriptor {
        &self.descriptor
    }

    /// SHA-256 of the exact artifact bytes validated during construction.
    #[must_use]
    pub fn artifact_sha256(&self) -> &str {
        &self.artifact_sha256
    }

    /// Ensure token IDs and encoded context fit the selected model backend.
    pub fn validate_model_compatibility(
        &self,
        model: &ModelDescriptor,
    ) -> Result<(), TokenizerError> {
        if self.descriptor.vocabulary_size != model.vocabulary_size
            || self.descriptor.max_context_tokens > model.max_context_tokens
        {
            return Err(TokenizerError::ModelIncompatible);
        }
        Ok(())
    }

    pub fn encode(&self, text: &str) -> Result<Vec<u32>, TokenizerError> {
        if text.len() > self.descriptor.max_input_bytes {
            return Err(TokenizerError::InputTooLarge {
                limit: self.descriptor.max_input_bytes,
                actual: text.len(),
            });
        }
        let token_ids = self
            .backend
            .encode(text)
            .map_err(|_| TokenizerError::BackendFailure)?;
        if token_ids.len() > self.descriptor.max_context_tokens {
            return Err(TokenizerError::ContextTooLong {
                limit: self.descriptor.max_context_tokens,
                actual: token_ids.len(),
            });
        }
        if let Some(token_id) = token_ids
            .iter()
            .copied()
            .find(|token_id| *token_id >= self.descriptor.vocabulary_size)
        {
            return Err(TokenizerError::TokenOutOfVocabulary { token_id });
        }
        Ok(token_ids)
    }

    pub fn decode(&self, token_ids: &[u32]) -> Result<String, TokenizerError> {
        if token_ids.len() > self.descriptor.max_context_tokens {
            return Err(TokenizerError::ContextTooLong {
                limit: self.descriptor.max_context_tokens,
                actual: token_ids.len(),
            });
        }
        if let Some(token_id) = token_ids
            .iter()
            .copied()
            .find(|token_id| *token_id >= self.descriptor.vocabulary_size)
        {
            return Err(TokenizerError::TokenOutOfVocabulary { token_id });
        }
        let text = self
            .backend
            .decode(token_ids)
            .map_err(|_| TokenizerError::BackendFailure)?;
        if text.len() > self.descriptor.max_decode_bytes {
            return Err(TokenizerError::DecodedOutputTooLarge {
                limit: self.descriptor.max_decode_bytes,
                actual: text.len(),
            });
        }
        Ok(text)
    }
}
