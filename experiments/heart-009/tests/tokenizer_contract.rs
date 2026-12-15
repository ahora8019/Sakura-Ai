use heart009_tokenizer::{
    BpeConfig, BpeTokenizer, TokenizerError, MAX_DECODE_BYTES, MAX_ENCODE_BYTES,
    MAX_TRAINING_CORPUS_BYTES,
};

fn config(max_vocab_size: usize) -> BpeConfig {
    BpeConfig {
        max_vocab_size,
        min_pair_frequency: 1,
    }
}

#[test]
fn multilingual_round_trip_preserves_unicode_exactly() {
    let corpus = [
        "سلام دنیا",
        "hello world",
        "می‌روم",
        "سلام hello 🌸",
        "ك ي ک ی",
    ];
    let tokenizer = BpeTokenizer::train(&corpus, config(320)).expect("train tokenizer");
    let samples = [
        "",
        "سلام دنیا",
        "hello world",
        "می‌روم",
        "سلام hello 🌸",
        "ك ي ک ی",
        "é",
        "line one\r\nline two\t!",
        "👩‍💻",
    ];

    for sample in samples {
        let ids = tokenizer.encode(sample).expect("encode");
        assert_eq!(tokenizer.decode(&ids).expect("decode"), sample);
    }
}

#[test]
fn training_is_deterministic_and_independent_of_corpus_order() {
    let a = ["سلام دنیا", "hello world", "می‌روم"];
    let b = ["می‌روم", "سلام دنیا", "hello world"];
    let first = BpeTokenizer::train(&a, config(300)).expect("first model");
    let second = BpeTokenizer::train(&a, config(300)).expect("second model");
    let reordered = BpeTokenizer::train(&b, config(300)).expect("reordered model");

    assert_eq!(first.to_bytes(), second.to_bytes());
    assert_eq!(first.to_bytes(), reordered.to_bytes());

    let synthetic = "abc123xyz ".repeat(512);
    let larger_first =
        BpeTokenizer::train(&[synthetic.as_str()], config(512)).expect("larger train");
    let larger_second =
        BpeTokenizer::train(&[synthetic.as_str()], config(512)).expect("repeat larger train");
    assert_eq!(larger_first.to_bytes(), larger_second.to_bytes());
}

#[test]
fn merge_ranks_are_applied_in_training_order() {
    let tokenizer = BpeTokenizer::train(&["abababab"], config(258)).expect("train");
    assert_eq!(tokenizer.vocab_size(), 258);
    assert_eq!(tokenizer.encode("ababab").expect("encode"), vec![257, 256]);
}

#[test]
fn empty_corpus_and_excessive_vocabulary_are_rejected() {
    assert!(BpeTokenizer::train(&[], config(256)).is_err());
    assert!(BpeTokenizer::train(&["text"], config(65_537)).is_err());
}

#[test]
fn vocabulary_respects_the_configured_limit_and_byte_floor() {
    let tokenizer = BpeTokenizer::train(&["abababab"], config(260)).expect("train");
    assert!((256..=260).contains(&tokenizer.vocab_size()));
}

#[test]
fn invalid_configuration_is_rejected() {
    assert!(BpeTokenizer::train(&["text"], config(255)).is_err());
    assert!(BpeTokenizer::train(
        &["text"],
        BpeConfig {
            max_vocab_size: 300,
            min_pair_frequency: 0,
        },
    )
    .is_err());
}

#[test]
fn serialization_is_deterministic_and_preserves_encoding() {
    let corpus = ["سلام دنیا", "hello world", "می‌روم"];
    let tokenizer = BpeTokenizer::train(&corpus, config(300)).expect("train");
    let bytes = tokenizer.to_bytes();
    let loaded = BpeTokenizer::from_bytes(&bytes).expect("load");
    assert_eq!(loaded.to_bytes(), bytes);

    for sample in corpus {
        assert_eq!(
            loaded.encode(sample).expect("loaded encode"),
            tokenizer.encode(sample).expect("original encode")
        );
    }
}

