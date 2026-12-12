use sakura_core::{
    EventSink, InMemoryEventSink, RuntimeConfig, RuntimeEventKind, Scheduler, TaskRecord,
    TaskStatus, Worker, WorkerDescriptor, WorkerExecutor, WorkerFailure, WorkerRequest,
};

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

    let results = executor.execute_ready(&mut scheduler, &mut events);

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

    executor.execute_ready(&mut scheduler, &mut events);

    let recorded = events.events();
    assert_eq!(recorded.len(), 2);
    assert_eq!(recorded[0].sequence, 1);
    assert_eq!(recorded[0].kind, RuntimeEventKind::WorkerStarted);
    assert_eq!(recorded[1].sequence, 2);
    assert_eq!(recorded[1].kind, RuntimeEventKind::TaskCompleted);
    assert_eq!(recorded[1].task_id, "events");
}

#[test]
fn missing_worker_fails_task_with_a_stable_error() {
    let mut scheduler = scheduler();
    let mut executor = WorkerExecutor::new();
    let mut events = InMemoryEventSink::default();
    scheduler
        .submit_work(task("missing"), request("image.render", "scene"))
        .unwrap();

    let results = executor.execute_ready(&mut scheduler, &mut events);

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

    let results = executor.execute_ready(&mut scheduler, &mut events);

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

    let results = executor.execute_ready(&mut scheduler, &mut events);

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

    let first_batch = executor.execute_ready(&mut scheduler, &mut events);

    assert_eq!(first_batch.len(), 1);
    assert_eq!(first_batch[0].task_id, "first");
    assert_eq!(
        scheduler.task("second").unwrap().status(),
        TaskStatus::Queued
    );

    let second_batch = executor.execute_ready(&mut scheduler, &mut events);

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
    ));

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
