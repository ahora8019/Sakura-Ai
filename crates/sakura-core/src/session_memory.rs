//! Bounded, ephemeral per-session working memory.
//!
//! This module intentionally does not persist data, perform semantic retrieval,
//! or construct a model prompt. Those require separate retention, consent, and
//! prompt-template decisions.

use crate::Provenance;
use std::collections::VecDeque;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TurnRole {
    System,
    User,
    Assistant,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SessionMemoryConfig {
    pub max_turns: usize,
    pub max_total_bytes: usize,
    pub max_turn_bytes: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MemoryTurn {
    pub sequence: u64,
    pub role: TurnRole,
    pub content: String,
    pub provenance: Provenance,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionSnapshot {
    pub session_id: String,
    pub turns: Vec<MemoryTurn>,
    pub total_content_bytes: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MemoryMutation {
    pub sequence: u64,
    pub evicted_turns: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MemoryError {
    InvalidSessionId,
    InvalidConfiguration,
    EmptyContent,
    TurnTooLarge,
    SequenceExhausted,
}

impl MemoryError {
    #[must_use]
    pub const fn code(&self) -> &'static str {
        match self {
            Self::InvalidSessionId => "memory.invalid_session_id",
            Self::InvalidConfiguration => "memory.invalid_configuration",
            Self::EmptyContent => "memory.empty_content",
            Self::TurnTooLarge => "memory.turn_too_large",
            Self::SequenceExhausted => "memory.sequence_exhausted",
        }
    }
}

impl std::fmt::Display for MemoryError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(self.code())
    }
}

impl std::error::Error for MemoryError {}

#[derive(Debug, Clone)]
pub struct SessionMemory {
    session_id: String,
    config: SessionMemoryConfig,
    turns: VecDeque<MemoryTurn>,
    total_content_bytes: usize,
    next_sequence: u64,
}

impl SessionMemory {
    pub fn new(
        session_id: impl Into<String>,
        config: SessionMemoryConfig,
    ) -> Result<Self, MemoryError> {
        let session_id = session_id.into();
        if session_id.trim().is_empty() {
            return Err(MemoryError::InvalidSessionId);
        }
        if config.max_turns == 0
            || config.max_total_bytes == 0
            || config.max_turn_bytes == 0
            || config.max_turn_bytes > config.max_total_bytes
        {
            return Err(MemoryError::InvalidConfiguration);
        }
        Ok(Self {
            session_id,
            config,
            turns: VecDeque::new(),
            total_content_bytes: 0,
            next_sequence: 0,
        })
    }

    /// Append a turn, evicting oldest whole turns until all configured bounds hold.
    pub fn append(
        &mut self,
        role: TurnRole,
        content: impl Into<String>,
        provenance: Provenance,
    ) -> Result<MemoryMutation, MemoryError> {
        let content = content.into();
        if content.is_empty() {
            return Err(MemoryError::EmptyContent);
        }
        let content_bytes = content.len();
        if content_bytes > self.config.max_turn_bytes || content_bytes > self.config.max_total_bytes
        {
            return Err(MemoryError::TurnTooLarge);
        }
        let next_sequence = self
            .next_sequence
            .checked_add(1)
            .ok_or(MemoryError::SequenceExhausted)?;
        let sequence = self.next_sequence;
        let mut evicted_turns = 0;

        while self.turns.len() >= self.config.max_turns
            || match self.total_content_bytes.checked_add(content_bytes) {
                Some(total) => total > self.config.max_total_bytes,
                None => true,
            }
        {
            let oldest = self
                .turns
                .pop_front()
                .ok_or(MemoryError::InvalidConfiguration)?;
            self.total_content_bytes -= oldest.content.len();
            evicted_turns += 1;
        }

        self.turns.push_back(MemoryTurn {
            sequence,
            role,
            content,
            provenance,
        });
        self.total_content_bytes += content_bytes;
        self.next_sequence = next_sequence;

        Ok(MemoryMutation {
            sequence,
            evicted_turns,
        })
    }

    #[must_use]
    pub fn snapshot(&self) -> SessionSnapshot {
        SessionSnapshot {
            session_id: self.session_id.clone(),
            turns: self.turns.iter().cloned().collect(),
            total_content_bytes: self.total_content_bytes,
        }
    }

    /// Clear ephemeral content without resetting the monotonic turn sequence.
    pub fn clear(&mut self) -> usize {
        let removed = self.turns.len();
        self.turns.clear();
        self.total_content_bytes = 0;
        removed
    }
}
