//! Integrity and compatibility checks for versioned model packages.
//!
//! The package verifier is separate from model-specific checkpoint
//! deserialization. It proves that supplied bytes match the manifest and that
//! model/tokenizer contracts agree before an adapter loads any weights.

use crate::{sha256_hex, ModelDescriptor, TokenizerBackend, TokenizerRunner};
use serde::{Deserialize, Serialize};

const MODEL_PACKAGE_SCHEMA_VERSION: u16 = 1;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ModelPackageStage {
    Research,
    Evaluation,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ModelPackageManifest {
    pub schema_version: u16,
    pub package_id: String,
    pub package_version: String,
    pub model_id: String,
    pub model_version: String,
    pub architecture: String,
    pub checkpoint_file: String,
    pub checkpoint_format: String,
    pub checkpoint_sha256: String,
    pub tokenizer_id: String,
    pub tokenizer_version: String,
    pub tokenizer_artifact_sha256: String,
    pub vocabulary_size: u32,
    pub max_context_tokens: usize,
    pub stage: ModelPackageStage,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ModelPackageError {
    InvalidManifest,
    UnsafeCheckpointPath,
    EmptyCheckpoint,
    CheckpointDigestMismatch,
    TokenizerDigestMismatch,
    ModelDescriptorMismatch,
    TokenizerDescriptorMismatch,
}

impl ModelPackageError {
    #[must_use]
    pub const fn code(&self) -> &'static str {
        match self {
            Self::InvalidManifest => "model_package.invalid_manifest",
            Self::UnsafeCheckpointPath => "model_package.unsafe_checkpoint_path",
            Self::EmptyCheckpoint => "model_package.empty_checkpoint",
            Self::CheckpointDigestMismatch => "model_package.checkpoint_digest_mismatch",
            Self::TokenizerDigestMismatch => "model_package.tokenizer_digest_mismatch",
            Self::ModelDescriptorMismatch => "model_package.model_descriptor_mismatch",
            Self::TokenizerDescriptorMismatch => "model_package.tokenizer_descriptor_mismatch",
        }
    }
}

impl std::fmt::Display for ModelPackageError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(self.code())
    }
}

impl std::error::Error for ModelPackageError {}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VerifiedModelPackage {
    manifest: ModelPackageManifest,
    checkpoint_sha256: String,
}

impl VerifiedModelPackage {
    #[must_use]
    pub fn manifest(&self) -> &ModelPackageManifest {
        &self.manifest
    }

    #[must_use]
    pub fn checkpoint_sha256(&self) -> &str {
        &self.checkpoint_sha256
    }

    /// The stage is descriptive metadata, not an authorization or promotion.
    #[must_use]
    pub const fn stage(&self) -> ModelPackageStage {
        self.manifest.stage
    }
}

pub struct ModelPackage;

impl ModelPackage {
    /// Verify manifest syntax, checkpoint integrity, and tokenizer/model binding.
    ///
    /// The supplied checkpoint bytes must be the exact bytes that the adapter
    /// intends to deserialize. This verifier does not deserialize or trust weights.
    pub fn verify<B: TokenizerBackend>(
        manifest: ModelPackageManifest,
        checkpoint_bytes: &[u8],
        model: &ModelDescriptor,
        tokenizer: &TokenizerRunner<B>,
    ) -> Result<VerifiedModelPackage, ModelPackageError> {
        if manifest.schema_version != MODEL_PACKAGE_SCHEMA_VERSION
            || is_blank(&manifest.package_id)
            || is_blank(&manifest.package_version)
            || is_blank(&manifest.model_id)
            || is_blank(&manifest.model_version)
            || is_blank(&manifest.architecture)
            || is_blank(&manifest.checkpoint_format)
            || is_blank(&manifest.tokenizer_id)
            || is_blank(&manifest.tokenizer_version)
            || !is_sha256(&manifest.checkpoint_sha256)
            || !is_sha256(&manifest.tokenizer_artifact_sha256)
            || manifest.vocabulary_size == 0
            || manifest.max_context_tokens == 0
        {
            return Err(ModelPackageError::InvalidManifest);
        }

        if !is_safe_relative_path(&manifest.checkpoint_file) {
            return Err(ModelPackageError::UnsafeCheckpointPath);
        }
        if checkpoint_bytes.is_empty() {
            return Err(ModelPackageError::EmptyCheckpoint);
        }

        let checkpoint_sha256 = sha256_hex(checkpoint_bytes);
        if checkpoint_sha256 != manifest.checkpoint_sha256 {
            return Err(ModelPackageError::CheckpointDigestMismatch);
        }
        if tokenizer.artifact_sha256() != manifest.tokenizer_artifact_sha256 {
            return Err(ModelPackageError::TokenizerDigestMismatch);
        }

        if model.id != manifest.model_id
            || model.version != manifest.model_version
            || model.vocabulary_size != manifest.vocabulary_size
            || model.max_context_tokens != manifest.max_context_tokens
        {
            return Err(ModelPackageError::ModelDescriptorMismatch);
        }

        let tokenizer_descriptor = tokenizer.descriptor();
        if tokenizer_descriptor.id != manifest.tokenizer_id
            || tokenizer_descriptor.version != manifest.tokenizer_version
            || tokenizer_descriptor.vocabulary_size != manifest.vocabulary_size
            || tokenizer_descriptor.max_context_tokens > manifest.max_context_tokens
        {
            return Err(ModelPackageError::TokenizerDescriptorMismatch);
        }

        Ok(VerifiedModelPackage {
            manifest,
            checkpoint_sha256,
        })
    }
}

fn is_blank(value: &str) -> bool {
    value.trim().is_empty()
}

fn is_sha256(value: &str) -> bool {
    value.len() == 64
        && value
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
}

fn is_safe_relative_path(value: &str) -> bool {
    if value.is_empty() || value.starts_with('/') || value.contains(char::from(92)) {
        return false;
    }

    value.split('/').all(is_safe_path_component)
}

/// Enforce portable relative-path rules before a host platform joins this
/// manifest value to a package directory. Reject Windows drive prefixes and
/// NTFS alternate data stream separators even when validating on Unix.
fn is_safe_path_component(component: &str) -> bool {
    if component.is_empty()
        || component == "."
        || component == ".."
        || component.ends_with('.')
        || component.ends_with(' ')
        || component.chars().any(|character| {
            character.is_control() || matches!(character, '<' | '>' | ':' | '"' | '|' | '?' | '*')
        })
    {
        return false;
    }

    let device_name = component
        .split('.')
        .next()
        .unwrap_or_default()
        .trim_end_matches(|character| character == ' ' || character == '.')
        .to_ascii_uppercase();
    if matches!(device_name.as_str(), "CON" | "PRN" | "AUX" | "NUL") {
        return false;
    }

    let numbered_device = device_name
        .strip_prefix("COM")
        .or_else(|| device_name.strip_prefix("LPT"))
        .is_some_and(|suffix| {
            matches!(suffix, "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9")
        });

    !numbered_device
}
