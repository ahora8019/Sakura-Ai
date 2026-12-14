//! Bounded deterministic text-generation pipeline over Core model/tokenizer contracts.

use crate::{
    ModelBackend, ModelError, ModelOutput, ModelRunner, TokenizerBackend, TokenizerError,
    TokenizerRunner,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GenerationStopReason {
    OutputBudgetReached,
    ContextLimitReached,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GenerationResult {
    pub input_token_count: usize,
    pub generated_token_ids: Vec<u32>,
    pub text: String,
    pub stop_reason: GenerationStopReason,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GenerationError {
    EmptyPrompt,
    ZeroOutputBudget,
    Model(ModelError),
    Tokenizer(TokenizerError),
}

impl GenerationError {
    #[must_use]
    pub const fn code(&self) -> &'static str {
        match self {
            Self::EmptyPrompt => "generation.empty_prompt",
            Self::ZeroOutputBudget => "generation.zero_output_budget",
            Self::Model(error) => error.code(),
            Self::Tokenizer(error) => error.code(),
        }
    }
}

impl std::fmt::Display for GenerationError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(self.code())
    }
}

impl std::error::Error for GenerationError {}

/// Greedy next-token loop with explicit output and context bounds.
///
/// This implementation intentionally has no implicit EOS/BOS token, chat
/// template, sampling, or streaming semantics. It is suitable for diagnostic
/// pipeline tests; language capability depends on the selected trained model.
pub struct GenerationRunner<M, T> {
    model: ModelRunner<M>,
    tokenizer: TokenizerRunner<T>,
    context_limit: usize,
}

impl<M: ModelBackend, T: TokenizerBackend> GenerationRunner<M, T> {
    pub fn new(model: M, tokenizer: TokenizerRunner<T>) -> Result<Self, GenerationError> {
        let model = ModelRunner::new(model).map_err(GenerationError::Model)?;
        tokenizer
            .validate_model_compatibility(model.descriptor())
            .map_err(GenerationError::Tokenizer)?;
        let context_limit = tokenizer.descriptor().max_context_tokens;
        Ok(Self {
            model,
            tokenizer,
            context_limit,
        })
    }

    /// Greedily appends at most max_new_tokens and decodes only generated tokens.
    pub fn generate_greedy(
        &self,
        prompt: &str,
        max_new_tokens: usize,
    ) -> Result<GenerationResult, GenerationError> {
        if max_new_tokens == 0 {
            return Err(GenerationError::ZeroOutputBudget);
        }

        let prompt_tokens = self
            .tokenizer
            .encode(prompt)
            .map_err(GenerationError::Tokenizer)?;
        if prompt_tokens.is_empty() {
            return Err(GenerationError::EmptyPrompt);
        }

        let input_token_count = prompt_tokens.len();
        let mut context = prompt_tokens;
        let mut generated_token_ids = Vec::with_capacity(max_new_tokens.min(self.context_limit));
        let stop_reason = loop {
            if generated_token_ids.len() >= max_new_tokens {
                break GenerationStopReason::OutputBudgetReached;
            }
            if context.len() >= self.context_limit {
                break GenerationStopReason::ContextLimitReached;
            }

            let ModelOutput {
                predicted_token_id, ..
            } = self
                .model
                .infer_next(&context)
                .map_err(GenerationError::Model)?;
            context.push(predicted_token_id);
            generated_token_ids.push(predicted_token_id);
        };

        let text = self
            .tokenizer
            .decode(&generated_token_ids)
            .map_err(GenerationError::Tokenizer)?;

        Ok(GenerationResult {
            input_token_count,
            generated_token_ids,
            text,
            stop_reason,
        })
    }
}
