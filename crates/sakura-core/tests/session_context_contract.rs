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
        tokenizer_id: "test.session-byte".into(),
        tokenizer_version: "1.0.0".into(),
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
