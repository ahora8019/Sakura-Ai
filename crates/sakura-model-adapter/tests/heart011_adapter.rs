use heart011_transformer::DecoderConfig;
use sakura_core::{
    sha256_hex, ModelBackend, ModelPackage, ModelPackageManifest, ModelPackageStage, ModelRunner,
};
use sakura_model_adapter::Heart011ModelAdapter;
use sakura_tokenizer_adapter::Heart009TokenizerAdapter;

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

#[test]
fn verified_package_checkpoint_loads_identical_transformer_parameters() {
    let original = Heart011ModelAdapter::new(2026, DecoderConfig::default()).unwrap();
    let checkpoint = original.checkpoint_bytes().unwrap();
    let tokenizer = Heart009TokenizerAdapter::byte_only(1024, 64, 4096)
        .unwrap()
        .into_runner()
        .unwrap();
    let descriptor = original.descriptor();
    let manifest = ModelPackageManifest {
        schema_version: 1,
        package_id: "sakura.heart011.test".into(),
        package_version: "0.1.0".into(),
        model_id: descriptor.id.clone(),
        model_version: descriptor.version.clone(),
        architecture: "decoder_only_transformer".into(),
        checkpoint_file: "checkpoint.bin".into(),
        checkpoint_format: "SKH01101".into(),
        checkpoint_sha256: sha256_hex(&checkpoint),
        tokenizer_id: tokenizer.descriptor().id.clone(),
        tokenizer_version: tokenizer.descriptor().version.clone(),
        tokenizer_artifact_sha256: tokenizer.artifact_sha256().into(),
        vocabulary_size: descriptor.vocabulary_size,
        max_context_tokens: descriptor.max_context_tokens,
        stage: ModelPackageStage::Research,
    };

    let verified = ModelPackage::verify(manifest, &checkpoint, &descriptor, &tokenizer).unwrap();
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


#[test]
fn generation_runner_connects_byte_tokenizer_to_transformer_end_to_end() {
    use sakura_core::generation::{GenerationRunner, GenerationStopReason};

    let tokenizer = Heart009TokenizerAdapter::byte_only(1024, 64, 4096)
        .unwrap()
        .into_runner()
        .unwrap();
    let model = Heart011ModelAdapter::new(20261215, DecoderConfig::default()).unwrap();
    let generation = GenerationRunner::new(model, tokenizer).unwrap();

    let result = generation.generate_greedy("Sakura", 4).unwrap();

    assert_eq!(result.input_token_count, 6);
    assert_eq!(result.generated_token_ids.len(), 4);
    assert!(result.generated_token_ids.iter().all(|token| *token < 256));
    assert_eq!(result.text.as_bytes().len(), 4);
    assert_eq!(result.stop_reason, GenerationStopReason::OutputBudgetReached);
}
