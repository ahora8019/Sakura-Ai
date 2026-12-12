//! Synchronous worker dispatch and structured runtime event contracts.

use std::collections::BTreeMap;

use crate::Scheduler;

/// Kind of a structured runtime lifecycle event.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RuntimeEventKind {
    TaskAccepted,
    WorkerStarted,
    TaskCompleted,
    TaskFailed,
}

/// One sequenced runtime event suitable for logging or persistence.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuntimeEvent {
    pub sequence: u64,
    pub task_id: String,
    pub kind: RuntimeEventKind,
    pub detail: String,
}

impl RuntimeEvent {
    #[must_use]
    pub fn new(
        sequence: u64,
        task_id: impl Into<String>,
        kind: RuntimeEventKind,
        detail: impl Into<String>,
    ) -> Self {
        Self {
            sequence,
            task_id: task_id.into(),
            kind,
            detail: detail.into(),
        }
    }
}

/// Metadata used for deterministic exact-capability worker selection.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkerDescriptor {
    pub id: String,
    pub capabilities: Vec<String>,
}

impl WorkerDescriptor {
    #[must_use]
    pub fn new(id: impl Into<String>, capabilities: Vec<String>) -> Self {
        Self {
            id: id.into(),
            capabilities,
        }
    }
}

/// One worker's synchronous execution contract.
pub trait Worker {
    fn descriptor(&self) -> WorkerDescriptor;
    fn execute(&mut self, request: WorkerRequest) -> Result<String, WorkerFailure>;
}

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

/// Stable worker failure code plus a diagnostic message.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkerFailure {
    code: String,
    message: String,
}

impl WorkerFailure {
    #[must_use]
    pub fn new(code: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            code: code.into(),
            message: message.into(),
        }
    }

    #[must_use]
    pub fn code(&self) -> &str {
        &self.code
    }

    #[must_use]
    pub fn message(&self) -> &str {
        &self.message
    }
}

impl std::fmt::Display for WorkerFailure {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(self.code())
    }
}

impl std::error::Error for WorkerFailure {}

/// Result of one attempted task execution.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkerExecution {
    pub task_id: String,
    pub result: Result<String, WorkerFailure>,
}

/// Receives structured lifecycle events; implementations may persist or export them.
pub trait EventSink {
    fn emit(&mut self, event: RuntimeEvent);
}

/// Simple in-memory sink useful for tests and local development.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct InMemoryEventSink {
    events: Vec<RuntimeEvent>,
}

impl InMemoryEventSink {
    #[must_use]
    pub fn events(&self) -> &[RuntimeEvent] {
        &self.events
    }
}

impl EventSink for InMemoryEventSink {
    fn emit(&mut self, event: RuntimeEvent) {
        self.events.push(event);
    }
}

/// Registry-backed executor. Workers are selected by exact capability match;
/// ties are resolved by worker ID order for deterministic behavior.
pub struct WorkerExecutor {
    workers: BTreeMap<String, Box<dyn Worker>>,
    next_event_sequence: u64,
}

impl Default for WorkerExecutor {
    fn default() -> Self {
        Self::new()
    }
}

impl WorkerExecutor {
    #[must_use]
    pub fn new() -> Self {
        Self {
            workers: BTreeMap::new(),
            next_event_sequence: 1,
        }
    }

    pub fn register(&mut self, worker: Box<dyn Worker>) -> Result<(), WorkerRegistryError> {
        let descriptor = worker.descriptor();
        if descriptor.id.trim().is_empty() {
            return Err(WorkerRegistryError::EmptyWorkerId);
        }
        if descriptor.capabilities.is_empty()
            || descriptor
                .capabilities
                .iter()
                .any(|capability| capability.trim().is_empty())
        {
            return Err(WorkerRegistryError::InvalidCapabilities);
        }
        if self.workers.contains_key(&descriptor.id) {
            return Err(WorkerRegistryError::DuplicateWorkerId { id: descriptor.id });
        }
        self.workers.insert(descriptor.id, worker);
        Ok(())
    }

