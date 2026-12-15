//! Bounded, in-memory working context for one Sakura session.
//!
//! Turns remain structured and retain their original text. This module does
//! not invent role tokens or a chat template; callers must choose an explicit
//! formatter before flattening tokenized turns for a model.

use crate::{TokenizerBackend, TokenizerError, TokenizerRunner};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TurnRole {
    System,
    User,
    Assistant,
    Tool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionTurn {
    pub sequence: u64,
    pub role: TurnRole,
    pub content: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TokenizedTurn {
    pub sequence: u64,
    pub role: TurnRole,
    pub token_ids: Vec<u32>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TokenizedSessionContext {
    pub session_id: String,
    pub turns: Vec<TokenizedTurn>,
    pub total_tokens: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SessionContextError {
    InvalidSessionId,
    InvalidLimits,
    EmptyContent,
    TurnTooLarge { limit: usize, actual: usize },
    SequenceExhausted,
    ZeroTokenBudget,
    TokenBudgetExceedsTokenizerContext { limit: usize, actual: usize },
    NewestTurnExceedsBudget { actual: usize, budget: usize },
    Tokenizer(TokenizerError),
}

impl SessionContextError {
    #[must_use]
    pub const fn code(&self) -> &'static str {
        match self {
            Self::InvalidSessionId => "session_context.invalid_session_id",
            Self::InvalidLimits => "session_context.invalid_limits",
            Self::EmptyContent => "session_context.empty_content",
            Self::TurnTooLarge { .. } => "session_context.turn_too_large",
            Self::SequenceExhausted => "session_context.sequence_exhausted",
            Self::ZeroTokenBudget => "session_context.zero_token_budget",
            Self::TokenBudgetExceedsTokenizerContext { .. } => {
                "session_context.token_budget_exceeds_tokenizer_context"
            }
            Self::NewestTurnExceedsBudget { .. } => "session_context.newest_turn_exceeds_budget",
            Self::Tokenizer(error) => error.code(),
        }
    }
}

impl std::fmt::Display for SessionContextError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(self.code())
    }
}

impl std::error::Error for SessionContextError {}

/// One session's bounded, volatile working history.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionContext {
    session_id: String,
    turns: Vec<SessionTurn>,
    next_sequence: u64,
    max_turns: usize,
    max_total_content_bytes: usize,
    total_content_bytes: usize,
}

impl SessionContext {
    pub fn new(
        session_id: impl Into<String>,
        max_turns: usize,
        max_total_content_bytes: usize,
    ) -> Result<Self, SessionContextError> {
        let session_id = session_id.into();
        if session_id.trim().is_empty() || session_id.len() > 128 {
            return Err(SessionContextError::InvalidSessionId);
        }
        if max_turns == 0 || max_total_content_bytes == 0 {
            return Err(SessionContextError::InvalidLimits);
        }

        Ok(Self {
            session_id,
            turns: Vec::new(),
            next_sequence: 1,
            max_turns,
            max_total_content_bytes,
            total_content_bytes: 0,
        })
    }

    #[must_use]
    pub fn session_id(&self) -> &str {
        &self.session_id
    }

    #[must_use]
    pub fn turns(&self) -> &[SessionTurn] {
        &self.turns
    }

    #[must_use]
    pub const fn total_content_bytes(&self) -> usize {
        self.total_content_bytes
    }

    /// Append a turn, evicting the oldest complete turns when retention limits
    /// would otherwise be exceeded. Sequence numbers are never reused.
    pub fn append(
        &mut self,
        role: TurnRole,
        content: impl Into<String>,
    ) -> Result<u64, SessionContextError> {
        let content = content.into();
        if content.trim().is_empty() {
            return Err(SessionContextError::EmptyContent);
        }
        let content_bytes = content.len();
        if content_bytes > self.max_total_content_bytes {
            return Err(SessionContextError::TurnTooLarge {
                limit: self.max_total_content_bytes,
                actual: content_bytes,
            });
        }

        let next_sequence = self
            .next_sequence
            .checked_add(1)
            .ok_or(SessionContextError::SequenceExhausted)?;
        let sequence = self.next_sequence;

        while self.turns.len() >= self.max_turns
            || self.total_content_bytes > self.max_total_content_bytes - content_bytes
        {
            if self.turns.is_empty() {
                return Err(SessionContextError::TurnTooLarge {
                    limit: self.max_total_content_bytes,
                    actual: content_bytes,
                });
            }
            let evicted = self.turns.remove(0);
            self.total_content_bytes -= evicted.content.len();
        }

        self.turns.push(SessionTurn {
            sequence,
            role,
            content,
        });
        self.total_content_bytes += content_bytes;
        self.next_sequence = next_sequence;
        Ok(sequence)
    }

    /// Clear volatile history without resetting the monotonic sequence counter.
    pub fn clear(&mut self) {
        self.turns.clear();
        self.total_content_bytes = 0;
    }

    /// Tokenize the newest complete turns that fit within the requested budget.
    ///
    /// The returned turns remain separate. No role markers, separators, or
    /// implicit prompt template are inserted.
    pub fn tokenize_recent<B: TokenizerBackend>(
        &self,
        tokenizer: &TokenizerRunner<B>,
        max_tokens: usize,
    ) -> Result<TokenizedSessionContext, SessionContextError> {
        if max_tokens == 0 {
            return Err(SessionContextError::ZeroTokenBudget);
        }
        let tokenizer_limit = tokenizer.descriptor().max_context_tokens;
        if max_tokens > tokenizer_limit {
            return Err(SessionContextError::TokenBudgetExceedsTokenizerContext {
                limit: tokenizer_limit,
                actual: max_tokens,
            });
        }

        let mut selected = Vec::new();
        let mut total_tokens = 0_usize;

        for turn in self.turns.iter().rev() {
            let token_ids = match tokenizer.encode(&turn.content) {
                Ok(token_ids) => token_ids,
                Err(
                    TokenizerError::ContextTooLong { .. } | TokenizerError::InputTooLarge { .. },
                ) if !selected.is_empty() => break,
                Err(error) => return Err(SessionContextError::Tokenizer(error)),
            };

            let remaining = max_tokens - total_tokens;
            if token_ids.len() > remaining {
                if selected.is_empty() {
                    return Err(SessionContextError::NewestTurnExceedsBudget {
                        actual: token_ids.len(),
                        budget: max_tokens,
                    });
                }
                break;
            }

            total_tokens += token_ids.len();
            selected.push(TokenizedTurn {
                sequence: turn.sequence,
                role: turn.role,
                token_ids,
            });
        }

        selected.reverse();
        Ok(TokenizedSessionContext {
            session_id: self.session_id.clone(),
            turns: selected,
            total_tokens,
        })
    }
}
