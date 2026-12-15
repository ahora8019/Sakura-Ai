use std::sync::{
    atomic::{AtomicU32, Ordering},
    Arc,
};

use sakura_core::{
    CapabilityPolicy, DecisionOutcome, DecisionReason, InMemoryEventSink, PolicyEvaluator,
    RuntimeConfig, Scheduler, TaskRecord, TaskStatus, Worker, WorkerDescriptor, WorkerExecutor,
    WorkerFailure, WorkerRequest,
};

fn policy() -> CapabilityPolicy {
    CapabilityPolicy::new(
        "policy-v1",
        vec!["text.transform".to_owned()],
        vec!["file.publish".to_owned()],
        vec!["system.erase".to_owned()],
    )
    .unwrap()
}

#[test]
fn capability_allowlist_matches_exact_capability() {
    let policy = policy();
    let decision = policy.evaluate(&WorkerRequest::new("text.transform", "hello"));

    assert_eq!(decision.outcome, DecisionOutcome::Allow);
    assert_eq!(decision.reason, DecisionReason::CapabilityAllowed);
    assert_eq!(decision.policy_version, "policy-v1");
    assert!(decision.constraints.is_empty());
}

#[test]
fn unknown_capabilities_are_denied_by_default() {
    let decision = policy().evaluate(&WorkerRequest::new("text.generate", "hello"));

    assert_eq!(decision.outcome, DecisionOutcome::Deny);
    assert_eq!(decision.reason, DecisionReason::MissingAuthorization);
}

#[test]
fn explicitly_denied_capabilities_return_security_reason() {
    let decision = policy().evaluate(&WorkerRequest::new("system.erase", "all"));

    assert_eq!(decision.outcome, DecisionOutcome::Deny);
    assert_eq!(decision.reason, DecisionReason::SecurityConstraint);
}

#[test]
fn confirmation_capabilities_pause_instead_of_allowing_execution() {
    let decision = policy().evaluate(&WorkerRequest::new("file.publish", "release"));

    assert_eq!(decision.outcome, DecisionOutcome::NeedsConfirmation);
    assert_eq!(decision.reason, DecisionReason::ConsentRequired);
}

#[test]
fn capability_matching_is_exact_and_case_sensitive() {
    let decision = policy().evaluate(&WorkerRequest::new("Text.Transform", "hello"));

    assert_eq!(decision.outcome, DecisionOutcome::Deny);
    assert_eq!(decision.reason, DecisionReason::MissingAuthorization);
}

#[test]
fn policy_configuration_rejects_empty_version_and_capability() {
    let empty_version = CapabilityPolicy::new("  ", vec![], vec![], vec![]).unwrap_err();
    assert_eq!(empty_version.code(), "policy.empty_version");

    let empty_capability =
        CapabilityPolicy::new("v1", vec!["  ".to_owned()], vec![], vec![]).unwrap_err();
    assert_eq!(empty_capability.code(), "policy.empty_capability");
}

#[test]
fn policy_configuration_rejects_duplicates_and_conflicting_rules() {
    let duplicate = CapabilityPolicy::new(
        "v1",
        vec!["text.transform".to_owned(), "text.transform".to_owned()],
        vec![],
        vec![],
    )
    .unwrap_err();
    assert_eq!(duplicate.code(), "policy.duplicate_capability");

    let conflict = CapabilityPolicy::new(
        "v1",
        vec!["text.transform".to_owned()],
        vec![],
        vec!["text.transform".to_owned()],
    )
    .unwrap_err();
    assert_eq!(conflict.code(), "policy.conflicting_rules");
}

