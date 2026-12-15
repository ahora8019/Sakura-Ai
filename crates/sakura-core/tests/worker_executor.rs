use sakura_core::{
    CancellationToken, DecisionOutcome, DecisionReason, EventSink, EventSinkError, FileEventStore,
    InMemoryEventSink, PolicyDecision, PolicyEvaluator, RuntimeConfig, RuntimeEventKind, Scheduler,
    TaskRecord, TaskStatus, Worker, WorkerDescriptor, WorkerExecutor, WorkerFailure, WorkerRequest,
};

struct AllowPolicy;

impl PolicyEvaluator for AllowPolicy {
    fn evaluate(&self, _request: &WorkerRequest) -> PolicyDecision {
        PolicyDecision {
            outcome: DecisionOutcome::Allow,
            reason: DecisionReason::AuthorizedAndFeasible,
            policy_version: "test-v1".to_owned(),
            constraints: Vec::new(),
        }
    }
}

struct FixedPolicy(DecisionOutcome);

impl PolicyEvaluator for FixedPolicy {
    fn evaluate(&self, _request: &WorkerRequest) -> PolicyDecision {
        PolicyDecision {
            outcome: self.0,
            reason: match self.0 {
                DecisionOutcome::Allow | DecisionOutcome::AllowWithConstraints => {
                    DecisionReason::AuthorizedAndFeasible
                }
                DecisionOutcome::NeedsConfirmation => DecisionReason::ConsentRequired,
                DecisionOutcome::Deny => DecisionReason::SecurityConstraint,
            },
            policy_version: "test-v1".to_owned(),
            constraints: Vec::new(),
        }
    }
}

struct EchoWorker;

impl Worker for EchoWorker {
    fn descriptor(&self) -> WorkerDescriptor {
        WorkerDescriptor::new("echo", vec!["text.transform".to_owned()])
    }

    fn execute(&mut self, request: WorkerRequest) -> Result<String, WorkerFailure> {
        Ok(format!("echo: {}", request.input))
    }
}

struct FailingWorker;

impl Worker for FailingWorker {
    fn descriptor(&self) -> WorkerDescriptor {
        WorkerDescriptor::new("failure", vec!["test.fail".to_owned()])
    }

    fn execute(&mut self, _request: WorkerRequest) -> Result<String, WorkerFailure> {
        Err(WorkerFailure::new(
            "worker.intentional_failure",
            "expected test failure",
        ))
    }
}

fn scheduler() -> Scheduler {
    Scheduler::new(RuntimeConfig::default(), 8).unwrap()
}

fn task(id: &str) -> TaskRecord {
    TaskRecord::new(id, 3).unwrap()
}

fn request(capability: &str, input: &str) -> WorkerRequest {
    WorkerRequest::new(capability, input)
}

#[test]
fn executor_runs_matching_worker_and_returns_real_output() {
    let mut scheduler = scheduler();
    let mut executor = WorkerExecutor::new();
    let mut events = InMemoryEventSink::default();
    executor.register(Box::new(EchoWorker)).unwrap();
    scheduler
        .submit_work(task("task-1"), request("text.transform", "hello"))
        .unwrap();

    let results = executor.execute_ready(&mut scheduler, &mut events, &AllowPolicy);

    assert_eq!(results.len(), 1);
    assert_eq!(results[0].task_id, "task-1");
    assert_eq!(results[0].result, Ok("echo: hello".to_owned()));
    assert_eq!(
        scheduler.task("task-1").unwrap().status(),
        TaskStatus::Completed
    );
    assert_eq!(scheduler.task("task-1").unwrap().steps_used(), 1);
    assert_eq!(scheduler.active_count(), 0);
}

