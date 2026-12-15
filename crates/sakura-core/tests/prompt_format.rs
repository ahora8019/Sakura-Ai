use sakura_core::{
    sha256_hex, FormattedPrompt, PromptFormatError, PromptTemplate, RoleMarkers, SessionContext,
    TokenizedSessionContext, TokenizedTurn, TokenizerBackend, TokenizerDescriptor,
    TokenizerManifest, TokenizerRunner, TurnRole,
};

#[derive(Debug)]
struct ByteTokenizer {
    artifact: Vec<u8>,
}

impl TokenizerBackend for ByteTokenizer {
    fn descriptor(&self) -> TokenizerDescriptor {
        TokenizerDescriptor {
            id: "test.prompt-byte".into(),
            version: "1.0.0".into(),
            format_version: 1,
            vocabulary_size: 256,
            preprocessing_profile: "utf8-bytes-exact-v1".into(),
            max_input_bytes: 128,
            max_context_tokens: 64,
            max_decode_bytes: 128,
        }
    }

    fn artifact_bytes(&self) -> &[u8] {
        &self.artifact
    }

    fn encode(&self, text: &str) -> Result<Vec<u32>, String> {
        Ok(text
            .as_bytes()
            .iter()
            .map(|byte| u32::from(*byte))
            .collect())
    }

    fn decode(&self, ids: &[u32]) -> Result<String, String> {
        let bytes = ids
            .iter()
            .map(|id| u8::try_from(*id).map_err(|_| "invalid byte token".to_owned()))
            .collect::<Result<Vec<_>, _>>()?;
        String::from_utf8(bytes).map_err(|_| "invalid UTF-8".to_owned())
    }
}

fn tokenizer() -> TokenizerRunner<ByteTokenizer> {
    let artifact = b"prompt-format-test-v1".to_vec();
    let manifest = TokenizerManifest {
        artifact_format_version: 1,
        artifact_sha256: sha256_hex(&artifact),
        vocabulary_size: 256,
        preprocessing_profile: "utf8-bytes-exact-v1".into(),
        max_input_bytes: 128,
        max_context_tokens: 64,
        max_decode_bytes: 128,
    };
    TokenizerRunner::new(ByteTokenizer { artifact }, manifest).unwrap()
}

fn template() -> PromptTemplate {
    PromptTemplate::new(RoleMarkers::new("<S>", "<U>", "<A>", "<T>"), "|", "<A>").unwrap()
}

#[test]
fn formats_all_roles_in_order_and_adds_generation_prefix() {
    let mut session = SessionContext::new("prompt-session", 8, 1024).unwrap();
    session.append(TurnRole::System, "rules").unwrap();
    session.append(TurnRole::User, "question").unwrap();
    session.append(TurnRole::Tool, "result").unwrap();
    session.append(TurnRole::Assistant, "answer").unwrap();
    let context = session.tokenize_recent(&tokenizer(), 48).unwrap();

    let formatted = template().format(&context, &tokenizer(), 64).unwrap();
    let decoded = tokenizer().decode(&formatted.token_ids).unwrap();

    assert_eq!(formatted.session_id, "prompt-session");
    assert_eq!(formatted.source_sequences, vec![1, 2, 3, 4]);
    assert_eq!(decoded, "<S>rules|<U>question|<T>result|<A>answer|<A>");
}

#[test]
fn rejects_empty_role_markers_or_generation_prefix() {
    assert_eq!(
        PromptTemplate::new(RoleMarkers::new("", "<U>", "<A>", "<T>"), "|", "<A>").unwrap_err(),
        PromptFormatError::InvalidTemplate
    );
    assert_eq!(
        PromptTemplate::new(RoleMarkers::new("<S>", "<U>", "<A>", "<T>"), "|", "").unwrap_err(),
        PromptFormatError::InvalidTemplate
    );
}

#[test]
fn rejects_formatted_prompt_that_exceeds_model_token_budget() {
    let mut session = SessionContext::new("prompt-session", 8, 1024).unwrap();
    session.append(TurnRole::User, "question").unwrap();
    let context = session.tokenize_recent(&tokenizer(), 16).unwrap();

    assert_eq!(
        template().format(&context, &tokenizer(), 16).unwrap_err(),
        PromptFormatError::PromptTooLong {
            limit: 16,
            actual: 17
        }
    );
}

#[test]
fn rejects_zero_or_over_context_budget() {
    let context = SessionContext::new("prompt-session", 8, 1024)
        .unwrap()
        .tokenize_recent(&tokenizer(), 8)
        .unwrap();
    assert_eq!(
        template().format(&context, &tokenizer(), 0).unwrap_err(),
        PromptFormatError::ZeroTokenBudget
    );
    assert_eq!(
        template().format(&context, &tokenizer(), 65).unwrap_err(),
        PromptFormatError::BudgetExceedsContext {
            limit: 64,
            actual: 65
        }
    );
}

#[test]
fn keeps_session_context_empty_if_there_are_no_turns_but_formats_generation_prefix() {
    let context = SessionContext::new("prompt-session", 8, 1024)
        .unwrap()
        .tokenize_recent(&tokenizer(), 8)
        .unwrap();
    let formatted = template().format(&context, &tokenizer(), 8).unwrap();
    assert_eq!(
        formatted.token_ids,
        vec![b'<', b'A', b'>']
            .into_iter()
            .map(u32::from)
            .collect::<Vec<_>>()
    );
    assert!(formatted.source_sequences.is_empty());
}


#[test]
fn rejects_non_monotonic_turn_sequences_and_inconsistent_token_counts() {
    let mut session = SessionContext::new("prompt-session", 8, 1024).unwrap();
    session.append(TurnRole::User, "first").unwrap();
    session.append(TurnRole::Assistant, "second").unwrap();
    let valid = session.tokenize_recent(&tokenizer(), 32).unwrap();

    let mut wrong_count = valid.clone();
    wrong_count.total_tokens += 1;
    assert_eq!(
        template()
            .format(&wrong_count, &tokenizer(), 64)
            .unwrap_err(),
        PromptFormatError::TokenCountMismatch {
            declared: valid.total_tokens + 1,
            actual: valid.total_tokens,
        }
    );

    let mut wrong_order = valid;
    wrong_order.turns.swap(0, 1);
    assert_eq!(
        template()
            .format(&wrong_order, &tokenizer(), 64)
            .unwrap_err(),
        PromptFormatError::NonMonotonicTurnSequence
    );
}
