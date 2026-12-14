use sakura_core::{
    Agent, AgentDescriptor, AgentExecutor, AgentPlan, AgentStep, AgentTask, CapabilityPolicy,
    InMemoryEventSink, RuntimeConfig, Scheduler, TaskStatus, Worker, WorkerDescriptor,
    WorkerExecutor, WorkerFailure, WorkerRequest,
};

struct TwoStepAgent;

impl Agent for TwoStepAgent {
    fn descriptor(&self) -> AgentDescriptor {
        AgentDescriptor {
            id: "agent.pipeline".to_owned(),
            version: "1.0.0".to_owned(),
            capabilities: vec!["pipeline.run".to_owned()],
        }
    }

    fn plan(&self, task: &AgentTask) -> AgentPlan {
        AgentPlan {
            agent_id: "agent.pipeline".to_owned(),
            agent_version: "1.0.0".to_owned(),
            steps: vec![
                AgentStep {
                    task_id: format!("{}-prepare", task.capability),
                    max_steps: 3,
                    request: WorkerRequest::new("text.prepare", "raw"),
                },
                AgentStep {
                    task_id: format!("{}-publish", task.capability),
                    max_steps: 2,
                    request: WorkerRequest::new("file.publish", "prepared"),
                },
            ],
        }
    }
}

fn scheduler(max_queued: usize) -> Scheduler {
    Scheduler::new(RuntimeConfig::default(), max_queued).unwrap()
}

#[test]
fn agent_plan_is_submitted_as_a_complete_fifo_batch() {
    let mut scheduler = scheduler(4);
    let agent = AgentExecutor::new();

    let plan = agent
        .plan_and_submit(
            &TwoStepAgent,
            &AgentTask {
                capability: "pipeline.run".to_owned(),
            },
            &mut scheduler,
        )
        .unwrap();

    assert_eq!(plan.steps.len(), 2);
    assert_eq!(scheduler.queued_count(), 2);
    assert_eq!(
        scheduler.queued_task_ids(),
        vec!["pipeline.run-prepare", "pipeline.run-publish"]
    );
    assert_eq!(
        scheduler
            .work_request("pipeline.run-prepare")
            .unwrap()
            .capability,
        "text.prepare"
    );
    assert_eq!(
        scheduler
            .work_request("pipeline.run-publish")
            .unwrap()
            .input,
        "prepared"
    );
}

#[test]
fn agent_plan_submission_is_atomic_when_queue_capacity_is_insufficient() {
    let mut scheduler = scheduler(1);
    let agent = AgentExecutor::new();

    let error = agent
        .plan_and_submit(
            &TwoStepAgent,
            &AgentTask {
                capability: "pipeline.run".to_owned(),
            },
            &mut scheduler,
        )
        .unwrap_err();

    assert_eq!(error.code(), "agent.scheduler_queue_full");
    assert_eq!(scheduler.queued_count(), 0);
    assert!(scheduler.task("pipeline.run-prepare").is_none());
    assert!(scheduler.task("pipeline.run-publish").is_none());
}

#[test]
fn invalid_agent_plan_is_rejected_without_partial_scheduler_mutation() {
    struct DuplicatePlanAgent;

    impl Agent for DuplicatePlanAgent {
        fn descriptor(&self) -> AgentDescriptor {
            AgentDescriptor {
                id: "agent.duplicate".to_owned(),
                version: "1.0".to_owned(),
                capabilities: vec!["pipeline.run".to_owned()],
            }
        }

        fn plan(&self, _task: &AgentTask) -> AgentPlan {
            AgentPlan {
                agent_id: "agent.duplicate".to_owned(),
                agent_version: "1.0".to_owned(),
                steps: vec![
                    AgentStep {
                        task_id: "same".to_owned(),
                        max_steps: 1,
                        request: WorkerRequest::new("text.prepare", "a"),
                    },
                    AgentStep {
                        task_id: "same".to_owned(),
                        max_steps: 1,
                        request: WorkerRequest::new("text.prepare", "b"),
                    },
                ],
            }
        }
    }

    let mut scheduler = scheduler(4);
    let error = AgentExecutor::new()
        .plan_and_submit(
            &DuplicatePlanAgent,
            &AgentTask {
                capability: "pipeline.run".to_owned(),
            },
            &mut scheduler,
        )
        .unwrap_err();

    assert_eq!(error.code(), "agent.duplicate_task_id");
    assert_eq!(scheduler.queued_count(), 0);
}

struct MultiCapabilityWorker;

impl Worker for MultiCapabilityWorker {
    fn descriptor(&self) -> WorkerDescriptor {
        WorkerDescriptor::new(
            "pipeline-worker",
            vec!["text.prepare".to_owned(), "file.publish".to_owned()],
        )
    }

    fn execute(&mut self, request: WorkerRequest) -> Result<String, WorkerFailure> {
        Ok(format!("done:{}", request.capability))
    }
}

#[test]
fn every_agent_step_is_independently_policy_gated_before_execution() {
    let mut scheduler = scheduler(4);
    AgentExecutor::new()
        .plan_and_submit(
            &TwoStepAgent,
            &AgentTask {
                capability: "pipeline.run".to_owned(),
            },
            &mut scheduler,
        )
        .unwrap();

    let policy = CapabilityPolicy::new(
        "agent-policy-v1",
        vec!["text.prepare".to_owned()],
        vec![],
        vec!["file.publish".to_owned()],
    )
    .unwrap();
    let mut workers = WorkerExecutor::new();
    workers.register(Box::new(MultiCapabilityWorker)).unwrap();
    let mut events = InMemoryEventSink::default();

    let results = workers.execute_ready(&mut scheduler, &mut events, &policy);

    assert_eq!(results.len(), 2);
    assert_eq!(
        scheduler.task("pipeline.run-prepare").unwrap().status(),
        TaskStatus::Completed
    );
    assert_eq!(
        scheduler.task("pipeline.run-publish").unwrap().status(),
        TaskStatus::Failed
    );
    assert_eq!(
        results
            .iter()
            .find(|result| result.task_id == "pipeline.run-publish")
            .unwrap()
            .result
            .as_ref()
            .unwrap_err()
            .code(),
        "policy.denied"
    );
    assert!(events.events().iter().any(|event| {
        event.task_id == "pipeline.run-publish"
            && event.kind == sakura_core::RuntimeEventKind::PolicyEvaluated
    }));
}