#[test]
fn executor_emits_ordered_started_and_completed_events() {
    let mut scheduler = scheduler();
    let mut executor = WorkerExecutor::new();
    let mut events = InMemoryEventSink::default();
    executor.register(Box::new(EchoWorker)).unwrap();
    scheduler
        .submit_work(task("events"), request("text.transform", "payload"))
        .unwrap();

    executor.execute_ready(&mut scheduler, &mut events, &AllowPolicy);

    let recorded = events.events();
    assert_eq!(recorded.len(), 3);
    assert_eq!(recorded[0].sequence, 1);
    assert_eq!(recorded[0].kind, RuntimeEventKind::PolicyEvaluated);
    assert_eq!(recorded[1].sequence, 2);
    assert_eq!(recorded[1].kind, RuntimeEventKind::WorkerStarted);
    assert_eq!(recorded[2].sequence, 3);
    assert_eq!(recorded[2].kind, RuntimeEventKind::TaskCompleted);
    assert_eq!(recorded[2].task_id, "events");
}

#[test]
fn missing_worker_fails_task_with_a_stable_error() {
    let mut scheduler = scheduler();
    let mut executor = WorkerExecutor::new();
    let mut events = InMemoryEventSink::default();
    scheduler
        .submit_work(task("missing"), request("image.render", "scene"))
        .unwrap();

    let results = executor.execute_ready(&mut scheduler, &mut events, &AllowPolicy);

    assert_eq!(
        results[0].result.as_ref().unwrap_err().code(),
        "executor.no_matching_worker"
    );
    assert_eq!(
        scheduler.task("missing").unwrap().status(),
        TaskStatus::Failed
    );
    assert_eq!(
        events.events().last().unwrap().kind,
        RuntimeEventKind::TaskFailed
    );
}

#[test]
fn worker_failure_is_reported_and_task_slot_is_released() {
    let mut scheduler = scheduler();
    let mut executor = WorkerExecutor::new();
    let mut events = InMemoryEventSink::default();
    executor.register(Box::new(FailingWorker)).unwrap();
    scheduler
        .submit_work(task("failure"), request("test.fail", "ignored"))
        .unwrap();

    let results = executor.execute_ready(&mut scheduler, &mut events, &AllowPolicy);

    assert_eq!(
        results[0].result.as_ref().unwrap_err().code(),
        "worker.intentional_failure"
    );
    assert_eq!(
        scheduler.task("failure").unwrap().status(),
        TaskStatus::Failed
    );
    assert_eq!(scheduler.active_count(), 0);
}

#[test]
fn task_without_work_request_fails_instead_of_being_left_running() {
    let mut scheduler = scheduler();
    let mut executor = WorkerExecutor::new();
    let mut events = InMemoryEventSink::default();
    scheduler.submit(task("no-request")).unwrap();

    let results = executor.execute_ready(&mut scheduler, &mut events, &AllowPolicy);

    assert_eq!(
        results[0].result.as_ref().unwrap_err().code(),
        "executor.missing_request"
    );
    assert_eq!(
        scheduler.task("no-request").unwrap().status(),
        TaskStatus::Failed
    );
}

#[test]
fn duplicate_worker_ids_are_rejected() {
    let mut executor = WorkerExecutor::new();
    executor.register(Box::new(EchoWorker)).unwrap();

    assert_eq!(
        executor.register(Box::new(EchoWorker)).unwrap_err().code(),
        "executor.duplicate_worker_id"
    );
}

#[test]
fn executor_runs_only_the_number_of_tasks_allowed_by_scheduler() {
    let mut scheduler = Scheduler::new(
        RuntimeConfig {
            max_concurrent_tasks: 1,
            ..RuntimeConfig::default()
        },
        8,
    )
    .unwrap();
    let mut executor = WorkerExecutor::new();
    let mut events = InMemoryEventSink::default();
    executor.register(Box::new(EchoWorker)).unwrap();
    scheduler
        .submit_work(task("first"), request("text.transform", "one"))
        .unwrap();
    scheduler
        .submit_work(task("second"), request("text.transform", "two"))
        .unwrap();

    let first_batch = executor.execute_ready(&mut scheduler, &mut events, &AllowPolicy);

    assert_eq!(first_batch.len(), 1);
    assert_eq!(first_batch[0].task_id, "first");
    assert_eq!(
        scheduler.task("second").unwrap().status(),
        TaskStatus::Queued
    );

    let second_batch = executor.execute_ready(&mut scheduler, &mut events, &AllowPolicy);

    assert_eq!(second_batch.len(), 1);
    assert_eq!(second_batch[0].task_id, "second");
    assert_eq!(
        scheduler.task("second").unwrap().status(),
        TaskStatus::Completed
    );
}