#[test]
fn malformed_model_data_is_rejected() {
    assert!(BpeTokenizer::from_bytes(&[]).is_err());
    let tokenizer = BpeTokenizer::train(&["hello hello"], config(270)).expect("train");
    let bytes = tokenizer.to_bytes();

    let mut bad_magic = bytes.clone();
    bad_magic[0] ^= 0xff;
    assert!(BpeTokenizer::from_bytes(&bad_magic).is_err());

    let mut unsupported_version = bytes.clone();
    unsupported_version[8] = 2;
    assert!(BpeTokenizer::from_bytes(&unsupported_version).is_err());

    let mut truncated = bytes.clone();
    truncated.pop();
    assert!(BpeTokenizer::from_bytes(&truncated).is_err());

    let mut future_reference = b"SKBPE001".to_vec();
    future_reference.extend_from_slice(&1u16.to_le_bytes());
    future_reference.extend_from_slice(&256u16.to_le_bytes());
    future_reference.extend_from_slice(&1u32.to_le_bytes());
    future_reference.extend_from_slice(&256u32.to_le_bytes());
    future_reference.extend_from_slice(&0u32.to_le_bytes());
    assert!(BpeTokenizer::from_bytes(&future_reference).is_err());

    let mut duplicate_pair = b"SKBPE001".to_vec();
    duplicate_pair.extend_from_slice(&1u16.to_le_bytes());
    duplicate_pair.extend_from_slice(&256u16.to_le_bytes());
    duplicate_pair.extend_from_slice(&2u32.to_le_bytes());
    duplicate_pair.extend_from_slice(&97u32.to_le_bytes());
    duplicate_pair.extend_from_slice(&98u32.to_le_bytes());
    duplicate_pair.extend_from_slice(&97u32.to_le_bytes());
    duplicate_pair.extend_from_slice(&98u32.to_le_bytes());
    assert!(BpeTokenizer::from_bytes(&duplicate_pair).is_err());
}

#[test]
fn unknown_ids_and_invalid_utf8_are_rejected() {
    let tokenizer = BpeTokenizer::train(&["hello"], config(256)).expect("train");
    assert!(tokenizer.decode(&[u32::MAX]).is_err());
    assert!(tokenizer.decode(&[0xc3]).is_err());
}

#[test]
fn priority_encoder_matches_the_rank_order_reference() {
    fn reference_encode(tokenizer: &BpeTokenizer, text: &str) -> Vec<u32> {
        let model = tokenizer.to_bytes();
        let (chunks, remainder) = model[16..].as_chunks::<8>();
        assert!(remainder.is_empty());
        let merges: Vec<(u32, u32)> = chunks
            .iter()
            .map(|chunk| {
                (
                    u32::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]),
                    u32::from_le_bytes([chunk[4], chunk[5], chunk[6], chunk[7]]),
                )
            })
            .collect();

        let mut ids: Vec<u32> = text
            .as_bytes()
            .iter()
            .map(|byte| u32::from(*byte))
            .collect();
        for (rank, pair) in merges.into_iter().enumerate() {
            let merged_id = 256 + u32::try_from(rank).expect("bounded merge rank");
            let mut next = Vec::with_capacity(ids.len());
            let mut index = 0;
            while index < ids.len() {
                if index + 1 < ids.len() && (ids[index], ids[index + 1]) == pair {
                    next.push(merged_id);
                    index += 2;
                } else {
                    next.push(ids[index]);
                    index += 1;
                }
            }
            ids = next;
        }
        ids
    }

    let alphabet = b"abcdefghijklmnopqrstuvwxyz0123456789";
    let mut state = 0x9e37_79b9_u64;
    let mut generated = String::with_capacity(8_192);
    for _ in 0..8_192 {
        state = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1);
        let index = usize::try_from(state % alphabet.len() as u64).expect("bounded alphabet index");
        generated.push(char::from(alphabet[index]));
    }

    let corpus = [generated.as_str()];
    let tokenizer = BpeTokenizer::train(
        &corpus,
        BpeConfig {
            max_vocab_size: 512,
            min_pair_frequency: 2,
        },
    )
    .expect("train");
    assert!(
        tokenizer.vocab_size() > 384,
        "exercise the priority-queue path"
    );
    let samples = [
        "",
        "a",
        "aaaaaaa",
        "ababab",
        "babababa",
        "abcabcabc",
        "سلام hello 🌸",
        "hello سلام hello",
        generated.as_str(),
    ];

    for sample in samples {
        assert_eq!(
            tokenizer.encode(sample).expect("optimized encode"),
            reference_encode(&tokenizer, sample),
            "encoding mismatch for {sample:?}"
        );
    }
}

