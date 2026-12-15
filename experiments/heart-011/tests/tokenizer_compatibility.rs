use heart009_tokenizer::{BpeConfig, BpeTokenizer};
use heart011_transformer::{
    next_byte_targets, DecoderConfig, DecoderModel, ModelError, BYTE_VOCAB_SIZE,
    HEART009_BYTE_TOKENIZER_ID, HEART009_BYTE_TOKENIZER_PROFILE, HEART009_BYTE_TOKENIZER_SHA256,
};
use sha2::{Digest, Sha256};

fn decode_hex(value: &str) -> Vec<u8> {
    assert_eq!(value.len() % 2, 0);
    (0..value.len())
        .step_by(2)
        .map(|index| u8::from_str_radix(&value[index..index + 2], 16).unwrap())
        .collect()
}

fn sha256_hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

#[test]
fn canonical_heart009_byte_artifact_matches_heart011_input_and_output_contract() {
    let artifact: serde_json::Value = serde_json::from_str(include_str!(
        "../../../artifacts/tokenizers/heart009-byte-only-v1.json"
    ))
    .unwrap();
    assert_eq!(artifact["artifact_id"], HEART009_BYTE_TOKENIZER_ID);
    assert_eq!(artifact["format_version"].as_u64(), Some(1));
    assert_eq!(
        artifact["preprocessing_profile"],
        HEART009_BYTE_TOKENIZER_PROFILE
    );
    assert_eq!(artifact["vocabulary_size"].as_u64(), Some(256));
    assert_eq!(artifact["merge_count"].as_u64(), Some(0));
    assert_eq!(
        artifact["compatible_model_contract"]["vocabulary_size"].as_u64(),
        Some(BYTE_VOCAB_SIZE as u64)
    );
    assert_eq!(artifact["special_tokens"].as_array().unwrap().len(), 0);
    assert_eq!(artifact["limits"]["max_context_tokens"].as_u64(), Some(64));
    assert_eq!(
        artifact["compatible_model_contract"]["max_context_tokens"].as_u64(),
        Some(64)
    );

    let serialized = decode_hex(artifact["artifact_bytes_hex"].as_str().unwrap());
    assert_eq!(
        sha256_hex(&serialized),
        artifact["artifact_sha256"].as_str().unwrap()
    );
    let tokenizer_digest: [u8; 32] = Sha256::digest(&serialized).into();
    assert_eq!(tokenizer_digest, HEART009_BYTE_TOKENIZER_SHA256);
    let tokenizer = BpeTokenizer::from_bytes(&serialized).unwrap();
    assert_eq!(tokenizer.format_version(), 1);
    assert_eq!(tokenizer.vocab_size(), BYTE_VOCAB_SIZE);

    // NUL is byte ID 0, not padding or BOS; multibyte Persian and emoji remain
    // their exact UTF-8 byte sequence because this artifact has no merge rules.
    let text = "\0سلام Sakura 🌸 e\u{301}";
    let token_ids = tokenizer.encode(text).unwrap();
    let expected = text
        .as_bytes()
        .iter()
        .map(|byte| u32::from(*byte))
        .collect::<Vec<_>>();
    assert_eq!(token_ids, expected);
    assert_eq!(tokenizer.decode(&token_ids).unwrap(), text);

    let model_tokens = token_ids
        .iter()
        .map(|token| u16::try_from(*token).unwrap())
        .collect::<Vec<_>>();
    assert_eq!(next_byte_targets(&model_tokens).unwrap(), model_tokens[1..]);
    let model = DecoderModel::new(0x4845_4152_5409, DecoderConfig::default()).unwrap();
    let logits = model.forward(&model_tokens).unwrap();
    assert_eq!(logits.len(), model_tokens.len());
    assert!(logits.iter().all(|row| row.len() == BYTE_VOCAB_SIZE));
}

#[test]
fn merged_heart009_tokens_are_rejected_by_the_byte_only_decoder() {
    let tokenizer = BpeTokenizer::train(
        &["abababababab"],
        BpeConfig {
            max_vocab_size: BYTE_VOCAB_SIZE + 1,
            min_pair_frequency: 1,
        },
    )
    .unwrap();
    assert!(tokenizer.vocab_size() > BYTE_VOCAB_SIZE);

    let merged_ids = tokenizer.encode("abababababab").unwrap();
    let merged_token = merged_ids
        .iter()
        .copied()
        .find(|token| *token >= BYTE_VOCAB_SIZE as u32)
        .expect("the trained BPE must emit at least one merge token");
    let merged_token = u16::try_from(merged_token).unwrap();

    assert_eq!(
        DecoderModel::new(0x4845_4152_5409, DecoderConfig::default())
            .unwrap()
            .forward(&[merged_token]),
        Err(ModelError::TokenOutOfRange)
    );
}