#[test]
fn event_sink_trait_accepts_runtime_events() {
    let mut sink = InMemoryEventSink::default();
    sink.emit(sakura_core::RuntimeEvent::new(
        1,
        "manual",
        RuntimeEventKind::TaskAccepted,
        "accepted",
    ))
    .unwrap();

    assert_eq!(sink.events().len(), 1);
    assert_eq!(sink.events()[0].task_id, "manual");
}

#[test]
fn queue_backpressure_returns_worker_request_without_losing_input() {
    let mut scheduler = Scheduler::new(RuntimeConfig::default(), 1).unwrap();
    scheduler
        .submit_work(task("queued"), request("text.transform", "first"))
        .unwrap();

    let error = scheduler
        .submit_work(
            task("overflow"),
            request("text.transform", "must be recoverable"),
        )
        .unwrap_err();

    assert_eq!(error.code(), "scheduler.queue_full");
    let (rejected_task, rejected_request) = error.into_parts().unwrap();
    assert_eq!(rejected_task.id(), "overflow");
    assert_eq!(rejected_request.unwrap().input, "must be recoverable");
}

#[test]
fn denied_policy_never_invokes_worker_and_fails_task() {
    use std::sync::{
        atomic::{AtomicU32, Ordering},
        Arc,
    };

    struct CountingWorker(Arc<AtomicU32>);
    impl Worker for CountingWorker {
        fn descriptor(&self) -> WorkerDescriptor {
            WorkerDescriptor::new("counting", vec!["text.transform".to_owned()])
        }
        fn execute(&mut self, _request: WorkerRequest) -> Result<String, WorkerFailure> {
            self.0.fetch_add(1, Ordering::SeqCst);
            Ok("should not run".to_owned())
        }
    }

    let mut scheduler = scheduler();
    let mut executor = WorkerExecutor::new();
    let mut events = InMemoryEventSink::default();
    let invocations = Arc::new(AtomicU32::new(0));
    executor
        .register(Box::new(CountingWorker(Arc::clone(&invocations))))
        .unwrap();
    scheduler
        .submit_work(task("denied"), request("text.transform", "secret"))
        .unwrap();

    let results = executor.execute_ready(
        &mut scheduler,
        &mut events,
        &FixedPolicy(DecisionOutcome::Deny),
    );

    assert_eq!(results.len(), 1);
    assert_eq!(
        results[0].result.as_ref().unwrap_err().code(),
        "policy.denied"
    );
    assert_eq!(
        scheduler.task("denied").unwrap().status(),
        TaskStatus::Failed
    );
    assert_eq!(scheduler.task("denied").unwrap().steps_used(), 0);
    assert_eq!(invocations.load(Ordering::SeqCst), 0);
    assert_eq!(
        events.events().last().unwrap().kind,
        RuntimeEventKind::TaskFailed
    );
}

#[test]
fn confirmation_policy_pauses_task_without_invoking_worker() {
    let mut scheduler = scheduler();
    let mut executor = WorkerExecutor::new();
    let mut events = InMemoryEventSink::default();
    executor.register(Box::new(EchoWorker)).unwrap();
    scheduler
        .submit_work(task("confirm"), request("text.transform", "payload"))
        .unwrap();

    let results = executor.execute_ready(
        &mut scheduler,
        &mut events,
        &FixedPolicy(DecisionOutcome::NeedsConfirmation),
    );

    assert_eq!(
        results[0].result.as_ref().unwrap_err().code(),
        "policy.needs_confirmation"
    );
    assert_eq!(
        scheduler.task("confirm").unwrap().status(),
        TaskStatus::AwaitingConfirmation
    );
    assert_eq!(scheduler.task("confirm").unwrap().steps_used(), 0);
    assert_eq!(scheduler.active_count(), 0);
    assert_eq!(
        events.events().last().unwrap().kind,
        RuntimeEventKind::TaskAwaitingConfirmation
    );
}

