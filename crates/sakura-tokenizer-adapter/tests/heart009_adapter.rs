use heart009_tokenizer::{BpeConfig, BpeTokenizer};
use sakura_core::{model_backend::ModelDescriptor, tokenizer::TokenizerBackend};
use sakura_tokenizer_adapter::{Heart009TokenizerAdapter, HEART009_BYTE_PROFILE};

fn limits() -> (usize, usize, usize) {
    (1024, 256, 4096)
}

#[test]
fn byte_only_artifact_is_compatible_with_current_heart011_vocabulary() {
    let (input, context, output) = limits();
    let adapter = Heart009TokenizerAdapter::byte_only(input, context, output)
        .expect("create byte-only tokenizer");
    let manifest = adapter.manifest();
    assert_eq!(manifest.vocabulary_size, 256);
    assert_eq!(manifest.preprocessing_profile, HEART009_BYTE_PROFILE);
    assert_eq!(
        manifest.artifact_sha256,
        "c6b6937129e72e5cca1469357744139c91dd96205a0d922fd810dd3c1d7fa99c"
    );
    assert_eq!(
        adapter.artifact_bytes(),
        &[0x53, 0x4b, 0x42, 0x50, 0x45, 0x30, 0x30, 0x31, 1, 0, 0, 1, 0, 0, 0, 0]
    );

    let runner = adapter.into_runner().expect("validate artifact");
    runner
        .validate_model_compatibility(&ModelDescriptor::new("heart011", "0.1.0", 256, 256))
        .expect("byte vocabulary matches model");

    let text = "سلام Sakura 🌸";
    let ids = runner.encode(text).expect("encode");
    assert_eq!(runner.decode(&ids).expect("decode"), text);
}

#[test]
fn merged_bpe_artifact_is_not_compatible_with_heart011_byte_vocabulary() {
    let tokenizer = BpeTokenizer::train(
        &["abababab"],
        BpeConfig {
            max_vocab_size: 258,
            min_pair_frequency: 1,
        },
    )
    .expect("train BPE");
    let artifact = tokenizer.to_bytes();
    let (input, context, output) = limits();
    let adapter = Heart009TokenizerAdapter::from_bytes(artifact, input, context, output)
        .expect("load BPE artifact");
    assert_eq!(adapter.manifest().vocabulary_size, 258);

    let runner = adapter.into_runner().expect("validate BPE artifact");
    assert!(runner
        .validate_model_compatibility(&ModelDescriptor::new("heart011", "0.1.0", 256, 256))
        .is_err());
}

#[test]
fn adapter_rejects_corrupted_artifact_bytes() {
    let (input, context, output) = limits();
    let adapter = Heart009TokenizerAdapter::byte_only(input, context, output)
        .expect("create byte-only tokenizer");
    let mut corrupt = adapter.artifact_bytes().to_vec();
    corrupt[0] ^= 0xff;
    assert!(Heart009TokenizerAdapter::from_bytes(corrupt, input, context, output).is_err());
}
