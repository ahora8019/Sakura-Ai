use sakura_core::{
    ByteBpeConfig, ByteBpeTokenizer, TokenizerBackend, TokenizerError, TokenizerRunner,
};

fn config() -> ByteBpeConfig {
    ByteBpeConfig::new(280, 2, 4096, 4096, 1024)
}

#[test]
fn trained_tokenizer_round_trips_persian_and_english() {
    let corpus = [
        "سلام دنیا",
        "سلام ساکورا",
        "Sakura understands Persian and English",
        "سلام Sakura",
    ];
    let tokenizer = ByteBpeTokenizer::train(&corpus, &config()).expect("train tokenizer");
    let model_contract = tokenizer.model_contract(1024);
    let runner = TokenizerRunner::new(tokenizer, &model_contract).expect("compatible model");

    for input in ["سلام دنیا", "Sakura AI", "درود 🌸", "Hello، دنیا!"] {
        let ids = runner.encode(input).expect("encode multilingual input");
        assert_eq!(runner.decode(&ids).expect("decode"), input);
    }
}

#[test]
fn training_is_deterministic_and_fingerprint_tracks_vocabulary() {
    let corpus = ["سلام دنیا", "سلام ساکورا", "Sakura AI"];
    let first = ByteBpeTokenizer::train(&corpus, &config()).expect("first training");
    let second = ByteBpeTokenizer::train(&corpus, &config()).expect("second training");
    assert_eq!(first.descriptor(), second.descriptor());

    let changed = ByteBpeTokenizer::train(&["different corpus", "متن متفاوت"], &config())
        .expect("changed training");
    assert_ne!(
        first.descriptor().binding.vocabulary_fingerprint,
        changed.descriptor().binding.vocabulary_fingerprint
    );
}

#[test]
fn learned_merges_reduce_token_count_for_repeated_text() {
    let corpus = ["hello hello hello", "hello there hello", "hello hello"];
    let tokenizer = ByteBpeTokenizer::train(&corpus, &config()).expect("train tokenizer");
    let baseline_bytes = "hello hello".len();
    let encoded = tokenizer.encode("hello hello").expect("encode");
    assert!(encoded.len() < baseline_bytes);
}

#[test]
fn tokenizer_respects_vocabulary_and_resource_limits() {
    let small = ByteBpeConfig::new(260, 2, 8, 8, 4);
    let tokenizer = ByteBpeTokenizer::train(&["سلام سلام"], &small).expect("train");
    assert!(tokenizer.descriptor().vocabulary_size <= 260);

    let model = tokenizer.model_contract(4);
    let runner = TokenizerRunner::new(tokenizer, &model).expect("compatible");
    assert!(matches!(
        runner.encode("this input is too long"),
        Err(TokenizerError::InputTooLarge { .. })
    ));
}

#[test]
fn tokenizer_rejects_empty_corpus_and_invalid_training_configuration() {
    assert!(ByteBpeTokenizer::train(&[], &config()).is_err());
    assert!(ByteBpeTokenizer::train(&[""], &config()).is_err());
    assert!(ByteBpeTokenizer::train(&["hello"], &ByteBpeConfig::new(255, 1, 10, 10, 10)).is_err());
}

#[test]
fn byte_fallback_round_trips_characters_absent_from_training_corpus() {
    let tokenizer = ByteBpeTokenizer::train(&["hello world"], &config()).expect("train");
    let input = "ქართული 日本語 فارسی 🚀";
    let ids = tokenizer.encode(input).expect("encode unseen unicode");
    assert_eq!(
        tokenizer.decode(&ids).expect("decode unseen unicode"),
        input
    );
}

#[test]
fn tokenizer_bounds_total_training_corpus_bytes() {
    let mut bounded = config();
    bounded.max_training_bytes = 4;
    assert_eq!(
        ByteBpeTokenizer::train(&["hello"], &bounded).err(),
        Some(TokenizerError::InputTooLarge {
            limit: 4,
            actual: 5,
        })
    );
}

#[test]
fn vocabulary_artifact_round_trips_across_reload() {
    let tokenizer =
        ByteBpeTokenizer::train(&["سلام Sakura", "hello hello", "متن آزمایشی"], &config())
            .expect("train tokenizer");
    let artifact = tokenizer.to_artifact_bytes().expect("serialize artifact");
    let loaded = ByteBpeTokenizer::from_artifact_bytes(&artifact).expect("reload artifact");

    assert_eq!(loaded.descriptor(), tokenizer.descriptor());
    assert_eq!(loaded.merge_count(), tokenizer.merge_count());
    for input in ["سلام دنیا", "Sakura AI", "ქართული 🚀"] {
        assert_eq!(
            loaded
                .decode(&loaded.encode(input).expect("encode"))
                .expect("decode"),
            input
        );
    }
}

