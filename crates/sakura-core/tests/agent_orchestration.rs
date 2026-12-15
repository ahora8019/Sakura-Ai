use sakura_core::{
    Agent, AgentDescriptor, AgentExecutor, AgentPlan, AgentStep, AgentTask, CapabilityPolicy,
    InMemoryEventSink, RuntimeConfig, Scheduler, StepOutputBinding, TaskStatus, Worker,
    WorkerDescriptor, WorkerExecutor, WorkerFailure, WorkerRequest,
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

struct OutputBindingAgent {
    declare_dependency: bool,
    max_output_bytes: usize,
}

impl Agent for OutputBindingAgent {
    fn descriptor(&self) -> AgentDescriptor {
        AgentDescriptor {
            id: "agent.dataflow".to_owned(),
            version: "1.0.0".to_owned(),
            capabilities: vec!["pipeline.dataflow".to_owned()],
        }
    }

    fn plan(&self, _task: &AgentTask) -> AgentPlan {
        AgentPlan {
            agent_id: "agent.dataflow".to_owned(),
            agent_version: "1.0.0".to_owned(),
            steps: vec![
                AgentStep {
                    task_id: "flow-prepare".to_owned(),
                    max_steps: 2,
                    request: WorkerRequest::new("text.prepare", "original prompt"),
                },
                AgentStep {
                    task_id: "flow-consume".to_owned(),
                    max_steps: 2,
                    request: WorkerRequest::new("text.consume", "placeholder must be replaced"),
                },
            ],
        }
    }

    fn plan_graph(&self, task: &AgentTask) -> sakura_core::AgentPlanGraph {
        let mut graph = sakura_core::AgentPlanGraph {
            plan: self.plan(task),
            dependencies: Vec::new(),
        };
        if self.declare_dependency {
            graph.dependencies.push(sakura_core::AgentDependency::new(
                "flow-consume",
                "flow-prepare",
            ));
        }
        graph
    }

    fn output_bindings(&self, _task: &AgentTask) -> Vec<StepOutputBinding> {
        vec![StepOutputBinding::new(
            "flow-prepare",
            "flow-consume",
            self.max_output_bytes,
        )]
    }
}

struct DataFlowWorker;

impl Worker for DataFlowWorker {
    fn descriptor(&self) -> WorkerDescriptor {
        WorkerDescriptor::new(
            "dataflow-worker",
            vec!["text.prepare".to_owned(), "text.consume".to_owned()],
        )
    }

    fn execute(&mut self, request: WorkerRequest) -> Result<String, WorkerFailure> {
        match request.capability.as_str() {
            "text.prepare" => Ok("prepared:content".to_owned()),
            "text.consume" => Ok(format!("consumed:{}", request.input)),
            _ => Err(WorkerFailure::new(
                "test.unsupported",
                "unsupported capability",
            )),
        }
    }
}

fn dataflow_policy() -> CapabilityPolicy {
    CapabilityPolicy::new(
        "dataflow-policy-v1",
        vec!["text.prepare".to_owned(), "text.consume".to_owned()],
        vec![],
        vec![],
    )
    .unwrap()
}

#[test]
fn dependent_agent_step_receives_bounded_predecessor_text_output() {
    let mut scheduler = scheduler(8);
    let agent = OutputBindingAgent {
        declare_dependency: true,
        max_output_bytes: 64,
    };
    AgentExecutor::new()
        .plan_and_submit(
            &agent,
            &AgentTask {
                capability: "pipeline.dataflow".to_owned(),
            },
            &mut scheduler,
        )
        .unwrap();

    let mut executor = WorkerExecutor::new();
    executor.register(Box::new(DataFlowWorker)).unwrap();
    let mut events = InMemoryEventSink::default();
    let policy = dataflow_policy();

    let first = executor.execute_ready(&mut scheduler, &mut events, &policy);
    assert_eq!(first.len(), 1);
    assert_eq!(first[0].task_id, "flow-prepare");
    assert_eq!(first[0].result.as_deref(), Ok("prepared:content"));
    assert_eq!(scheduler.retained_output_bytes(), "prepared:content".len());
    assert_eq!(
        scheduler.task("flow-consume").unwrap().status(),
        TaskStatus::Queued
    );

    let second = executor.execute_ready(&mut scheduler, &mut events, &policy);
    assert_eq!(second.len(), 1);
    assert_eq!(second[0].task_id, "flow-consume");
    assert_eq!(second[0].result.as_deref(), Ok("consumed:prepared:content"));
    assert_eq!(scheduler.retained_output_bytes(), 0);
    assert_eq!(
        scheduler.task("flow-consume").unwrap().status(),
        TaskStatus::Completed
    );
}

#[test]
fn oversized_step_output_fails_closed_and_blocks_dependent_work() {
    let mut scheduler = scheduler(8);
    let agent = OutputBindingAgent {
        declare_dependency: true,
        max_output_bytes: 5,
    };
    AgentExecutor::new()
        .plan_and_submit(
            &agent,
            &AgentTask {
                capability: "pipeline.dataflow".to_owned(),
            },
            &mut scheduler,
        )
        .unwrap();

    let mut executor = WorkerExecutor::new();
    executor.register(Box::new(DataFlowWorker)).unwrap();
    let mut events = InMemoryEventSink::default();
    let policy = dataflow_policy();

    let first = executor.execute_ready(&mut scheduler, &mut events, &policy);
    assert_eq!(first.len(), 1);
    assert_eq!(
        first[0].result.as_ref().unwrap_err().code(),
        "scheduler.step_output_too_large"
    );
    assert_eq!(
        scheduler.task("flow-prepare").unwrap().status(),
        TaskStatus::Failed
    );
    assert_eq!(scheduler.retained_output_bytes(), 0);

    let second = executor.execute_ready(&mut scheduler, &mut events, &policy);
    assert_eq!(second.len(), 1);
    assert_eq!(
        scheduler.task("flow-consume").unwrap().status(),
        TaskStatus::Failed
    );
}

#[test]
fn output_binding_without_matching_dependency_is_rejected_atomically() {
    let mut scheduler = scheduler(8);
    let agent = OutputBindingAgent {
        declare_dependency: false,
        max_output_bytes: 64,
    };
    let error = AgentExecutor::new()
        .plan_and_submit(
            &agent,
            &AgentTask {
                capability: "pipeline.dataflow".to_owned(),
            },
            &mut scheduler,
        )
        .unwrap_err();

    assert_eq!(error.code(), "agent.scheduler_rejected_plan");
    assert_eq!(scheduler.queued_count(), 0);
    assert!(scheduler.task("flow-prepare").is_none());
    assert!(scheduler.task("flow-consume").is_none());
}
