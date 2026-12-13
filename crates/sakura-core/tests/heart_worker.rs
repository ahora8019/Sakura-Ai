use sakura_core::{
    DecisionOutcome, DecisionReason, InMemoryEventSink, PolicyDecision, PolicyEvaluator,
    RuntimeConfig, RuntimeEventKind, Scheduler, TaskRecord, TaskStatus, WorkerExecutor,
    WorkerRequest,
};

use sakura_core::heart::HeartTrainer;

struct AllowPolicy;

impl PolicyEvaluator for AllowPolicy {
    fn evaluate(&self, _request: &WorkerRequest) -> PolicyDecision {
        PolicyDecision {
            outcome: DecisionOutcome::Allow,
            reason: DecisionReason::AuthorizedAndFeasible,
            policy_version: "heart-test-v1".to_owned(),
            constraints: Vec::new(),
        }
    }
}

fn scheduler() -> Scheduler {
    Scheduler::new(RuntimeConfig::default(), 8).unwrap()
}

fn run_heart(
    task_id: &str,
    input: &str,
    task_budget: u32,
) -> (String, Vec<sakura_core::RuntimeEvent>, TaskStatus, u32) {
    let mut scheduler = scheduler();
    let mut executor = WorkerExecutor::new();
    let mut sink = InMemoryEventSink::default();
    executor.register(Box::new(HeartTrainer)).unwrap();
    scheduler
        .submit_work(
            TaskRecord::new(task_id, task_budget).unwrap(),
            WorkerRequest::new("model.step", input),
        )
        .unwrap();

    let result = executor.execute_ready(&mut scheduler, &mut sink, &AllowPolicy);
    let output = result[0]
        .result
        .as_ref()
        .expect("heart training should succeed")
        .clone();
    let task = scheduler.task(task_id).unwrap();
    (
        output,
        sink.events().to_vec(),
        task.status(),
        task.steps_used(),
    )
}

#[test]
fn fixed_seed_training_reduces_loss_and_returns_a_valid_prediction() {
    let (output, _, status, _) = run_heart("heart-loss", "seed=7 steps=40", 64);
    let fields = parse_output(&output);

    assert!(fields.loss_after < fields.loss_before);
    assert!((0..=255).contains(&fields.prediction));
    assert_eq!(status, TaskStatus::Completed);
}

#[test]
fn identical_seed_and_step_count_produce_identical_metrics() {
    let (first, _, _, _) = run_heart("heart-repeat-a", "seed=7 steps=40", 64);
    let (second, _, _, _) = run_heart("heart-repeat-b", "seed=7 steps=40", 64);

    assert_eq!(first, second);
}

#[test]
fn registered_heart_worker_executes_model_step_and_emits_lifecycle_events() {
    let (output, events, status, _) = run_heart("heart-events", "seed=7 steps=40", 64);

    assert!(output.starts_with("seed=7 steps=40 loss_before="));
    assert_eq!(status, TaskStatus::Completed);
    assert_eq!(events.len(), 3);
    assert_eq!(events[0].kind, RuntimeEventKind::PolicyEvaluated);
    assert_eq!(events[1].kind, RuntimeEventKind::WorkerStarted);
    assert_eq!(events[2].kind, RuntimeEventKind::TaskCompleted);
    assert_eq!(events[1].task_id, "heart-events");
    assert_eq!(events[1].detail, "heart.trainer");
    assert_eq!(events[2].task_id, "heart-events");
}

#[test]
fn invalid_request_fails_before_consuming_any_training_step() {
    let mut scheduler = scheduler();
    let mut executor = WorkerExecutor::new();
    let mut sink = InMemoryEventSink::default();
    executor.register(Box::new(HeartTrainer)).unwrap();
    scheduler
        .submit_work(
            TaskRecord::new("heart-invalid", 8).unwrap(),
            WorkerRequest::new("model.step", "seed=not-a-number steps=40"),
        )
        .unwrap();

    let results = executor.execute_ready(&mut scheduler, &mut sink, &AllowPolicy);

    assert_eq!(
        results[0].result.as_ref().unwrap_err().code(),
        "heart.invalid_request"
    );
    let task = scheduler.task("heart-invalid").unwrap();
    assert_eq!(task.status(), TaskStatus::Failed);
    assert_eq!(task.steps_used(), 0);
    assert_eq!(
        sink.events().last().unwrap().kind,
        RuntimeEventKind::TaskFailed
    );
}

#[test]
fn scheduler_step_budget_rejects_the_second_training_step() {
    let mut scheduler = scheduler();
    let mut executor = WorkerExecutor::new();
    let mut sink = InMemoryEventSink::default();
    executor.register(Box::new(HeartTrainer)).unwrap();
    scheduler
        .submit_work(
            TaskRecord::new("heart-budget", 1).unwrap(),
            WorkerRequest::new("model.step", "seed=7 steps=2"),
        )
        .unwrap();

    let results = executor.execute_ready(&mut scheduler, &mut sink, &AllowPolicy);

    assert_eq!(
        results[0].result.as_ref().unwrap_err().code(),
        "task.step_budget_exceeded"
    );
    let task = scheduler.task("heart-budget").unwrap();
    assert_eq!(task.status(), TaskStatus::Failed);
    assert_eq!(task.steps_used(), 1);
    assert_eq!(
        sink.events().last().unwrap().kind,
        RuntimeEventKind::TaskFailed
    );
}

struct ParsedOutput {
    loss_before: f64,
    loss_after: f64,
    prediction: u16,
}

fn parse_output(output: &str) -> ParsedOutput {
    let mut fields = output.split_whitespace();
    assert_eq!(fields.next(), Some("seed=7"));
    assert_eq!(fields.next(), Some("steps=40"));

    let loss_before = fields
        .next()
        .unwrap()
        .strip_prefix("loss_before=")
        .unwrap()
        .parse()
        .unwrap();
    let loss_after = fields
        .next()
        .unwrap()
        .strip_prefix("loss_after=")
        .unwrap()
        .parse()
        .unwrap();
    let prediction = fields
        .next()
        .unwrap()
        .strip_prefix("prediction=")
        .unwrap()
        .parse()
        .unwrap();
    assert!(fields.next().is_none());

    ParsedOutput {
        loss_before,
        loss_after,
        prediction,
    }
}
