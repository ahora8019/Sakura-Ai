use sakura_core::{
    model_backend::ModelDescriptor,
    tokenizer::{
        sha256_hex, TokenizerBackend, TokenizerDescriptor, TokenizerError, TokenizerManifest,
        TokenizerRunner,
    },
};

#[derive(Debug)]
struct ByteTokenizer {
    artifact: Vec<u8>,
}

impl TokenizerBackend for ByteTokenizer {
    fn descriptor(&self) -> TokenizerDescriptor {
        TokenizerDescriptor {
            id: "test.byte".into(),
            version: "1.0.0".into(),
            format_version: 1,
            vocabulary_size: 256,
            preprocessing_profile: "utf8-bytes-exact-v1".into(),
            max_input_bytes: 64,
            max_context_tokens: 64,
            max_decode_bytes: 128,
        }
    }

    fn artifact_bytes(&self) -> &[u8] {
        &self.artifact
    }

    fn encode(&self, text: &str) -> Result<Vec<u32>, String> {
        Ok(text
            .as_bytes()
            .iter()
            .map(|byte| u32::from(*byte))
            .collect())
    }

    fn decode(&self, ids: &[u32]) -> Result<String, String> {
        let bytes = ids
            .iter()
            .map(|id| u8::try_from(*id).map_err(|_| "invalid byte token".to_owned()))
            .collect::<Result<Vec<_>, _>>()?;
        String::from_utf8(bytes).map_err(|_| "invalid UTF-8".to_owned())
    }
}

fn manifest(artifact: &[u8]) -> TokenizerManifest {
    TokenizerManifest {
        tokenizer_id: "test.byte".into(),
        tokenizer_version: "1.0.0".into(),
        artifact_format_version: 1,
        artifact_sha256: sha256_hex(artifact),
        vocabulary_size: 256,
        preprocessing_profile: "utf8-bytes-exact-v1".into(),
        max_input_bytes: 64,
        max_context_tokens: 64,
        max_decode_bytes: 128,
    }
}

fn runner() -> TokenizerRunner<ByteTokenizer> {
    let artifact = b"stable test artifact".to_vec();
    TokenizerRunner::new(
        ByteTokenizer {
            artifact: artifact.clone(),
        },
        manifest(&artifact),
    )
    .expect("valid tokenizer")
}

#[test]
fn runner_verifies_artifact_digest_and_descriptor() {
    let artifact = b"artifact".to_vec();
    let mut invalid = manifest(&artifact);
    invalid.artifact_sha256 = "0".repeat(64);
    assert_eq!(
        TokenizerRunner::new(ByteTokenizer { artifact }, invalid).unwrap_err(),
        TokenizerError::ArtifactDigestMismatch
    );
}

#[test]
fn manifest_must_bind_tokenizer_identity_and_version() {
    let artifact = b"artifact".to_vec();

    let mut wrong_id = manifest(&artifact);
    wrong_id.tokenizer_id = "other.tokenizer".into();
    assert_eq!(
        TokenizerRunner::new(
            ByteTokenizer {
                artifact: artifact.clone(),
            },
            wrong_id,
        )
        .unwrap_err(),
        TokenizerError::DescriptorMismatch
    );

    let mut wrong_version = manifest(&artifact);
    wrong_version.tokenizer_version = "2.0.0".into();
    assert_eq!(
        TokenizerRunner::new(ByteTokenizer { artifact }, wrong_version).unwrap_err(),
        TokenizerError::DescriptorMismatch
    );
}

#[test]
fn runner_preserves_exact_utf8_round_trip() {
    let tokenizer = runner();
    let text = "سلام 👩‍💻 é";
    let ids = tokenizer.encode(text).expect("encode");
    assert_eq!(tokenizer.decode(&ids).expect("decode"), text);
}

#[test]
fn runner_enforces_input_context_and_vocabulary_limits() {
    let tokenizer = runner();
    assert_eq!(
        tokenizer.encode(&"x".repeat(65)).unwrap_err(),
        TokenizerError::InputTooLarge {
            limit: 64,
            actual: 65
        }
    );
    let invalid_ids = vec![256];
    assert_eq!(
        tokenizer.decode(&invalid_ids).unwrap_err(),
        TokenizerError::TokenOutOfVocabulary { token_id: 256 }
    );
}

#[test]
fn manifest_must_match_preprocessing_and_vocabulary_contract() {
    let artifact = b"artifact".to_vec();
    let mut invalid = manifest(&artifact);
    invalid.preprocessing_profile = "normalized-unicode".into();
    assert_eq!(
        TokenizerRunner::new(ByteTokenizer { artifact }, invalid).unwrap_err(),
        TokenizerError::DescriptorMismatch
    );
}

#[test]
fn sha256_helper_is_stable() {
    assert_eq!(
        sha256_hex(b"abc"),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
}

#[test]
fn tokenizer_contract_must_match_model_vocabulary_and_context() {
    let tokenizer = runner();
    let compatible = ModelDescriptor::new("heart011", "0.1.0", 256, 64);
    assert_eq!(tokenizer.validate_model_compatibility(&compatible), Ok(()));

    let wrong_vocab = ModelDescriptor::new("bpe-model", "0.1.0", 300, 64);
    assert_eq!(
        tokenizer
            .validate_model_compatibility(&wrong_vocab)
            .unwrap_err(),
        TokenizerError::ModelIncompatible
    );

    let short_context = ModelDescriptor::new("short-context", "0.1.0", 256, 32);
    assert_eq!(
        tokenizer
            .validate_model_compatibility(&short_context)
            .unwrap_err(),
        TokenizerError::ModelIncompatible
    );
}
