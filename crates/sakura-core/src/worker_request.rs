//! Worker input contract attached to scheduled tasks.

/// Input required by a worker, attached to a scheduled task.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkerRequest {
    pub capability: String,
    pub input: String,
}

impl WorkerRequest {
    #[must_use]
    pub fn new(capability: impl Into<String>, input: impl Into<String>) -> Self {
        Self {
            capability: capability.into(),
            input: input.into(),
        }
    }
}