#[test]
fn constrained_policy_fails_closed_until_constraints_can_be_enforced() {
    let mut scheduler = scheduler();
    let mut executor = WorkerExecutor::new();
    let mut events = InMemoryEventSink::default();
    executor.register(Box::new(EchoWorker)).unwrap();
    scheduler
        .submit_work(task("constrained"), request("text.transform", "payload"))
        .unwrap();
    let policy = PolicyDecision {
        outcome: DecisionOutcome::AllowWithConstraints,
        reason: DecisionReason::AuthorizedAndFeasible,
        policy_version: "test-v1".to_owned(),
        constraints: vec!["read_only".to_owned()],
    };
    struct ConstrainedPolicy(PolicyDecision);
    impl PolicyEvaluator for ConstrainedPolicy {
        fn evaluate(&self, _request: &WorkerRequest) -> PolicyDecision {
            self.0.clone()
        }
    }

    let results = executor.execute_ready(&mut scheduler, &mut events, &ConstrainedPolicy(policy));

    assert_eq!(
        results[0].result.as_ref().unwrap_err().code(),
        "policy.constraints_unsupported"
    );
    assert_eq!(
        scheduler.task("constrained").unwrap().status(),
        TaskStatus::Failed
    );
    assert_eq!(scheduler.task("constrained").unwrap().steps_used(), 0);
}

#[test]
fn event_sink_failure_before_dispatch_prevents_worker_execution() {
    use std::sync::{
        atomic::{AtomicU32, Ordering},
        Arc,
    };

    struct FailingSink;
    impl EventSink for FailingSink {
        fn next_sequence(&self) -> Result<u64, EventSinkError> {
            Ok(1)
        }
        fn emit(&mut self, _event: sakura_core::RuntimeEvent) -> Result<(), EventSinkError> {
            Err(EventSinkError::new("test.sink_failure", "disk unavailable"))
        }
    }
    struct CountingWorker(Arc<AtomicU32>);
    impl Worker for CountingWorker {
        fn descriptor(&self) -> WorkerDescriptor {
            WorkerDescriptor::new("counting", vec!["text.transform".to_owned()])
        }
        fn execute(&mut self, _request: WorkerRequest) -> Result<String, WorkerFailure> {
            self.0.fetch_add(1, Ordering::SeqCst);
            Ok("must not execute".to_owned())
        }
    }

    let mut scheduler = scheduler();
    let mut executor = WorkerExecutor::new();
    let invocations = Arc::new(AtomicU32::new(0));
    executor
        .register(Box::new(CountingWorker(Arc::clone(&invocations))))
        .unwrap();
    scheduler
        .submit_work(task("sink-failure"), request("text.transform", "payload"))
        .unwrap();

    let results = executor.execute_ready(&mut scheduler, &mut FailingSink, &AllowPolicy);

    assert_eq!(
        results[0].result.as_ref().unwrap_err().code(),
        "executor.event_sink_failed"
    );
    assert_eq!(invocations.load(Ordering::SeqCst), 0);
    assert_eq!(
        scheduler.task("sink-failure").unwrap().status(),
        TaskStatus::Failed
    );
    assert_eq!(scheduler.task("sink-failure").unwrap().steps_used(), 0);
}

