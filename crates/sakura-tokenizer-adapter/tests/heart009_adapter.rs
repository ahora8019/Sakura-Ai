use heart009_tokenizer::{BpeConfig, BpeTokenizer};
use sakura_core::{model_backend::ModelDescriptor, tokenizer::TokenizerBackend};
use sakura_tokenizer_adapter::{
    Heart009AdapterError, Heart009TokenizerAdapter, HEART009_BYTE_PROFILE,
};

fn limits() -> (usize, usize, usize) {
    (1024, 256, 4096)
}

fn byte_only_adapter() -> Heart009TokenizerAdapter {
    let (input, context, output) = limits();
    Heart009TokenizerAdapter::byte_only(input, context, output)
        .expect("create byte-only tokenizer")
}

#[test]
fn byte_only_round_trips_persian_english_and_zwnj() {
    let adapter = byte_only_adapter();
    let runner = adapter.into_runner().expect("validate byte-only artifact");

    for text in ["سلام", "Sakura AI", "می‌خواهم"] {
        let ids = runner.encode(text).expect("encode text");
        assert_eq!(runner.decode(&ids).expect("decode text"), text);
    }
}

#[test]
fn artifact_bytes_are_preserved_exactly() {
    let adapter = byte_only_adapter();
    assert_eq!(
        adapter.artifact_bytes(),
        &[0x53, 0x4b, 0x42, 0x50, 0x45, 0x30, 0x30, 0x31, 1, 0, 0, 1, 0, 0, 0, 0]
    );
}

#[test]
fn manifest_digest_matches_exact_artifact_bytes() {
    let adapter = byte_only_adapter();
    let manifest = adapter.manifest();

    assert_eq!(
        manifest.artifact_sha256,
        sakura_core::sha256_hex(adapter.artifact_bytes())
    );
    assert_eq!(
        manifest.artifact_sha256,
        "c6b6937129e72e5cca1469357744139c91dd96205a0d922fd810dd3c1d7fa99c"
    );
    assert_eq!(
        manifest.vocabulary_size,
        adapter.descriptor().vocabulary_size
    );
    assert_eq!(
        manifest.preprocessing_profile,
        HEART009_BYTE_PROFILE
    );
}

#[test]
fn corrupt_artifact_is_rejected() {
    let adapter = byte_only_adapter();
    let (input, context, output) = limits();
    let mut corrupt = adapter.artifact_bytes().to_vec();
    corrupt[0] ^= 0xff;

    assert!(matches!(
        Heart009TokenizerAdapter::from_bytes(corrupt, input, context, output),
        Err(Heart009AdapterError::InvalidArtifact)
    ));
}

#[test]
fn byte_only_vocabulary_matches_heart011_model() {
    let adapter = byte_only_adapter();
    let runner = adapter.into_runner().expect("validate artifact");

    assert_eq!(runner.descriptor().vocabulary_size, 256);
    runner
        .validate_model_compatibility(&ModelDescriptor::new("heart011", "0.1.0", 256, 256))
        .expect("byte vocabulary matches model");
}

#[test]
fn merged_bpe_vocabulary_is_rejected_by_byte_only_heart011_model() {
    let tokenizer = BpeTokenizer::train(
        &["abababab"],
        BpeConfig {
            max_vocab_size: 258,
            min_pair_frequency: 1,
        },
    )
    .expect("train merged BPE");
    let (input, context, output) = limits();
    let adapter =
        Heart009TokenizerAdapter::from_bytes(tokenizer.to_bytes(), input, context, output)
            .expect("load merged BPE artifact");

    assert_eq!(adapter.descriptor().vocabulary_size, 258);
    let runner = adapter.into_runner().expect("validate merged artifact");
    assert!(runner
        .validate_model_compatibility(&ModelDescriptor::new("heart011", "0.1.0", 256, 256))
        .is_err());
}

#[test]
fn adapter_supports_bpe_artifacts_with_and_without_merges() {
    let byte_only = byte_only_adapter();
    assert_eq!(byte_only.descriptor().vocabulary_size, 256);

    let merged = BpeTokenizer::train(
        &["abababababab"],
        BpeConfig {
            max_vocab_size: 260,
            min_pair_frequency: 1,
        },
    )
    .expect("train BPE with merges");
    assert!(merged.vocab_size() > 256);

    let (input, context, output) = limits();
    let adapter = Heart009TokenizerAdapter::from_bytes(
        merged.to_bytes(),
        input,
        context,
        output,
    )
    .expect("load merged BPE");
    let runner = adapter.into_runner().expect("validate merged BPE");
    let ids = runner.encode("abababababab").expect("encode merged text");
    assert_eq!(
        runner.decode(&ids).expect("decode merged text"),
        "abababababab"
    );
}

#[test]
fn zero_resource_limits_are_rejected() {
    assert!(matches!(
        Heart009TokenizerAdapter::byte_only(0, 256, 4096),
        Err(Heart009AdapterError::InvalidLimits)
    ));
    assert!(matches!(
        Heart009TokenizerAdapter::byte_only(1024, 0, 4096),
        Err(Heart009AdapterError::InvalidLimits)
    ));
    assert!(matches!(
        Heart009TokenizerAdapter::byte_only(1024, 256, 0),
        Err(Heart009AdapterError::InvalidLimits)
    ));
}

#[test]
fn input_context_and_decode_output_limits_are_enforced() {
    let input_limited =
        Heart009TokenizerAdapter::byte_only(2, 256, 4096).expect("create input-limited adapter");
    let input_runner = input_limited
        .into_runner()
        .expect("validate input-limited adapter");
    assert!(input_runner.encode("abc").is_err());

    let context_limited =
        Heart009TokenizerAdapter::byte_only(1024, 2, 4096).expect("create context-limited adapter");
    let context_runner = context_limited
        .into_runner()
        .expect("validate context-limited adapter");
    assert!(context_runner.encode("abc").is_err());

    let output_limited =
        Heart009TokenizerAdapter::byte_only(1024, 256, 2).expect("create output-limited adapter");
    let output_runner = output_limited
        .into_runner()
        .expect("validate output-limited adapter");
    let ids = output_runner
        .encode("hello")
        .expect("encode within input/context limits");
    assert!(output_runner.decode(&ids).is_err());
}
