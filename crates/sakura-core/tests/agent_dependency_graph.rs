use sakura_core::{
    Agent, AgentDependency, AgentDescriptor, AgentExecutor, AgentPlan, AgentPlanGraph, AgentStep,
    AgentTask, RuntimeConfig, Scheduler, WorkerRequest,
};

struct GraphAgent {
    dependencies: Vec<AgentDependency>,
}

impl Agent for GraphAgent {
    fn descriptor(&self) -> AgentDescriptor {
        AgentDescriptor {
            id: "agent.graph".to_owned(),
            version: "1.0.0".to_owned(),
            capabilities: vec!["graph.run".to_owned()],
        }
    }

    fn plan(&self, _task: &AgentTask) -> AgentPlan {
        AgentPlan {
            agent_id: "agent.graph".to_owned(),
            agent_version: "1.0.0".to_owned(),
            steps: vec![
                AgentStep {
                    task_id: "step-a".to_owned(),
                    max_steps: 1,
                    request: WorkerRequest::new("work.a", "a"),
                },
                AgentStep {
                    task_id: "step-b".to_owned(),
                    max_steps: 1,
                    request: WorkerRequest::new("work.b", "b"),
                },
                AgentStep {
                    task_id: "step-c".to_owned(),
                    max_steps: 1,
                    request: WorkerRequest::new("work.c", "c"),
                },
            ],
        }
    }

    fn plan_graph(&self, task: &AgentTask) -> AgentPlanGraph {
        AgentPlanGraph {
            plan: self.plan(task),
            dependencies: self.dependencies.clone(),
        }
    }
}

fn scheduler() -> Scheduler {
    Scheduler::new(RuntimeConfig::default(), 8).unwrap()
}

fn submit(dependencies: Vec<AgentDependency>) -> Result<AgentPlan, String> {
    AgentExecutor::new()
        .plan_and_submit(
            &GraphAgent { dependencies },
            &AgentTask {
                capability: "graph.run".to_owned(),
            },
            &mut scheduler(),
        )
        .map_err(|error| error.code().to_owned())
}

#[test]
fn accepts_a_valid_dependency_dag() {
    let result = submit(vec![
        AgentDependency::new("step-b", "step-a"),
        AgentDependency::new("step-c", "step-a"),
        AgentDependency::new("step-c", "step-b"),
    ]);

    assert!(result.is_ok());
}

#[test]
fn rejects_dependencies_that_reference_missing_steps() {
    assert_eq!(
        submit(vec![AgentDependency::new("step-b", "missing")]).unwrap_err(),
        "agent.missing_dependency"
    );
}

#[test]
fn rejects_self_dependencies() {
    assert_eq!(
        submit(vec![AgentDependency::new("step-a", "step-a")]).unwrap_err(),
        "agent.self_dependency"
    );
}

#[test]
fn rejects_dependency_cycles() {
    assert_eq!(
        submit(vec![
            AgentDependency::new("step-a", "step-b"),
            AgentDependency::new("step-b", "step-c"),
            AgentDependency::new("step-c", "step-a"),
        ])
        .unwrap_err(),
        "agent.dependency_cycle"
    );
}

#[test]
fn rejects_duplicate_dependency_edges() {
    assert_eq!(
        submit(vec![
            AgentDependency::new("step-b", "step-a"),
            AgentDependency::new("step-b", "step-a"),
        ])
        .unwrap_err(),
        "agent.duplicate_dependency"
    );
}

#[test]
fn scheduler_dispatches_each_step_only_after_its_prerequisites_complete() {
    let mut scheduler = scheduler();
    AgentExecutor::new()
        .plan_and_submit(
            &GraphAgent {
                dependencies: vec![
                    AgentDependency::new("step-b", "step-a"),
                    AgentDependency::new("step-c", "step-b"),
                ],
            },
            &AgentTask {
                capability: "graph.run".to_owned(),
            },
            &mut scheduler,
        )
        .unwrap();

    assert_eq!(scheduler.dispatch_ready(), vec!["step-a"]);
    scheduler
        .complete("step-a", "test prerequisite complete")
        .unwrap();
    assert_eq!(scheduler.dispatch_ready(), vec!["step-b"]);
    scheduler
        .complete("step-b", "test prerequisite complete")
        .unwrap();
    assert_eq!(scheduler.dispatch_ready(), vec!["step-c"]);
}

#[test]
fn failed_prerequisite_blocks_dependent_step() {
    let mut scheduler = scheduler();
    AgentExecutor::new()
        .plan_and_submit(
            &GraphAgent {
                dependencies: vec![AgentDependency::new("step-b", "step-a")],
            },
            &AgentTask {
                capability: "graph.run".to_owned(),
            },
            &mut scheduler,
        )
        .unwrap();

    assert_eq!(
        scheduler.dispatch_ready(),
        vec!["step-a", "step-c"]
    );
    scheduler.fail("step-a", "simulated failure").unwrap();
    assert_eq!(scheduler.fail_blocked_dependencies(), vec!["step-b"]);
    assert_eq!(
        scheduler.task("step-b").unwrap().status(),
        sakura_core::TaskStatus::Failed
    );
}

#[test]
fn failure_propagates_through_the_entire_dependent_chain() {
    let mut scheduler = scheduler();
    AgentExecutor::new()
        .plan_and_submit(
            &GraphAgent {
                dependencies: vec![
                    AgentDependency::new("step-b", "step-a"),
                    AgentDependency::new("step-c", "step-b"),
                ],
            },
            &AgentTask {
                capability: "graph.run".to_owned(),
            },
            &mut scheduler,
        )
        .unwrap();

    assert_eq!(scheduler.dispatch_ready(), vec!["step-a"]);
    scheduler.fail("step-a", "simulated failure").unwrap();
    assert_eq!(
        scheduler.fail_blocked_dependencies(),
        vec!["step-b", "step-c"]
    );
}
