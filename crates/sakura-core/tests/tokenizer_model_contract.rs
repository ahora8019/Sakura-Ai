use sakura_core::{
    ModelTokenContract, TokenizerBackend, TokenizerBinding, TokenizerDescriptor, TokenizerError,
    TokenizerRunner,
};

struct ByteTokenizer {
    descriptor: TokenizerDescriptor,
}

impl TokenizerBackend for ByteTokenizer {
    fn descriptor(&self) -> TokenizerDescriptor {
        self.descriptor.clone()
    }

    fn encode(&self, text: &str) -> Result<Vec<u32>, TokenizerError> {
        Ok(text
            .as_bytes()
            .iter()
            .map(|byte| u32::from(*byte))
            .collect())
    }

    fn decode(&self, token_ids: &[u32]) -> Result<String, TokenizerError> {
        let bytes = token_ids
            .iter()
            .map(|id| {
                u8::try_from(*id).map_err(|_| TokenizerError::InvalidTokenId { token_id: *id })
            })
            .collect::<Result<Vec<_>, _>>()?;
        String::from_utf8(bytes).map_err(|_| TokenizerError::InvalidEncodedText)
    }
}

fn binding() -> TokenizerBinding {
    TokenizerBinding::new("test.byte", "1.0", "sha256:byte-vocabulary")
}

fn tokenizer_descriptor() -> TokenizerDescriptor {
    TokenizerDescriptor::new("test.byte", "1.0", 256, 64, 64, 64, binding())
}

fn model_contract() -> ModelTokenContract {
    ModelTokenContract::new(256, 64, binding())
}

fn tokenizer() -> TokenizerRunner<ByteTokenizer> {
    TokenizerRunner::new(
        ByteTokenizer {
            descriptor: tokenizer_descriptor(),
        },
        &model_contract(),
    )
    .expect("matching tokenizer and model")
}

#[test]
fn matching_contract_round_trips_utf8_text() {
    let tokenizer = tokenizer();
    let input = "Sakura 🌸";
    let ids = tokenizer.encode(input).expect("encode");
    assert_eq!(tokenizer.decode(&ids).expect("decode"), input);
}

#[test]
fn contract_rejects_vocabulary_or_context_mismatch() {
    let backend = ByteTokenizer {
        descriptor: tokenizer_descriptor(),
    };
    let wrong_vocab = ModelTokenContract::new(128, 64, binding());
    assert_eq!(
        TokenizerRunner::new(backend, &wrong_vocab).err(),
        Some(TokenizerError::VocabularyMismatch)
    );

    let backend = ByteTokenizer {
        descriptor: tokenizer_descriptor(),
    };
    let short_context = ModelTokenContract::new(256, 32, binding());
    assert_eq!(
        TokenizerRunner::new(backend, &short_context).err(),
        Some(TokenizerError::ContextMismatch {
            tokenizer_limit: 64,
            model_limit: 32,
        })
    );
}

#[test]
fn contract_rejects_missing_or_different_tokenizer_identity() {
    let backend = ByteTokenizer {
        descriptor: tokenizer_descriptor(),
    };
    let other = TokenizerBinding::new("test.other", "2.0", "sha256:other");
    let model = ModelTokenContract::new(256, 64, other);
    assert_eq!(
        TokenizerRunner::new(backend, &model).err(),
        Some(TokenizerError::BindingMismatch)
    );
}

#[test]
fn encode_and_decode_enforce_declared_resource_limits() {
    let mut descriptor = tokenizer_descriptor();
    descriptor.max_input_bytes = 4;
    descriptor.max_output_bytes = 3;
    descriptor.max_tokens = 4;
    let runner = TokenizerRunner::new(ByteTokenizer { descriptor }, &model_contract())
        .expect("matching contract");

    assert_eq!(
        runner.encode("hello"),
        Err(TokenizerError::InputTooLarge {
            limit: 4,
            actual: 5,
        })
    );
    assert_eq!(
        runner.decode(&[65, 66, 67, 68, 69]),
        Err(TokenizerError::TokenLimitExceeded {
            limit: 4,
            actual: 5,
        })
    );
    assert_eq!(
        runner.decode(&[65, 66, 67, 68]),
        Err(TokenizerError::OutputTooLarge {
            limit: 3,
            actual: 4,
        })
    );
}

#[test]
fn runner_rejects_out_of_vocabulary_ids_and_invalid_utf8() {
    let runner = tokenizer();
    assert_eq!(
        runner.decode(&[256]),
        Err(TokenizerError::TokenOutOfVocabulary { token_id: 256 })
    );
    assert_eq!(
        runner.decode(&[0xff]),
        Err(TokenizerError::InvalidEncodedText)
    );
}
