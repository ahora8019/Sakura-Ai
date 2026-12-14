use sakura_core::{ModelBackend, ModelDescriptor, ModelError, ModelRunner};

struct FixedBackend {
    descriptor: ModelDescriptor,
    logits: Vec<f32>,
}

impl ModelBackend for FixedBackend {
    fn descriptor(&self) -> ModelDescriptor {
        self.descriptor.clone()
    }

    fn infer_next_logits(&self, token_ids: &[u32]) -> Result<Vec<f32>, ModelError> {
        if token_ids.is_empty() {
            return Err(ModelError::EmptyInput);
        }
        Ok(self.logits.clone())
    }
}

fn backend(logits: Vec<f32>) -> FixedBackend {
    FixedBackend {
        descriptor: ModelDescriptor::new("test.fixed", "1.0", 8, 16),
        logits,
    }
}

#[test]
fn runner_returns_logits_from_backend_for_valid_token_ids() {
    let runner = ModelRunner::new(backend(vec![0.1, 0.2, 0.3, 0.4, 0.0, 0.0, 0.0, 0.0]))
        .expect("valid backend");

    let output = runner.infer_next(&[1, 2, 3]).expect("inference succeeds");

    assert_eq!(output.logits.len(), 8);
    assert_eq!(output.predicted_token_id, 3);
}

#[test]
fn runner_rejects_empty_input_before_backend_execution() {
    let runner = ModelRunner::new(backend(vec![0.0; 8])).expect("valid backend");

    assert_eq!(runner.infer_next(&[]), Err(ModelError::EmptyInput));
}

#[test]
fn runner_rejects_token_ids_outside_backend_vocabulary() {
    let runner = ModelRunner::new(backend(vec![0.0; 8])).expect("valid backend");

    assert_eq!(
        runner.infer_next(&[8]),
        Err(ModelError::TokenOutOfVocabulary { token_id: 8 })
    );
}

#[test]
fn runner_rejects_context_longer_than_backend_limit() {
    let runner = ModelRunner::new(backend(vec![0.0; 8])).expect("valid backend");

    assert_eq!(
        runner.infer_next(&[0; 17]),
        Err(ModelError::ContextTooLong { limit: 16, actual: 17 })
    );
}

#[test]
fn runner_rejects_wrong_logit_width_and_non_finite_values() {
    let wrong_width = ModelRunner::new(backend(vec![0.0; 7])).expect("valid backend");
    assert_eq!(
        wrong_width.infer_next(&[1]),
        Err(ModelError::InvalidLogits)
    );

    let non_finite = ModelRunner::new(backend(vec![
        0.0,
        0.0,
        f32::NAN,
        0.0,
        0.0,
        0.0,
        0.0,
        0.0,
    ]))
    .expect("valid backend");
    assert_eq!(
        non_finite.infer_next(&[1]),
        Err(ModelError::InvalidLogits)
    );
}

#[test]
fn runner_rejects_invalid_backend_descriptor() {
    let mut invalid = backend(vec![0.0; 8]);
    invalid.descriptor.vocabulary_size = 0;

    assert_eq!(
        ModelRunner::new(invalid).err(),
        Some(ModelError::InvalidDescriptor)
    );
}
