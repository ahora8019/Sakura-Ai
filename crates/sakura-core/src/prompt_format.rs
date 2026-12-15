//! Explicit role-aware prompt assembly for model-specific chat templates.
use crate::{TokenizedSessionContext, TokenizerBackend, TokenizerError, TokenizerRunner, TurnRole};

/// Literal tokenizable marker used to distinguish one conversation role.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RoleMarkers {
    pub system: String,
    pub user: String,
    pub assistant: String,
    pub tool: String,
}

impl RoleMarkers {
    #[must_use]
    pub fn new(
        system: impl Into<String>,
        user: impl Into<String>,
        assistant: impl Into<String>,
        tool: impl Into<String>,
    ) -> Self {
        Self {
            system: system.into(),
            user: user.into(),
            assistant: assistant.into(),
            tool: tool.into(),
        }
    }

    fn for_role(&self, role: TurnRole) -> &str {
        match role {
            TurnRole::System => &self.system,
            TurnRole::User => &self.user,
            TurnRole::Assistant => &self.assistant,
            TurnRole::Tool => &self.tool,
        }
    }

    fn is_valid(&self) -> bool {
        !self.system.is_empty()
            && !self.user.is_empty()
            && !self.assistant.is_empty()
            && !self.tool.is_empty()
    }
}

/// A deliberately explicit chat template. It does not infer a model's format.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PromptTemplate {
    role_markers: RoleMarkers,
    turn_separator: String,
    assistant_prefix: String,
}

impl PromptTemplate {
    pub fn new(
        role_markers: RoleMarkers,
        turn_separator: impl Into<String>,
        assistant_prefix: impl Into<String>,
    ) -> Result<Self, PromptFormatError> {
        let turn_separator = turn_separator.into();
        let assistant_prefix = assistant_prefix.into();
        if !role_markers.is_valid() || assistant_prefix.is_empty() {
            return Err(PromptFormatError::InvalidTemplate);
        }
        Ok(Self {
            role_markers,
            turn_separator,
            assistant_prefix,
        })
    }

    /// Assemble role markers, already-tokenized turn bodies, and the generation
    /// prefix. Marker strings are tokenized with the same verified tokenizer.
    pub fn format<B: TokenizerBackend>(
        &self,
        context: &TokenizedSessionContext,
        tokenizer: &TokenizerRunner<B>,
        max_prompt_tokens: usize,
    ) -> Result<FormattedPrompt, PromptFormatError> {
        if max_prompt_tokens == 0 {
            return Err(PromptFormatError::ZeroTokenBudget);
        }
        let context_limit = tokenizer.descriptor().max_context_tokens;
        if max_prompt_tokens > context_limit {
            return Err(PromptFormatError::BudgetExceedsContext {
                limit: context_limit,
                actual: max_prompt_tokens,
            });
        }

        let separator = tokenizer.encode(&self.turn_separator)?;
        let assistant_prefix = tokenizer.encode(&self.assistant_prefix)?;
        let mut token_ids = Vec::new();
        let mut source_sequences = Vec::with_capacity(context.turns.len());
        let mut actual_content_tokens = 0_usize;
        let mut previous_sequence = None;

        for turn in &context.turns {
            if previous_sequence.is_some_and(|previous| turn.sequence <= previous) {
                return Err(PromptFormatError::NonMonotonicTurnSequence);
            }
            previous_sequence = Some(turn.sequence);
            actual_content_tokens = actual_content_tokens
                .checked_add(turn.token_ids.len())
                .ok_or(PromptFormatError::TokenCountOverflow)?;
            let marker = tokenizer.encode(self.role_markers.for_role(turn.role))?;
            append_bounded(&mut token_ids, &marker, max_prompt_tokens)?;
            append_bounded(&mut token_ids, &turn.token_ids, max_prompt_tokens)?;
            append_bounded(&mut token_ids, &separator, max_prompt_tokens)?;
            source_sequences.push(turn.sequence);
        }

        if actual_content_tokens != context.total_tokens {
            return Err(PromptFormatError::TokenCountMismatch {
                declared: context.total_tokens,
                actual: actual_content_tokens,
            });
        }
        append_bounded(&mut token_ids, &assistant_prefix, max_prompt_tokens)?;

        Ok(FormattedPrompt {
            session_id: context.session_id.clone(),
            source_sequences,
            token_ids,
        })
    }
}

fn append_bounded(
    target: &mut Vec<u32>,
    part: &[u32],
    limit: usize,
) -> Result<(), PromptFormatError> {
    let actual = target
        .len()
        .checked_add(part.len())
        .ok_or(PromptFormatError::PromptTooLong {
            limit,
            actual: usize::MAX,
        })?;
    if actual > limit {
        return Err(PromptFormatError::PromptTooLong { limit, actual });
    }
    target.extend_from_slice(part);
    Ok(())
}

/// Fully assembled model input, with source turn identities retained for audit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FormattedPrompt {
    pub session_id: String,
    pub source_sequences: Vec<u64>,
    pub token_ids: Vec<u32>,
}

/// Failures detected while validating or applying a prompt template.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PromptFormatError {
    InvalidTemplate,
    ZeroTokenBudget,
    BudgetExceedsContext { limit: usize, actual: usize },
    PromptTooLong { limit: usize, actual: usize },
    NonMonotonicTurnSequence,
    TokenCountMismatch { declared: usize, actual: usize },
    TokenCountOverflow,
    Tokenizer(TokenizerError),
}

impl PromptFormatError {
    #[must_use]
    pub const fn code(&self) -> &'static str {
        match self {
            Self::InvalidTemplate => "prompt_format.invalid_template",
            Self::ZeroTokenBudget => "prompt_format.zero_token_budget",
            Self::BudgetExceedsContext { .. } => "prompt_format.budget_exceeds_context",
            Self::PromptTooLong { .. } => "prompt_format.prompt_too_long",
            Self::NonMonotonicTurnSequence => "prompt_format.non_monotonic_turn_sequence",
            Self::TokenCountMismatch { .. } => "prompt_format.token_count_mismatch",
            Self::TokenCountOverflow => "prompt_format.token_count_overflow",
            Self::Tokenizer(error) => error.code(),
        }
    }
}

impl From<TokenizerError> for PromptFormatError {
    fn from(error: TokenizerError) -> Self {
        Self::Tokenizer(error)
    }
}

impl std::fmt::Display for PromptFormatError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(self.code())
    }
}

impl std::error::Error for PromptFormatError {}
