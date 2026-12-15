//! Adapter that exposes the HEART-009 tokenizer through Sakura Core contracts.

use heart009_tokenizer::{BpeConfig, BpeTokenizer};
use sakura_core::tokenizer::{
    sha256_hex, TokenizerBackend, TokenizerDescriptor, TokenizerError, TokenizerManifest,
    TokenizerRunner,
};

/// Exact preprocessing contract used by HEART-009: raw UTF-8 bytes, no normalization.
pub const HEART009_BYTE_PROFILE: &str = "utf8-byte-bpe-v1";

/// Failure to load or construct a HEART-009 tokenizer artifact.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Heart009AdapterError {
    InvalidArtifact,
    InvalidLimits,
    VocabularyTooLarge,
}

impl std::fmt::Display for Heart009AdapterError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let code = match self {
            Self::InvalidArtifact => "heart009.invalid_artifact",
            Self::InvalidLimits => "heart009.invalid_limits",
            Self::VocabularyTooLarge => "heart009.vocabulary_too_large",
        };
        formatter.write_str(code)
    }
}

impl std::error::Error for Heart009AdapterError {}

/// Concrete HEART-009 BPE implementation behind the Core tokenizer trait.
#[derive(Debug, Clone)]
pub struct Heart009TokenizerAdapter {
    tokenizer: BpeTokenizer,
    artifact: Vec<u8>,
    descriptor: TokenizerDescriptor,
}

impl Heart009TokenizerAdapter {
    pub fn from_bytes(
        artifact: Vec<u8>,
        max_input_bytes: usize,
        max_context_tokens: usize,
        max_decode_bytes: usize,
    ) -> Result<Self, Heart009AdapterError> {
        if max_input_bytes == 0 || max_context_tokens == 0 || max_decode_bytes == 0 {
            return Err(Heart009AdapterError::InvalidLimits);
        }
        let tokenizer = BpeTokenizer::from_bytes(&artifact)
            .map_err(|_| Heart009AdapterError::InvalidArtifact)?;
        let vocabulary_size = u32::try_from(tokenizer.vocab_size())
            .map_err(|_| Heart009AdapterError::VocabularyTooLarge)?;
        let descriptor = TokenizerDescriptor {
            id: "heart009.bpe".into(),
            version: "0.1.0".into(),
            format_version: tokenizer.format_version(),
            vocabulary_size,
            preprocessing_profile: HEART009_BYTE_PROFILE.into(),
            max_input_bytes,
            max_context_tokens,
            max_decode_bytes,
        };
        Ok(Self {
            tokenizer,
            artifact,
            descriptor,
        })
    }

    /// Build a deterministic 256-entry byte-only tokenizer for HEART-011.
    pub fn byte_only(
        max_input_bytes: usize,
        max_context_tokens: usize,
        max_decode_bytes: usize,
    ) -> Result<Self, Heart009AdapterError> {
        let tokenizer = BpeTokenizer::train(
            &[""],
            BpeConfig {
                max_vocab_size: 256,
                min_pair_frequency: 1,
            },
        )
        .map_err(|_| Heart009AdapterError::InvalidArtifact)?;
        Self::from_bytes(
            tokenizer.to_bytes(),
            max_input_bytes,
            max_context_tokens,
            max_decode_bytes,
        )
    }

    #[must_use]
    pub fn manifest(&self) -> TokenizerManifest {
        TokenizerManifest {
            tokenizer_id: self.descriptor.id.clone(),
            tokenizer_version: self.descriptor.version.clone(),
            artifact_format_version: self.descriptor.format_version,
            artifact_sha256: sha256_hex(&self.artifact),
            vocabulary_size: self.descriptor.vocabulary_size,
            preprocessing_profile: self.descriptor.preprocessing_profile.clone(),
            max_input_bytes: self.descriptor.max_input_bytes,
            max_context_tokens: self.descriptor.max_context_tokens,
            max_decode_bytes: self.descriptor.max_decode_bytes,
        }
    }

    pub fn into_runner(self) -> Result<TokenizerRunner<Self>, TokenizerError> {
        let manifest = self.manifest();
        TokenizerRunner::new(self, manifest)
    }
}

impl TokenizerBackend for Heart009TokenizerAdapter {
    fn descriptor(&self) -> TokenizerDescriptor {
        self.descriptor.clone()
    }

    fn artifact_bytes(&self) -> &[u8] {
        &self.artifact
    }

    fn encode(&self, text: &str) -> Result<Vec<u32>, String> {
        self.tokenizer
            .encode(text)
            .map_err(|error| error.to_string())
    }

    fn decode(&self, token_ids: &[u32]) -> Result<String, String> {
        self.tokenizer
            .decode(token_ids)
            .map_err(|error| error.to_string())
    }
}
