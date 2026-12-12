use sakura_core::{TaskRecord, TaskStatus};

fn task() -> TaskRecord {
    TaskRecord::new("task-001", 3).unwrap()
}

#[test]
fn task_moves_through_queue_and_execution_to_completion() {
    let mut task = task();
    assert_eq!(task.status(), TaskStatus::Created);
    task.queue("accepted").unwrap();
    task.start("worker-1").unwrap();
    task.consume_step().unwrap();
    task.complete("result validated").unwrap();

    assert_eq!(task.status(), TaskStatus::Completed);
    assert_eq!(task.events().len(), 3);
    assert_eq!(task.events()[2].sequence, 3);
}

#[test]
fn task_can_pause_for_confirmation_and_resume() {
    let mut task = task();
    task.queue("accepted").unwrap();
    task.start("worker-1").unwrap();
    task.request_confirmation("external publication").unwrap();
    assert_eq!(task.status(), TaskStatus::AwaitingConfirmation);
    task.resume("owner approved").unwrap();
    assert_eq!(task.status(), TaskStatus::Running);
}

#[test]
fn cancellation_is_allowed_before_or_during_execution() {
    let mut created = task();
    created.cancel("cancelled before queue").unwrap();
    assert_eq!(created.status(), TaskStatus::Cancelled);

    let mut running = task();
    running.queue("accepted").unwrap();
    running.start("worker-1").unwrap();
    running.cancel("owner cancelled").unwrap();
    assert_eq!(running.status(), TaskStatus::Cancelled);
}

#[test]
fn terminal_tasks_cannot_be_restarted_or_modified() {
    let mut task = task();
    task.queue("accepted").unwrap();
    task.start("worker-1").unwrap();
    task.complete("done").unwrap();

    assert_eq!(
        task.start("again").unwrap_err().code(),
        "task.invalid_transition"
    );
    assert_eq!(task.status(), TaskStatus::Completed);
}

#[test]
fn task_cannot_complete_before_it_is_running() {
    let mut task = task();
    assert_eq!(
        task.complete("too early").unwrap_err().code(),
        "task.invalid_transition"
    );
}

#[test]
fn step_budget_is_enforced_without_overcounting() {
    let mut task = task();
    task.queue("accepted").unwrap();
    task.start("worker-1").unwrap();
    task.consume_step().unwrap();
    task.consume_step().unwrap();
    task.consume_step().unwrap();

    assert_eq!(
        task.consume_step().unwrap_err().code(),
        "task.step_budget_exceeded"
    );
    assert_eq!(task.steps_used(), 3);
}

#[test]
fn task_rejects_empty_identity_and_zero_budget() {
    assert_eq!(TaskRecord::new("", 3).unwrap_err().code(), "task.empty_id");
    assert_eq!(
        TaskRecord::new("task-002", 0).unwrap_err().code(),
        "task.zero_step_budget"
    );
}

#[test]
fn audit_event_sequence_is_monotonic_and_records_reasons() {
    let mut task = task();
    task.queue("accepted by scheduler").unwrap();
    task.start("assigned to worker").unwrap();

    assert_eq!(task.events()[0].sequence, 1);
    assert_eq!(task.events()[0].reason, "accepted by scheduler");
    assert_eq!(task.events()[1].sequence, 2);
    assert_eq!(task.events()[1].reason, "assigned to worker");
}
