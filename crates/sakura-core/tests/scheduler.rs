use sakura_core::{RuntimeConfig, Scheduler, SchedulerError, TaskRecord, TaskStatus};

fn scheduler(max_running: usize, max_queued: usize) -> Scheduler {
    Scheduler::new(
        RuntimeConfig {
            max_concurrent_tasks: max_running,
            ..RuntimeConfig::default()
        },
        max_queued,
    )
    .unwrap()
}

fn task(id: &str) -> TaskRecord {
    TaskRecord::new(id, 5).unwrap()
}

#[test]
fn dispatch_respects_concurrency_and_preserves_fifo_order() {
    let mut scheduler = scheduler(2, 4);
    for id in ["a", "b", "c"] {
        scheduler.submit(task(id)).unwrap();
    }

    assert_eq!(scheduler.dispatch_ready(), vec!["a", "b"]);
    assert_eq!(scheduler.active_count(), 2);
    assert_eq!(scheduler.queued_count(), 1);

    scheduler.complete("a", "done").unwrap();
    assert_eq!(scheduler.dispatch_ready(), vec!["c"]);
    assert_eq!(scheduler.active_count(), 2);
    assert_eq!(scheduler.task("b").unwrap().status(), TaskStatus::Running);
    assert_eq!(scheduler.task("c").unwrap().status(), TaskStatus::Running);
}

#[test]
fn queue_capacity_applies_backpressure_without_losing_the_task() {
    let mut scheduler = scheduler(1, 1);
    scheduler.submit(task("a")).unwrap();
    scheduler.dispatch_ready();
    scheduler.submit(task("b")).unwrap();

    let rejected = scheduler.submit(task("c")).unwrap_err();
    assert_eq!(rejected.code(), "scheduler.queue_full");
    assert_eq!(scheduler.queued_count(), 1);
    assert_eq!(rejected.into_task().unwrap().id(), "c");
}

#[test]
fn duplicate_task_ids_are_rejected_across_the_scheduler_lifecycle() {
    let mut scheduler = scheduler(1, 2);
    scheduler.submit(task("same")).unwrap();
    assert_eq!(
        scheduler.submit(task("same")).unwrap_err().code(),
        "scheduler.duplicate_task_id"
    );
    scheduler.dispatch_ready();
    scheduler.complete("same", "done").unwrap();
    assert_eq!(
        scheduler.submit(task("same")).unwrap_err().code(),
        "scheduler.duplicate_task_id"
    );
}

#[test]
fn cancellation_releases_capacity_and_records_terminal_state() {
    let mut scheduler = scheduler(1, 2);
    scheduler.submit(task("a")).unwrap();
    scheduler.submit(task("b")).unwrap();
    scheduler.dispatch_ready();

    scheduler.cancel("a", "owner cancelled").unwrap();
    assert_eq!(scheduler.task("a").unwrap().status(), TaskStatus::Cancelled);
    assert_eq!(scheduler.dispatch_ready(), vec!["b"]);
}

#[test]
fn confirmation_releases_slot_and_resume_waits_for_capacity() {
    let mut scheduler = scheduler(1, 2);
    scheduler.submit(task("a")).unwrap();
    scheduler.submit(task("b")).unwrap();
    scheduler.dispatch_ready();

    scheduler\n        .request_confirmation("a", "approval required")\n        .unwrap();
    assert_eq!(
        scheduler.task("a").unwrap().status(),
        TaskStatus::AwaitingConfirmation
    );
    assert_eq!(scheduler.dispatch_ready(), vec!["b"]);

    assert_eq!(
        scheduler.resume("a", "approved").unwrap_err().code(),
        "scheduler.capacity_full"
    );
    scheduler.complete("b", "done").unwrap();
    scheduler.resume("a", "approved").unwrap();
    assert_eq!(scheduler.active_count(), 1);
    assert_eq!(scheduler.task("a").unwrap().status(), TaskStatus::Running);
}

#[test]
fn task_budget_exhaustion_can_be_failed_through_scheduler() {
    let mut scheduler = scheduler(1, 1);
    scheduler\n        .submit(TaskRecord::new("limited", 1).unwrap())\n        .unwrap();
    scheduler.dispatch_ready();
    scheduler.consume_step("limited").unwrap();
    assert_eq!(
        scheduler.consume_step("limited").unwrap_err().code(),
        "task.step_budget_exceeded"
    );

    scheduler.fail("limited", "step budget exhausted").unwrap();
    assert_eq!(\n        scheduler.task("limited").unwrap().status(),\n        TaskStatus::Failed\n    );
    assert_eq!(scheduler.active_count(), 0);
}

#[test]
fn scheduler_rejects_zero_queue_capacity() {
    let result = Scheduler::new(RuntimeConfig::default(), 0);
    assert_eq!(result.unwrap_err().code(), "scheduler.zero_queue_capacity");
}

#[test]
fn invalid_runtime_configuration_is_rejected() {
    let config = RuntimeConfig {
        max_concurrent_tasks: 0,
        ..RuntimeConfig::default()
    };
    assert_eq!(
        Scheduler::new(config, 2).unwrap_err().code(),
        "config.zero_concurrency"
    );
}

#[test]
fn task_records_remain_inspectable_after_completion() {
    let mut scheduler = scheduler(1, 1);
    scheduler.submit(task("retained")).unwrap();
    scheduler.dispatch_ready();
    scheduler.complete("retained", "validated").unwrap();

    let record = scheduler.task("retained").unwrap();
    assert_eq!(record.status(), TaskStatus::Completed);
    assert_eq!(record.events().last().unwrap().reason, "validated");
}

#[test]
fn scheduler_error_is_typed_and_preserves_rejected_task() {
    let mut scheduler = scheduler(1, 1);
    scheduler.submit(task("active")).unwrap();
    scheduler.dispatch_ready();
    scheduler.submit(task("queued")).unwrap();
    let error: SchedulerError = scheduler.submit(task("blocked")).unwrap_err();
    assert_eq!(error.code(), "scheduler.queue_full");
    assert!(error.into_task().is_some());
}