#[test]
fn training_rejects_corpus_over_the_resource_limit() {
    let oversized = "x".repeat(MAX_TRAINING_CORPUS_BYTES + 1);
    assert_eq!(
        BpeTokenizer::train(&[oversized.as_str()], config(256)),
        Err(TokenizerError::TrainingCorpusTooLarge {
            limit: MAX_TRAINING_CORPUS_BYTES,
            actual: MAX_TRAINING_CORPUS_BYTES + 1,
        })
    );
}

#[test]
fn encode_rejects_text_over_the_resource_limit() {
    let tokenizer = BpeTokenizer::train(&["small fixture"], config(256)).expect("train");
    let oversized = "x".repeat(MAX_ENCODE_BYTES + 1);
    assert_eq!(
        tokenizer.encode(&oversized),
        Err(TokenizerError::InputTooLarge {
            limit: MAX_ENCODE_BYTES,
            actual: MAX_ENCODE_BYTES + 1,
        })
    );
}

#[test]
fn decode_rejects_output_over_the_resource_limit() {
    let tokenizer = BpeTokenizer::train(&["small fixture"], config(256)).expect("train");
    let ids = vec![u32::from(b'a'); MAX_DECODE_BYTES + 1];
    assert_eq!(
        tokenizer.decode(&ids),
        Err(TokenizerError::DecodedOutputTooLarge {
            limit: MAX_DECODE_BYTES,
            actual: MAX_DECODE_BYTES + 1,
        })
    );
}

#[test]
fn long_input_round_trips_without_panicking() {
    let tokenizer = BpeTokenizer::train(&["abc abc"], config(260)).expect("train");
    let sample = "سلام🙂abc ".repeat(20_000);
    let ids = tokenizer.encode(&sample).expect("encode long input");
    assert_eq!(tokenizer.decode(&ids).expect("decode long input"), sample);
}

fn serialized_doubling_model(chains: usize, levels: usize) -> Vec<u8> {
    let merge_count = chains * levels;
    let mut bytes = b"SKBPE001".to_vec();
    bytes.extend_from_slice(&1u16.to_le_bytes());
    bytes.extend_from_slice(&256u16.to_le_bytes());
    bytes.extend_from_slice(&(merge_count as u32).to_le_bytes());

    let mut next_id = 256u32;
    for root in 0..chains {
        let mut current_id = root as u32;
        for _ in 0..levels {
            bytes.extend_from_slice(&current_id.to_le_bytes());
            bytes.extend_from_slice(&current_id.to_le_bytes());
            current_id = next_id;
            next_id += 1;
        }
    }
    bytes
}

#[test]
fn loader_rejects_a_merge_that_exceeds_the_per_token_byte_limit() {
    // Twenty doublings produce exactly 1 MiB; the twenty-first exceeds the cap.
    let artifact = serialized_doubling_model(1, 21);
    assert_eq!(
        BpeTokenizer::from_bytes(&artifact),
        Err(TokenizerError::ModelTooLarge)
    );
}

#[test]
fn loader_rejects_artifacts_that_exceed_the_aggregate_token_byte_limit() {
    // Each chain stays within the 1 MiB token limit, but 32 valid chains
    // collectively exceed the 64 MiB aggregate vocabulary-byte budget.
    let artifact = serialized_doubling_model(32, 20);
    assert_eq!(
        BpeTokenizer::from_bytes(&artifact),
        Err(TokenizerError::ModelTooLarge)
    );
}

#[test]
fn loader_rejects_oversized_merge_counts_bad_base_sizes_and_trailing_bytes() {
    let mut oversized_count = b"SKBPE001".to_vec();
    oversized_count.extend_from_slice(&1u16.to_le_bytes());
    oversized_count.extend_from_slice(&256u16.to_le_bytes());
    oversized_count.extend_from_slice(&65_281u32.to_le_bytes());
    assert_eq!(
        BpeTokenizer::from_bytes(&oversized_count),
        Err(TokenizerError::ModelTooLarge)
    );

    let tokenizer = BpeTokenizer::train(&["artifact"], config(256)).expect("train");
    let valid = tokenizer.to_bytes();

    let mut bad_base_size = valid.clone();
    bad_base_size[10..12].copy_from_slice(&255u16.to_le_bytes());
    assert!(matches!(
        BpeTokenizer::from_bytes(&bad_base_size),
        Err(TokenizerError::InvalidModel(_))
    ));

    let mut trailing = valid;
    trailing.push(0);
    assert!(matches!(
        BpeTokenizer::from_bytes(&trailing),
        Err(TokenizerError::InvalidModel(_))
    ));
}
