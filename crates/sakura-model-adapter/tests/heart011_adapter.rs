use heart011_transformer::DecoderConfig;
use sakura_core::{ModelBackend, ModelRunner};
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
