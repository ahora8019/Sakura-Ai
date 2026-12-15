//! Synchronous worker dispatch and structured runtime event contracts.

use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use crate::{PolicyEvaluator, Scheduler};

/// Kind of a structured runtime lifecycle event.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RuntimeEventKind {
    TaskAccepted,
    WorkerStarted,
    TaskCompleted,
    TaskFailed,
    PolicyEvaluated,
    TaskAwaitingConfirmation,
    TaskCancelled,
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

    /// Execute while consuming the scheduler's step budget.
    ///
    /// The default implementation charges one step per worker invocation.
    /// Workers that perform multiple bounded operations may override this
    /// method and call the supplied function before each operation.
    fn execute_with_step_budget(
        &mut self,
        request: WorkerRequest,
        consume_step: &mut dyn FnMut() -> Result<(), WorkerFailure>,
    ) -> Result<String, WorkerFailure> {
        consume_step()?;
        self.execute(request)
    }

    /// Execute with a shared cancellation signal.
    ///
    /// The default checks before calling the legacy step-budget method. Workers
    /// that can interrupt an active operation must override this method and
    /// poll the token while that operation is running.
    fn execute_with_step_budget_and_cancellation(
        &mut self,
        request: WorkerRequest,
        consume_step: &mut dyn FnMut() -> Result<(), WorkerFailure>,
        cancellation: &CancellationToken,
    ) -> Result<String, WorkerFailure> {
        if cancellation.is_cancelled() {
            return Err(WorkerFailure::new(
                "executor.cancelled",
                "worker execution cancelled",
            ));
        }
        self.execute_with_step_budget(request, consume_step)
    }
}

/// Thread-safe cooperative cancellation signal shared by the runtime and workers.
#[derive(Debug, Clone, Default)]
pub struct CancellationToken {
    cancelled: Arc<AtomicBool>,
}

impl CancellationToken {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Request cancellation. Repeated calls are safe and idempotent.
    pub fn cancel(&self) {
        self.cancelled.store(true, Ordering::Release);
    }

    #[must_use]
    pub fn is_cancelled(&self) -> bool {
        self.cancelled.load(Ordering::Acquire)
    }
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

/// Result of one attempted task execution.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkerExecution {
    pub task_id: String,
    pub result: Result<String, WorkerFailure>,
}

/// Failure to sequence or persist a runtime lifecycle event.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EventSinkError {
    code: String,
    message: String,
}

impl EventSinkError {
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

/// Receives ordered lifecycle events; failures must be surfaced to the executor.
pub trait EventSink {
    fn next_sequence(&self) -> Result<u64, EventSinkError>;
    fn emit(&mut self, event: RuntimeEvent) -> Result<(), EventSinkError>;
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
    fn next_sequence(&self) -> Result<u64, EventSinkError> {
        self.events
            .last()
            .map_or(Some(1), |event| event.sequence.checked_add(1))
            .ok_or_else(|| {
                EventSinkError::new("event_sink.sequence_overflow", "event sequence overflow")
            })
    }

    fn emit(&mut self, event: RuntimeEvent) -> Result<(), EventSinkError> {
        let expected = self.next_sequence()?;
        if event.sequence != expected {
            return Err(EventSinkError::new(
                "event_sink.invalid_sequence",
                format!(
                    "expected event sequence {expected}, found {}",
                    event.sequence
                ),
            ));
        }
        self.events.push(event);
        Ok(())
    }
}

/// Registry-backed executor. Workers are selected by exact capability match;
/// ties are resolved by worker ID order for deterministic behavior.
pub struct WorkerExecutor {
    workers: BTreeMap<String, Box<dyn Worker>>,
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
    /// Every request requires a policy decision and durable event emission before worker start.
    pub fn execute_ready(
        &mut self,
        scheduler: &mut Scheduler,
        sink: &mut impl EventSink,
        policy: &impl PolicyEvaluator,
    ) -> Vec<WorkerExecution> {
        let cancellation = CancellationToken::new();
        self.execute_ready_with_cancellation(scheduler, sink, policy, &cancellation)
    }