#[test]
fn executor_persists_events_and_continues_sequence_after_store_reopen() {
    use std::fs;
    use std::time::{SystemTime, UNIX_EPOCH};

    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let path = std::env::temp_dir().join(format!(
        "sakura-executor-event-sink-{}-{nonce}.events",
        std::process::id()
    ));

    {
        let mut scheduler = scheduler();
        let mut executor = WorkerExecutor::new();
        let mut store = FileEventStore::open(&path).unwrap();
        executor.register(Box::new(EchoWorker)).unwrap();
        scheduler
            .submit_work(task("durable-first"), request("text.transform", "first"))
            .unwrap();
        let results = executor.execute_ready(&mut scheduler, &mut store, &AllowPolicy);
        assert_eq!(results[0].result, Ok("echo: first".to_owned()));
        assert_eq!(store.events().len(), 3);
    }

    {
        let mut scheduler = scheduler();
        let mut executor = WorkerExecutor::new();
        let mut store = FileEventStore::open(&path).unwrap();
        executor.register(Box::new(EchoWorker)).unwrap();
        scheduler
            .submit_work(task("durable-second"), request("text.transform", "second"))
            .unwrap();
        let results = executor.execute_ready(&mut scheduler, &mut store, &AllowPolicy);
        assert_eq!(results[0].result, Ok("echo: second".to_owned()));
        assert_eq!(store.events().len(), 6);
        assert_eq!(store.events()[3].sequence, 4);
        assert_eq!(store.events()[5].sequence, 6);
    }

    let recovered = FileEventStore::open(&path).unwrap();
    assert_eq!(recovered.events().len(), 6);
    fs::remove_file(path).unwrap();
}

#[test]
fn completion_audit_failure_does_not_reclassify_completed_task_as_failed() {
    struct FailCompletionSink {
        events: Vec<sakura_core::RuntimeEvent>,
    }
    impl EventSink for FailCompletionSink {
        fn next_sequence(&self) -> Result<u64, EventSinkError> {
            self.events
                .last()
                .map_or(Some(1), |event| event.sequence.checked_add(1))
                .ok_or_else(|| EventSinkError::new("test.sequence_overflow", "overflow"))
        }
        fn emit(&mut self, event: sakura_core::RuntimeEvent) -> Result<(), EventSinkError> {
            if event.kind == RuntimeEventKind::TaskCompleted {
                return Err(EventSinkError::new(
                    "test.disk_full",
                    "cannot persist completion",
                ));
            }
            self.events.push(event);
            Ok(())
        }
    }

    let mut scheduler = scheduler();
    let mut executor = WorkerExecutor::new();
    let mut sink = FailCompletionSink { events: Vec::new() };
    executor.register(Box::new(EchoWorker)).unwrap();
    scheduler
        .submit_work(
            task("completion-audit"),
            request("text.transform", "payload"),
        )
        .unwrap();

    let results = executor.execute_ready(&mut scheduler, &mut sink, &AllowPolicy);

    assert_eq!(
        results[0].result.as_ref().unwrap_err().code(),
        "executor.event_sink_failed_after_execution"
    );
    assert_eq!(
        scheduler.task("completion-audit").unwrap().status(),
        TaskStatus::Completed
    );
    assert_eq!(scheduler.task("completion-audit").unwrap().steps_used(), 1);
}

#[test]
fn executor_marks_pre_cancelled_dispatched_work_as_cancelled_and_audits_it() {
    let mut scheduler = scheduler();
    let mut executor = WorkerExecutor::new();
    let mut events = InMemoryEventSink::default();
    executor.register(Box::new(EchoWorker)).unwrap();
    scheduler
        .submit_work(
            task("cancel-before-start"),
            request("text.transform", "payload"),
        )
        .unwrap();

    let cancellation = CancellationToken::new();
    cancellation.cancel();
    let results = executor.execute_ready_with_cancellation(
        &mut scheduler,
        &mut events,
        &AllowPolicy,
        &cancellation,
    );

    assert_eq!(results.len(), 1);
    assert_eq!(
        results[0].result.as_ref().unwrap_err().code(),
        "executor.cancelled"
    );
    assert_eq!(
        scheduler.task("cancel-before-start").unwrap().status(),
        TaskStatus::Cancelled
    );
    assert_eq!(
        events.events().last().unwrap().kind,
        RuntimeEventKind::TaskCancelled
    );
}
