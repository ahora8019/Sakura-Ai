use sakura_core::{
    GenerationError, GenerationRunner, GenerationStopReason, ModelBackend, ModelDescriptor,
    ModelError,
};
use sakura_tokenizer_adapter::Heart009TokenizerAdapter;

struct FixedByteModel {
    context_limit: usize,
    next_byte: u32,
}

impl ModelBackend for FixedByteModel {
    fn descriptor(&self) -> ModelDescriptor {
        ModelDescriptor::new("test.fixed-byte", "1.0.0", 256, self.context_limit)
    }

    fn infer_next_logits(&self, _token_ids: &[u32]) -> Result<Vec<f32>, ModelError> {
        let mut logits = vec![0.0; 256];
        logits[self.next_byte as usize] = 1.0;
        Ok(logits)
    }
}

fn tokenizer(context_limit: usize) -> sakura_core::TokenizerRunner<Heart009TokenizerAdapter> {
    Heart009TokenizerAdapter::byte_only(1024, context_limit, 4096)
        .unwrap()
        .into_runner()
        .unwrap()
}

fn runner(
    context_limit: usize,
    next_byte: u32,
) -> GenerationRunner<FixedByteModel, Heart009TokenizerAdapter> {
    GenerationRunner::new(
        FixedByteModel {
            context_limit,
            next_byte,
        },
        tokenizer(context_limit),
    )
    .unwrap()
}

#[test]
fn greedy_generation_is_deterministic_and_obeys_output_budget() {
    let generator = runner(16, b'A' as u32);
    let result = generator.generate_greedy("Hi", 3).unwrap();

    assert_eq!(result.text, "AAA");
    assert_eq!(result.generated_token_ids, vec![65, 65, 65]);
    assert_eq!(result.input_token_count, 2);
    assert_eq!(
        result.stop_reason,
        GenerationStopReason::OutputBudgetReached
    );
}

#[test]
fn generation_stops_before_exceeding_model_context() {
    let generator = runner(3, b'Z' as u32);
    let result = generator.generate_greedy("ab", 8).unwrap();

    assert_eq!(result.text, "Z");
    assert_eq!(result.generated_token_ids, vec![90]);
    assert_eq!(
        result.stop_reason,
        GenerationStopReason::ContextLimitReached
    );
}

#[test]
fn generation_rejects_empty_prompt_and_zero_output_budget() {
    let generator = runner(8, b'A' as u32);

    assert_eq!(
        generator.generate_greedy("", 2).unwrap_err(),
        GenerationError::EmptyPrompt
    );
    assert_eq!(
        generator.generate_greedy("hello", 0).unwrap_err(),
        GenerationError::ZeroOutputBudget
    );
}

#[test]
fn generation_preserves_tokenizer_utf8_validation() {
    let generator = runner(8, 255);

    assert!(matches!(
        generator.generate_greedy("x", 1),
        Err(GenerationError::Tokenizer(_))
    ));
}

#[test]
fn generation_rejects_incompatible_tokenizer_context_contract() {
    let model = FixedByteModel {
        context_limit: 2,
        next_byte: b'A' as u32,
    };
    let tokenizer = tokenizer(3);

    assert!(matches!(
        GenerationRunner::new(model, tokenizer),
        Err(GenerationError::Tokenizer(_))
    ));
}