    /// Dispatch work while forwarding a caller-owned cancellation token.
    ///
    /// Process workers poll this token while waiting for the child process.
    /// Other workers must override the cancellation-aware trait method to
    /// interrupt an operation already in progress.
    pub fn execute_ready_with_cancellation(
        &mut self,
        scheduler: &mut Scheduler,
        sink: &mut impl EventSink,
        policy: &impl PolicyEvaluator,
        cancellation: &CancellationToken,
    ) -> Vec<WorkerExecution> {
        let mut results = Vec::new();
        let available_slots = scheduler.available_slots();
        let mut approved_for_dispatch = 0;

        // Dependency failures are terminalized before policy evaluation; a
        // blocked step must never reach a worker or consume a dispatch slot.
        for task_id in scheduler.fail_blocked_dependencies() {
            let failure = WorkerFailure::new(
                "executor.dependency_failed",
                "a prerequisite task failed or was cancelled",
            );
            let result = match self.emit(
                sink,
                &task_id,
                RuntimeEventKind::TaskFailed,
                failure.message(),
            ) {
                Ok(()) => Err(failure),
                Err(sink_failure) => Err(sink_failure),
            };
            results.push(WorkerExecution { task_id, result });
        }

        // Policy is a preflight gate: only dependency-ready queued tasks are
        // evaluated before the scheduler can lease them or transition them to Running.
        for task_id in scheduler.ready_queued_task_ids() {
            if approved_for_dispatch >= available_slots {
                break;
            }

            let request = match scheduler.resolved_work_request(&task_id) {
                Ok(Some(request)) => request,
                Ok(None) => {
                    let failure = WorkerFailure::new(
                        "executor.missing_request",
                        "scheduled task has no worker request",
                    );
                    let _ = scheduler.fail_queued(&task_id, failure.message());
                    let _ = self.emit(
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
                Err(error) => {
                    let failure = WorkerFailure::new(
                        error.code(),
                        format!(
                            "dependent step input could not be resolved: {}",
                            error.code()
                        ),
                    );
                    let _ = scheduler.fail_queued(&task_id, failure.message());
                    let _ = self.emit(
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
            };

            let decision = policy.evaluate(&request);
            let decision_detail = format!(
                "version={};outcome={};reason={};constraints={}",
                decision.policy_version,
                decision.outcome.code(),
                decision.reason.code(),
                decision.constraints.join(",")
            );
            if let Err(failure) = self.emit(
                sink,
                &task_id,
                RuntimeEventKind::PolicyEvaluated,
                &decision_detail,
            ) {
                let _ = scheduler.fail_queued(&task_id, failure.message());
                results.push(WorkerExecution {
                    task_id,
                    result: Err(failure),
                });
                continue;
            }

            let invalid_decision = decision.policy_version.trim().is_empty()
                || decision
                    .constraints
                    .iter()
                    .any(|constraint| constraint.trim().is_empty());
            if invalid_decision {
                let failure = WorkerFailure::new(
                    "policy.invalid_decision",
                    "policy evaluator returned an invalid decision",
                );
                let _ = scheduler.fail_queued(&task_id, failure.message());
                let _ = self.emit(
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

            match decision.outcome {
                crate::DecisionOutcome::Deny => {
                    let failure = WorkerFailure::new(
                        "policy.denied",
                        format!("policy denied request: {}", decision.reason.code()),
                    );
                    let _ = scheduler.fail_queued(&task_id, failure.message());
                    let result = match self.emit(
                        sink,
                        &task_id,
                        RuntimeEventKind::TaskFailed,
                        failure.message(),
                    ) {
                        Ok(()) => Err(failure),
                        Err(sink_failure) => Err(sink_failure),
                    };
                    results.push(WorkerExecution { task_id, result });
                }
                crate::DecisionOutcome::NeedsConfirmation => {
                    let failure = WorkerFailure::new(
                        "policy.needs_confirmation",
                        format!("policy requires confirmation: {}", decision.reason.code()),
                    );
                    let _ = scheduler.request_confirmation_queued(&task_id, failure.message());
                    let result = match self.emit(
                        sink,
                        &task_id,
                        RuntimeEventKind::TaskAwaitingConfirmation,
                        failure.message(),
                    ) {
                        Ok(()) => Err(failure),
                        Err(sink_failure) => Err(sink_failure),
                    };
                    results.push(WorkerExecution { task_id, result });
                }
                crate::DecisionOutcome::AllowWithConstraints
                    if !decision.constraints.is_empty() =>
                {
                    let failure = WorkerFailure::new(
                        "policy.constraints_unsupported",
                        "runtime cannot enforce constrained policy decisions yet",
                    );
                    let _ = scheduler.fail_queued(&task_id, failure.message());
                    let result = match self.emit(
                        sink,
                        &task_id,
                        RuntimeEventKind::TaskFailed,
                        failure.message(),
                    ) {
                        Ok(()) => Err(failure),
                        Err(sink_failure) => Err(sink_failure),
                    };
                    results.push(WorkerExecution { task_id, result });
                }
                crate::DecisionOutcome::Allow | crate::DecisionOutcome::AllowWithConstraints => {
                    if self.matching_worker_id(&request.capability).is_none() {
                        let failure = WorkerFailure::new(
                            "executor.no_matching_worker",
                            format!(
                                "no registered worker supports capability '{}'",
                                request.capability
                            ),
                        );
                        let _ = scheduler.fail_queued(&task_id, failure.message());
                        let result = match self.emit(
                            sink,
                            &task_id,
                            RuntimeEventKind::TaskFailed,
                            failure.message(),
                        ) {
                            Ok(()) => Err(failure),
                            Err(sink_failure) => Err(sink_failure),
                        };
                        results.push(WorkerExecution { task_id, result });
                        continue;
                    }
                    approved_for_dispatch += 1;
                }
            }
        }

        // Only the FIFO prefix that passed preflight can now be leased.
        let task_ids = scheduler.dispatch_ready();
        for task_id in task_ids {
            if cancellation.is_cancelled() {
                let failure = WorkerFailure::new(
                    "executor.cancelled",
                    "task cancelled before worker execution",
                );
                let _ = scheduler.cancel(&task_id, failure.message());
                let result = match self.emit(
                    sink,
                    &task_id,
                    RuntimeEventKind::TaskCancelled,
                    failure.message(),
                ) {
                    Ok(()) => Err(failure),
                    Err(sink_failure) => Err(sink_failure),
                };
                results.push(WorkerExecution { task_id, result });
                continue;
            }

            let request = match scheduler.resolved_work_request(&task_id) {
                Ok(Some(request)) => request,
                Ok(None) => {
                    let failure = WorkerFailure::new(
                        "executor.missing_request",
                        "scheduled task has no worker request",
                    );
                    let _ = scheduler.fail(&task_id, failure.message());
                    let _ = self.emit(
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
                Err(error) => {
                    let failure = WorkerFailure::new(
                        error.code(),
                        format!(
                            "dependent step input could not be resolved: {}",
                            error.code()
                        ),
                    );
                    let _ = scheduler.fail(&task_id, failure.message());
                    let _ = self.emit(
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
                let _ = self.emit(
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

            if let Err(failure) =
                self.emit(sink, &task_id, RuntimeEventKind::WorkerStarted, &worker_id)
            {
                let _ = scheduler.fail(&task_id, failure.message());
                results.push(WorkerExecution {
                    task_id,
                    result: Err(failure),
                });
                continue;
            }

            scheduler.consume_output_binding(&task_id);

            let execution = {
                let mut consume_step = || {
                    scheduler.consume_step(&task_id).map_err(|error| {
                        WorkerFailure::new(
                            error.code(),
                            format!("task execution budget rejected: {}", error.code()),
                        )
                    })
                };
                self.workers
                    .get_mut(&worker_id)
                    .expect("worker ID came from the registry")
                    .execute_with_step_budget_and_cancellation(
                        request,
                        &mut consume_step,
                        cancellation,
                    )
            };

            match execution {
                Ok(output) => {
                    if let Err(error) = scheduler.complete_with_output(
                        &task_id,
                        output.clone(),
                        "worker execution completed",
                    ) {
                        let failure = WorkerFailure::new(
                            error.code(),
                            format!("worker output could not be retained: {}", error.code()),
                        );
                        let _ = scheduler.fail(&task_id, failure.message());
                        let result = match self.emit(
                            sink,
                            &task_id,
                            RuntimeEventKind::TaskFailed,
                            failure.message(),
                        ) {
                            Ok(()) => Err(failure),
                            Err(sink_failure) => Err(sink_failure),
                        };
                        results.push(WorkerExecution { task_id, result });
                        continue;
                    }
                    match self.emit(sink, &task_id, RuntimeEventKind::TaskCompleted, &worker_id) {
                        Ok(()) => results.push(WorkerExecution {
                            task_id,
                            result: Ok(output),
                        }),
                        Err(sink_failure) => results.push(WorkerExecution {
                            task_id,
                            result: Err(WorkerFailure::new(
                                "executor.event_sink_failed_after_execution",
                                format!(
                                    "worker completed and task is marked complete, but completion audit failed ({}: {}); do not retry automatically",
                                    sink_failure.code(),
                                    sink_failure.message()
                                ),
                            )),
                        }),
                    }
                }
                Err(worker_failure) => {
                    let cancelled = worker_failure.code() == "executor.cancelled";
                    if cancelled {
                        let _ = scheduler.cancel(&task_id, worker_failure.message());
                    } else {
                        let _ = scheduler.fail(&task_id, worker_failure.message());
                    }
                    let event_kind = if cancelled {
                        RuntimeEventKind::TaskCancelled
                    } else {
                        RuntimeEventKind::TaskFailed
                    };
                    match self.emit(
                        sink,
                        &task_id,
                        event_kind,
                        worker_failure.message(),
                    ) {
                        Ok(()) => results.push(WorkerExecution {
                            task_id,
                            result: Err(worker_failure),
                        }),
                        Err(sink_failure) => results.push(WorkerExecution {
                            task_id,
                            result: Err(WorkerFailure::new(
                                "executor.event_sink_failed_after_worker_failure",
                                format!(
                                    "worker failed with {} and failure audit could not be persisted ({}: {})",
                                    worker_failure.code(),
                                    sink_failure.code(),
                                    sink_failure.message()
                                ),
                            )),
                        }),
                    }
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
        &self,
        sink: &mut impl EventSink,
        task_id: &str,
        kind: RuntimeEventKind,
        detail: &str,
    ) -> Result<(), WorkerFailure> {
        let sequence = sink.next_sequence().map_err(|error| {
            WorkerFailure::new(
                "executor.event_sink_failed",
                format!(
                    "cannot allocate event sequence ({}: {})",
                    error.code(),
                    error.message()
                ),
            )
        })?;
        let event = RuntimeEvent::new(sequence, task_id, kind, detail);
        sink.emit(event).map_err(|error| {
            WorkerFailure::new(
                "executor.event_sink_failed",
                format!(
                    "cannot persist runtime event ({}: {})",
                    error.code(),
                    error.message()
                ),
            )
        })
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