#[test]
fn execute_ready_preflights_fifo_policy_before_leasing_tasks() {
    let policy = CapabilityPolicy::new(
        "policy-v1",
        vec!["text.transform".to_owned()],
        vec!["file.publish".to_owned()],
        vec!["system.erase".to_owned()],
    )
    .unwrap();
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
    let invocations = Arc::new(AtomicU32::new(0));
    executor
        .register(Box::new(CountingWorker(Arc::clone(&invocations))))
        .unwrap();

    for (id, capability) in [
        ("denied-first", "system.erase"),
        ("confirmation-second", "file.publish"),
        ("allowed-third", "text.transform"),
    ] {
        scheduler
            .submit_work(
                TaskRecord::new(id, 2).unwrap(),
                WorkerRequest::new(capability, "payload"),
            )
            .unwrap();
    }

    let results = executor.execute_ready(&mut scheduler, &mut events, &policy);

    assert_eq!(results.len(), 3);
    assert_eq!(
        scheduler.task("denied-first").unwrap().status(),
        TaskStatus::Failed
    );
    assert_eq!(
        scheduler.task("confirmation-second").unwrap().status(),
        TaskStatus::AwaitingConfirmation
    );
    assert_eq!(
        scheduler.task("allowed-third").unwrap().status(),
        TaskStatus::Completed
    );
    for id in ["denied-first", "confirmation-second"] {
        let transitions: Vec<_> = scheduler
            .task(id)
            .unwrap()
            .events()
            .iter()
            .map(|event| event.to)
            .collect();
        assert!(!transitions.contains(&TaskStatus::Running));
    }
    assert_eq!(invocations.load(Ordering::SeqCst), 1);

    let event_kinds: Vec<_> = events
        .events()
        .iter()
        .map(|event| (event.task_id.as_str(), event.kind))
        .collect();
    let allowed_policy = event_kinds
        .iter()
        .position(|event| {
            *event
                == (
                    "allowed-third",
                    sakura_core::RuntimeEventKind::PolicyEvaluated,
                )
        })
        .unwrap();
    let allowed_start = event_kinds
        .iter()
        .position(|event| {
            *event
                == (
                    "allowed-third",
                    sakura_core::RuntimeEventKind::WorkerStarted,
                )
        })
        .unwrap();
    assert!(allowed_policy < allowed_start);
}

struct CountingWorker(Arc<AtomicU32>);

impl Worker for CountingWorker {
    fn descriptor(&self) -> WorkerDescriptor {
        WorkerDescriptor::new(
            "policy-test-worker",
            vec![
                "text.transform".to_owned(),
                "file.publish".to_owned(),
                "system.erase".to_owned(),
            ],
        )
    }

    fn execute(&mut self, request: WorkerRequest) -> Result<String, WorkerFailure> {
        self.0.fetch_add(1, Ordering::SeqCst);
        Ok(format!("executed:{}", request.capability))
    }
}

#[test]
fn capability_policy_controls_real_worker_dispatch_end_to_end() {
    let policy = CapabilityPolicy::new(
        "policy-v1",
        vec!["text.transform".to_owned()],
        vec!["file.publish".to_owned()],
        vec!["system.erase".to_owned()],
    )
    .unwrap();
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
    let invocations = Arc::new(AtomicU32::new(0));
    executor
        .register(Box::new(CountingWorker(Arc::clone(&invocations))))
        .unwrap();
    scheduler
        .submit_work(
            TaskRecord::new("denied", 2).unwrap(),
            WorkerRequest::new("system.erase", "all"),
        )
        .unwrap();
    scheduler
        .submit_work(
            TaskRecord::new("confirmation", 2).unwrap(),
            WorkerRequest::new("file.publish", "release"),
        )
        .unwrap();
    scheduler
        .submit_work(
            TaskRecord::new("allowed", 2).unwrap(),
            WorkerRequest::new("text.transform", "hello"),
        )
        .unwrap();

    let results = executor.execute_ready(&mut scheduler, &mut events, &policy);
    assert_eq!(results.len(), 3);

    let denied = results
        .iter()
        .find(|result| result.task_id == "denied")
        .unwrap();
    let confirmation = results
        .iter()
        .find(|result| result.task_id == "confirmation")
        .unwrap();
    let allowed = results
        .iter()
        .find(|result| result.task_id == "allowed")
        .unwrap();

    assert_eq!(denied.result.as_ref().unwrap_err().code(), "policy.denied");
    assert_eq!(
        scheduler.task("denied").unwrap().status(),
        TaskStatus::Failed
    );
    assert_eq!(
        confirmation.result.as_ref().unwrap_err().code(),
        "policy.needs_confirmation"
    );
    assert_eq!(
        scheduler.task("confirmation").unwrap().status(),
        TaskStatus::AwaitingConfirmation
    );
    assert_eq!(allowed.result, Ok("executed:text.transform".to_owned()));
    assert_eq!(
        scheduler.task("allowed").unwrap().status(),
        TaskStatus::Completed
    );
    assert_eq!(invocations.load(Ordering::SeqCst), 1);
}