    /// Dispatch and execute the scheduler's currently available batch.
    /// Execution is synchronous and sequential in this first implementation.
    pub fn execute_ready(
        &mut self,
        scheduler: &mut Scheduler,
        sink: &mut impl EventSink,
    ) -> Vec<WorkerExecution> {
        let task_ids = scheduler.dispatch_ready();
        let mut results = Vec::with_capacity(task_ids.len());

        for task_id in task_ids {
            let Some(request) = scheduler.work_request(&task_id).cloned() else {
                let failure = WorkerFailure::new(
                    "executor.missing_request",
                    "scheduled task has no worker request",
                );
                let _ = scheduler.fail(&task_id, failure.message());
                self.emit(
                    sink,
                    &task_id,
                    RuntimeEventKind::TaskFailed,
                    failure.message(),
                );
                results.push(WorkerExecution {
                    task_id,
                    result: Err(failure),
                });
                continue;
            };

            let Some(worker_id) = self.matching_worker_id(&request.capability) else {
                let failure = WorkerFailure::new(
                    "executor.no_matching_worker",
                    format!(
                        "no registered worker supports capability '{}'",
                        request.capability
                    ),
                );
                let _ = scheduler.fail(&task_id, failure.message());
                self.emit(
                    sink,
                    &task_id,
                    RuntimeEventKind::TaskFailed,
                    failure.message(),
                );
                results.push(WorkerExecution {
                    task_id,
                    result: Err(failure),
                });
                continue;
            };

            if let Err(error) = scheduler.consume_step(&task_id) {
                let failure = WorkerFailure::new(
                    error.code(),
                    format!("task execution budget rejected: {}", error.code()),
                );
                let _ = scheduler.fail(&task_id, failure.message());
                self.emit(
                    sink,
                    &task_id,
                    RuntimeEventKind::TaskFailed,
                    failure.message(),
                );
                results.push(WorkerExecution {
                    task_id,
                    result: Err(failure),
                });
                continue;
            }

            self.emit(sink, &task_id, RuntimeEventKind::WorkerStarted, &worker_id);
            let execution = self
                .workers
                .get_mut(&worker_id)
                .expect("worker ID came from the registry")
                .execute(request);

            match execution {
                Ok(output) => {
                    let _ = scheduler.complete(&task_id, "worker execution completed");
                    self.emit(sink, &task_id, RuntimeEventKind::TaskCompleted, &worker_id);
                    results.push(WorkerExecution {
                        task_id,
                        result: Ok(output),
                    });
                }
                Err(failure) => {
                    let _ = scheduler.fail(&task_id, failure.message());
                    self.emit(
                        sink,
                        &task_id,
                        RuntimeEventKind::TaskFailed,
                        failure.message(),
                    );
                    results.push(WorkerExecution {
                        task_id,
                        result: Err(failure),
                    });
                }
            }
        }
        results
    }

    fn matching_worker_id(&self, capability: &str) -> Option<String> {
        self.workers.iter().find_map(|(id, worker)| {
            worker
                .descriptor()
                .capabilities
                .iter()
                .any(|declared| declared == capability)
                .then(|| id.clone())
        })
    }

    fn emit(
        &mut self,
        sink: &mut impl EventSink,
        task_id: &str,
        kind: RuntimeEventKind,
        detail: &str,
    ) {
        let event = RuntimeEvent::new(self.next_event_sequence, task_id, kind, detail);
        self.next_event_sequence = self.next_event_sequence.saturating_add(1);
        sink.emit(event);
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WorkerRegistryError {
    EmptyWorkerId,
    InvalidCapabilities,
    DuplicateWorkerId { id: String },
}

impl WorkerRegistryError {
    #[must_use]
    pub const fn code(&self) -> &'static str {
        match self {
            Self::EmptyWorkerId => "executor.empty_worker_id",
            Self::InvalidCapabilities => "executor.invalid_capabilities",
            Self::DuplicateWorkerId { .. } => "executor.duplicate_worker_id",
        }
    }
}

impl std::fmt::Display for WorkerRegistryError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(self.code())
    }
}

impl std::error::Error for WorkerRegistryError {}
