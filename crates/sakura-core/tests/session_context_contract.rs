use sakura_core::{
    session_context::{SessionContext, SessionContextError, TurnRole},
    sha256_hex, TokenizerBackend, TokenizerDescriptor, TokenizerManifest, TokenizerRunner,
};

#[derive(Debug)]
struct ByteTokenizer {
    artifact: Vec<u8>,
}

impl TokenizerBackend for ByteTokenizer {
    fn descriptor(&self) -> TokenizerDescriptor {
        TokenizerDescriptor {
            id: "test.session-byte".into(),
            version: "1.0.0".into(),
            format_version: 1,
            vocabulary_size: 256,
            preprocessing_profile: "utf8-bytes-exact-v1".into(),
            max_input_bytes: 128,
            max_context_tokens: 16,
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
    let artifact = b"session-context-test-v1".to_vec();
    let manifest = TokenizerManifest {
        artifact_format_version: 1,
        artifact_sha256: sha256_hex(&artifact),
        vocabulary_size: 256,
        preprocessing_profile: "utf8-bytes-exact-v1".into(),
        max_input_bytes: 128,
        max_context_tokens: 16,
        max_decode_bytes: 128,
    };
    TokenizerRunner::new(ByteTokenizer { artifact }, manifest).unwrap()
}

#[test]
fn rejects_empty_session_ids_and_zero_limits() {
    assert_eq!(
        SessionContext::new(" ", 4, 128).unwrap_err(),
        SessionContextError::InvalidSessionId
    );
    assert_eq!(
        SessionContext::new("session-a", 0, 128).unwrap_err(),
        SessionContextError::InvalidLimits
    );
    assert_eq!(
        SessionContext::new("session-a", 4, 0).unwrap_err(),
        SessionContextError::InvalidLimits
    );
}

#[test]
fn appends_ordered_turns_without_normalizing_content() {
    let mut context = SessionContext::new("session-a", 8, 1024).unwrap();
    let first = context.append(TurnRole::User, "سلام é").unwrap();
    let second = context.append(TurnRole::Assistant, "سلام!").unwrap();

    assert_eq!((first, second), (1, 2));
    assert_eq!(context.turns().len(), 2);
    assert_eq!(context.turns()[0].content, "سلام é");
    assert_eq!(context.turns()[0].role, TurnRole::User);
    assert_eq!(context.turns()[1].sequence, 2);
}

#[test]
fn evicts_oldest_turns_to_respect_turn_and_byte_limits() {
    let mut context = SessionContext::new("session-a", 2, 8).unwrap();
    context.append(TurnRole::User, "one").unwrap();
    context.append(TurnRole::Assistant, "two").unwrap();
    context.append(TurnRole::User, "three").unwrap();

    assert_eq!(context.turns().len(), 2);
    assert_eq!(context.turns()[0].content, "two");
    assert_eq!(context.turns()[1].content, "three");
    assert!(context.total_content_bytes() <= 8);
}

#[test]
fn rejects_a_turn_larger_than_the_entire_session_byte_budget() {
    let mut context = SessionContext::new("session-a", 4, 4).unwrap();
    assert_eq!(
        context.append(TurnRole::User, "12345").unwrap_err(),
        SessionContextError::TurnTooLarge {
            limit: 4,
            actual: 5
        }
    );
    assert!(context.turns().is_empty());
}

#[test]
fn sessions_are_isolated_and_clear_does_not_reuse_sequence_numbers() {
    let mut first = SessionContext::new("session-a", 4, 128).unwrap();
    let second = SessionContext::new("session-b", 4, 128).unwrap();
    first.append(TurnRole::User, "private to a").unwrap();
    first.clear();

    assert!(first.turns().is_empty());
    assert!(second.turns().is_empty());
    assert_eq!(first.append(TurnRole::User, "next").unwrap(), 2);
    assert_eq!(first.session_id(), "session-a");
    assert_eq!(second.session_id(), "session-b");
}

#[test]
fn tokenized_context_keeps_newest_complete_turns_within_budget() {
    let mut context = SessionContext::new("session-a", 8, 1024).unwrap();
    context.append(TurnRole::User, "abc").unwrap();
    context.append(TurnRole::Assistant, "de").unwrap();

    let window = context.tokenize_recent(&tokenizer(), 3).unwrap();

    assert_eq!(window.session_id, "session-a");
    assert_eq!(window.total_tokens, 2);
    assert_eq!(window.turns.len(), 1);
    assert_eq!(window.turns[0].sequence, 2);
    assert_eq!(window.turns[0].role, TurnRole::Assistant);
    assert_eq!(window.turns[0].token_ids, vec![b'd' as u32, b'e' as u32]);
}

#[test]
fn rejects_a_newest_turn_that_cannot_fit_the_requested_token_budget() {
    let mut context = SessionContext::new("session-a", 8, 1024).unwrap();
    context.append(TurnRole::User, "newest").unwrap();

    assert_eq!(
        context.tokenize_recent(&tokenizer(), 2).unwrap_err(),
        SessionContextError::NewestTurnExceedsBudget {
            actual: 6,
            budget: 2
        }
    );
}

#[test]
fn rejects_token_budgets_larger_than_the_tokenizer_context() {
    let context = SessionContext::new("session-a", 8, 1024).unwrap();
    assert_eq!(
        context.tokenize_recent(&tokenizer(), 17).unwrap_err(),
        SessionContextError::TokenBudgetExceedsTokenizerContext {
            limit: 16,
            actual: 17
        }
    );
}

#[test]
fn tokenized_context_rejects_zero_budget() {
    let context = SessionContext::new("session-a", 8, 1024).unwrap();
    assert_eq!(
        context.tokenize_recent(&tokenizer(), 0).unwrap_err(),
        SessionContextError::ZeroTokenBudget
    );
}

#[test]
fn rejects_session_ids_longer_than_the_cross_component_identity_limit() {
    let long_session_id = "s".repeat(129);
    assert_eq!(
        SessionContext::new(long_session_id, 4, 128).unwrap_err(),
        SessionContextError::InvalidSessionId
    );
}


fn prompt_format() -> sakura_core::prompt_format::PromptFormat {
    use sakura_core::prompt_format::{PromptFormat, RoleTokenMarkers};

    PromptFormat::new(
        RoleTokenMarkers::new(vec![240], vec![241]),
        RoleTokenMarkers::new(vec![242], vec![243]),
        RoleTokenMarkers::new(vec![244], vec![245]),
        RoleTokenMarkers::new(vec![246], vec![247]),
        vec![248],
    )
}

fn tokenized_prompt_context() -> sakura_core::TokenizedSessionContext {
    use sakura_core::{TokenizedSessionContext, TokenizedTurn};

    TokenizedSessionContext {
        session_id: "prompt-session".into(),
        turns: vec![
            TokenizedTurn {
                sequence: 1,
                role: TurnRole::User,
                token_ids: vec![1, 2],
            },
            TokenizedTurn {
                sequence: 2,
                role: TurnRole::Assistant,
                token_ids: vec![3],
            },
        ],
        total_tokens: 3,
    }
}

#[test]
fn explicit_prompt_format_preserves_roles_and_turn_order() {
    use sakura_core::prompt_format::PromptFormatter;

    let tokenizer = tokenizer();
    let formatter =
        PromptFormatter::new(tokenizer.descriptor(), prompt_format()).unwrap();
    let formatted = formatter.format(&tokenized_prompt_context()).unwrap();

    assert_eq!(
        formatted.token_ids,
        vec![242, 1, 2, 243, 248, 244, 3, 245]
    );
    assert_eq!(formatted.session_id, "prompt-session");
    assert_eq!(formatted.content_token_count, 3);
    assert_eq!(formatted.formatting_token_count, 5);
    assert_eq!(formatted.turn_count, 2);
    assert_eq!((formatted.first_sequence, formatted.last_sequence), (1, 2));
}

#[test]
fn prompt_format_requires_every_role_marker_and_rejects_out_of_vocabulary_ids() {
    use sakura_core::prompt_format::{
        PromptFormat, PromptFormatError, PromptFormatter, RoleTokenMarkers,
    };

    let tokenizer = tokenizer();
    let missing_role = PromptFormat::new(
        RoleTokenMarkers::new(vec![240], vec![]),
        RoleTokenMarkers::new(vec![242], vec![]),
        RoleTokenMarkers::new(vec![244], vec![]),
        RoleTokenMarkers::new(vec![], vec![]),
        vec![],
    );
    assert_eq!(
        PromptFormatter::new(tokenizer.descriptor(), missing_role).unwrap_err(),
        PromptFormatError::MissingRolePrefix {
            role: TurnRole::Tool
        }
    );

    let invalid_token = PromptFormat::new(
        RoleTokenMarkers::new(vec![256], vec![]),
        RoleTokenMarkers::new(vec![242], vec![]),
        RoleTokenMarkers::new(vec![244], vec![]),
        RoleTokenMarkers::new(vec![246], vec![]),
        vec![],
    );
    assert_eq!(
        PromptFormatter::new(tokenizer.descriptor(), invalid_token).unwrap_err(),
        PromptFormatError::TokenOutOfVocabulary { token_id: 256 }
    );
}

#[test]
fn prompt_formatter_rejects_oversized_context_and_untrusted_context_metadata() {
    use sakura_core::prompt_format::{PromptFormatError, PromptFormatter};

    let mut descriptor = tokenizer().descriptor().clone();
    descriptor.max_context_tokens = 6;
    let formatter = PromptFormatter::new(&descriptor, prompt_format()).unwrap();
    assert_eq!(
        formatter.format(&tokenized_prompt_context()).unwrap_err(),
        PromptFormatError::ContextTooLong {
            limit: 6,
            actual: 7
        }
    );

    let formatter =
        PromptFormatter::new(tokenizer().descriptor(), prompt_format()).unwrap();
    let mut bad_count = tokenized_prompt_context();
    bad_count.total_tokens = 2;
    assert_eq!(
        formatter.format(&bad_count).unwrap_err(),
        PromptFormatError::TokenCountMismatch {
            declared: 2,
            actual: 3
        }
    );

    let mut bad_sequence = tokenized_prompt_context();
    bad_sequence.turns[1].sequence = 1;
    assert_eq!(
        formatter.format(&bad_sequence).unwrap_err(),
        PromptFormatError::NonMonotonicTurnSequence
    );

    let mut bad_token = tokenized_prompt_context();
    bad_token.turns[0].token_ids[0] = 256;
    assert_eq!(
        formatter.format(&bad_token).unwrap_err(),
        PromptFormatError::TokenOutOfVocabulary { token_id: 256 }
    );
}