#[test]
fn vocabulary_artifact_rejects_modified_payload() {
    let tokenizer = ByteBpeTokenizer::train(&["hello hello"], &config()).expect("train");
    let mut artifact = tokenizer.to_artifact_bytes().expect("serialize");
    let position = artifact
        .iter()
        .position(|byte| *byte == b'h')
        .expect("payload byte");
    artifact[position] ^= 1;
    assert!(matches!(
        ByteBpeTokenizer::from_artifact_bytes(&artifact),
        Err(TokenizerError::InvalidArtifact)
    ));
}

#[test]
fn vocabulary_artifact_rejects_unknown_schema_and_trailing_data() {
    let tokenizer = ByteBpeTokenizer::train(&["hello world"], &config()).expect("train");
    let artifact = tokenizer.to_artifact_bytes().expect("serialize");
    let mut trailing = artifact.clone();
    trailing.extend_from_slice(b"garbage");
    assert!(matches!(
        ByteBpeTokenizer::from_artifact_bytes(&trailing),
        Err(TokenizerError::InvalidArtifact)
    ));

    let unknown_schema = br#"{"schema_version":999}"#;
    assert!(matches!(
        ByteBpeTokenizer::from_artifact_bytes(unknown_schema),
        Err(TokenizerError::InvalidArtifact)
    ));
}

#[test]
fn text_policy_is_explicit_and_preserves_original_unicode() {
    let tokenizer =
        ByteBpeTokenizer::train(&["سلام دنیا", "hello world"], &config()).expect("train tokenizer");
    let policy = tokenizer.text_policy();

    assert_eq!(
        policy.normalization,
        sakura_core::UnicodeNormalization::None
    );
    assert_eq!(
        policy.pre_tokenization,
        sakura_core::PreTokenization::WholeInput
    );
    assert_eq!(
        policy.special_tokens,
        sakura_core::SpecialTokenPolicy::Disabled
    );
    assert_ne!(
        tokenizer.encode("ي").expect("Arabic Yeh"),
        tokenizer.encode("ی").expect("Persian Yeh")
    );
    assert_ne!(
        tokenizer.encode("ك").expect("Arabic Kaf"),
        tokenizer.encode("ک").expect("Persian Kaf")
    );
    assert_ne!(
        tokenizer.encode("می‌روم").expect("ZWNJ"),
        tokenizer.encode("می روم").expect("space")
    );
    let control_like_text = "<|sakura:system|>";
    assert_eq!(
        tokenizer
            .decode(
                &tokenizer
                    .encode(control_like_text)
                    .expect("encode plain text")
            )
            .expect("decode plain text"),
        control_like_text
    );

    for input in [
        "ي ك",         // Arabic Yeh/Kaf are not silently mapped to Persian forms.
        "ی ک",         // Persian Yeh/Kaf remain distinct.
        "می‌روم",       // ZWNJ is preserved.
        "می روم",      // Space remains distinct from ZWNJ.
        "سلامَ",         // Combining/Arabic diacritics are preserved.
        "Hello WORLD", // Case is preserved.
        "ＡＢＣ",      // Compatibility characters are not folded.
    ] {
        let encoded = tokenizer.encode(input).expect("encode exact input");
        assert_eq!(
            tokenizer.decode(&encoded).expect("decode exact input"),
            input
        );
    }
}

#[test]
fn text_policy_is_bound_into_artifact_and_vocabulary_fingerprint() {
    let tokenizer =
        ByteBpeTokenizer::train(&["سلام دنیا", "hello world"], &config()).expect("train tokenizer");
    let artifact = tokenizer.to_artifact_bytes().expect("serialize");
    let loaded = ByteBpeTokenizer::from_artifact_bytes(&artifact).expect("reload");

    assert_eq!(loaded.text_policy(), tokenizer.text_policy());
    assert_eq!(loaded.descriptor(), tokenizer.descriptor());
}

#[test]
fn vocabulary_artifact_rejects_unsupported_text_policy() {
    let tokenizer = ByteBpeTokenizer::train(&["hello world"], &config()).expect("train");
    let artifact = tokenizer.to_artifact_bytes().expect("serialize");
    let modified = String::from_utf8(artifact)
        .expect("JSON artifact")
        .replace("\"normalization\":\"none\"", "\"normalization\":\"nfc\"");

    assert!(modified.contains(r#""normalization":"nfc""#));
    assert!(matches!(
        ByteBpeTokenizer::from_artifact_bytes(modified.as_bytes()),
        Err(TokenizerError::InvalidArtifact)
    ));
}
