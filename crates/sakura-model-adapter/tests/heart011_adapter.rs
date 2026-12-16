use sakura_core::{sha256_hex, ModelBackend, ModelRunner};
use sakura_model_adapter::{Heart011ModelAdapter, VerifiedModelPackageView};
use sakura_tokenizer_adapter::Heart009TokenizerAdapter;
use sakura_transformer::DecoderConfig;

#[test]
fn adapter_returns_last_position_logits_through_core_runner() {
    let backend = Heart011ModelAdapter::new(41, DecoderConfig::default()).unwrap();
    let runner = ModelRunner::new(backend).unwrap();
    let input = [b'S' as u32, b'a' as u32, b'k' as u32];

    let output = runner.infer_next(&input).unwrap();

    assert_eq!(output.logits.len(), 256);
    assert!(output.logits.iter().all(|value| value.is_finite()));
    assert!(output.predicted_token_id < 256);
}

#[test]
fn fixed_seed_and_input_produce_identical_core_outputs() {
    let input = [b'S' as u32, b'a' as u32, b'k' as u32];

    let left_backend = Heart011ModelAdapter::new(99, DecoderConfig::default()).unwrap();
    let left_runner = ModelRunner::new(left_backend).unwrap();
    let left = left_runner.infer_next(&input).unwrap();

    let right_backend = Heart011ModelAdapter::new(99, DecoderConfig::default()).unwrap();
    let right_runner = ModelRunner::new(right_backend).unwrap();
    let right = right_runner.infer_next(&input).unwrap();

    assert_eq!(left, right);
}

#[test]
fn tokenizer_artifact_and_transformer_run_as_one_validated_path() {
    let tokenizer_adapter = Heart009TokenizerAdapter::byte_only(1024, 64, 4096).unwrap();
    let tokenizer = tokenizer_adapter.into_runner().unwrap();
    let backend = Heart011ModelAdapter::new(1234, DecoderConfig::default()).unwrap();
    let descriptor = backend.descriptor();

    tokenizer.validate_model_compatibility(&descriptor).unwrap();

    let token_ids = tokenizer.encode("Sakura سلام 🌸").unwrap();
    let model = ModelRunner::new(backend).unwrap();
    let output = model.infer_next(&token_ids).unwrap();

    assert_eq!(output.logits.len(), 256);
    assert!(output.logits.iter().all(|value| value.is_finite()));
    assert!(output.predicted_token_id < 256);
}

#[test]
fn core_runner_rejects_context_longer_than_transformer_limit() {
    let backend = Heart011ModelAdapter::new(7, DecoderConfig::default()).unwrap();
    let runner = ModelRunner::new(backend).unwrap();
    let input = vec![1; 65];

    assert!(runner.infer_next(&input).is_err());
}

#[test]
fn core_runner_rejects_token_ids_outside_byte_vocabulary() {
    let backend = Heart011ModelAdapter::new(7, DecoderConfig::default()).unwrap();
    let runner = ModelRunner::new(backend).unwrap();

    assert!(runner.infer_next(&[256]).is_err());
}

struct StubVerifiedModelPackage {
    checkpoint_sha256: String,
    max_context_tokens: usize,
}

impl StubVerifiedModelPackage {
    fn verify(checkpoint: &[u8]) -> Self {
        Self {
            checkpoint_sha256: sha256_hex(checkpoint),
            max_context_tokens: DecoderConfig::default().context_length,
        }
    }
}

impl VerifiedModelPackageView for StubVerifiedModelPackage {
    fn checkpoint_sha256(&self) -> &str {
        &self.checkpoint_sha256
    }

    fn checkpoint_format(&self) -> &str {
        "SKH01101"
    }

    fn model_id(&self) -> &str {
        "heart011.transformer"
    }

    fn model_version(&self) -> &str {
        "0.1.0"
    }

    fn vocabulary_size(&self) -> u32 {
        256
    }

    fn max_context_tokens(&self) -> usize {
        self.max_context_tokens
    }
}

#[test]
fn stub_package_checkpoint_loads_identical_transformer_parameters() {
    let original = Heart011ModelAdapter::new(2026, DecoderConfig::default()).unwrap();
    let checkpoint = original.checkpoint_bytes().unwrap();
    let verified = StubVerifiedModelPackage::verify(&checkpoint);

    assert_eq!(verified.checkpoint_sha256(), sha256_hex(&checkpoint));

    let restored =
        Heart011ModelAdapter::from_verified_checkpoint_bytes(&checkpoint, &verified).unwrap();
    let mut tampered = checkpoint.clone();
    tampered[12] ^= 0x01;
    assert!(Heart011ModelAdapter::from_verified_checkpoint_bytes(&tampered, &verified).is_err());
    let input = [b'S' as u32, b'a' as u32, b'k' as u32];
    assert_eq!(
        original.infer_next_logits(&input).unwrap(),
        restored.infer_next_logits(&input).unwrap()
    );
}

#[test]
fn adapter_rejects_malformed_checkpoint_bytes() {
    assert!(Heart011ModelAdapter::from_checkpoint_bytes(b"not-a-checkpoint").is_err());
}

// Deferred to M6 — real ModelPackage::verify and its tests require VerifiedModelPackage (Issue #36)
