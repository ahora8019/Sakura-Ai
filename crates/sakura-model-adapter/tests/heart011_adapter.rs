use heart011_transformer::DecoderConfig;
use sakura_core::{ModelBackend, ModelRunner, tokenizer::TokenizerBackend};
use sakura_model_adapter::Heart011ModelAdapter;
use sakura_tokenizer_adapter::Heart009TokenizerAdapter;

#[test]
fn adapter_returns_last_position_logits_through_core_runner() {
    let backend = Heart011ModelAdapter::new(41, DecoderConfig::default())
        .expect("construct HEART-011 adapter");
    let runner = ModelRunner::new(backend).expect("validate model descriptor");

    let output = runner
        .infer_next(&[b'S' as u32, b'a' as u32, b'k' as u32])
        .expect("run next-token inference");

    assert_eq!(output.logits.len(), 256);
    assert!(output.logits.iter().all(|value| value.is_finite()));
    assert!(output.predicted_token_id < 256);
}

#[test]
fn fixed_seed_and_input_produce_identical_core_outputs() {
    let input = [b'S' as u32, b'a' as u32, b'k' as u32];
    let left = ModelRunner::new(
        Heart011ModelAdapter::new(99, DecoderConfig::default()).unwrap(),
    )
    .unwrap()
    .infer_next(&input)
    .unwrap();
    let right = ModelRunner::new(
        Heart011ModelAdapter::new(99, DecoderConfig::default()).unwrap(),
    )
    .unwrap()
    .infer_next(&input)
    .unwrap();

    assert_eq!(left, right);
}

#[test]
fn tokenizer_artifact_and_transformer_run_as_one_validated_path() {
    let tokenizer = Heart009TokenizerAdapter::byte_only(1024, 64, 4096)
        .expect("construct pinned byte-only tokenizer")
        .into_runner()
        .expect("validate tokenizer artifact");
    let backend = Heart011ModelAdapter::new(1234, DecoderConfig::default())
        .expect("construct HEART-011 adapter");
    let descriptor = backend.descriptor();

    tokenizer
        .validate_model_compatibility(&descriptor)
        .expect("tokenizer vocabulary and context must match model");

    let token_ids = tokenizer.encode("Sakura سلام 🌸").expect("encode UTF-8 input");
    let model = ModelRunner::new(backend).expect("construct Core model runner");
    let output = model
        .infer_next(&token_ids)
        .expect("execute integrated forward pass");

    assert_eq!(output.logits.len(), 256);
    assert!(output.logits.iter().all(|value| value.is_finite()));
    assert!(output.predicted_token_id < 256);
}

#[test]
fn core_runner_rejects_context_longer_than_transformer_limit() {
    let runner = ModelRunner::new(
        Heart011ModelAdapter::new(7, DecoderConfig::default()).unwrap(),
    )
    .unwrap();
    let input = vec![1; 65];

    assert!(runner.infer_next(&input).is_err());
}

#[test]
fn core_runner_rejects_token_ids_outside_byte_vocabulary() {
    let runner = ModelRunner::new(
        Heart011ModelAdapter::new(7, DecoderConfig::default()).unwrap(),
    )
    .unwrap();

    assert!(runner.infer_next(&[256]).is_err());
}
