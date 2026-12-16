//! Specialist agent contracts and orchestration.

use crate::scheduler::{Scheduler, SchedulerError};
use crate::task::TaskRecord;
use crate::worker_request::WorkerRequest;

/// Stable identity and advertised capabilities for one specialist agent.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AgentDescriptor {
    pub id: String,
    pub version: String,
    pub capabilities: Vec<String>,
}

/// A task-routing hint expressed as one exact capability identifier.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AgentTask {
    pub capability: String,
}

/// One bounded worker invocation proposed by an agent.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AgentStep {
    pub task_id: String,
    pub max_steps: u32,
    pub request: WorkerRequest,
}

/// A complete, versioned plan returned by one specialist agent.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AgentPlan {
    pub agent_id: String,
    pub agent_version: String,
    pub steps: Vec<AgentStep>,
}

/// One directed edge: `step_id` cannot run until `depends_on` completes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AgentDependency {
    pub step_id: String,
    pub depends_on: String,
}

impl AgentDependency {
    #[must_use]
    pub fn new(step_id: impl Into<String>, depends_on: impl Into<String>) -> Self {
        Self {
            step_id: step_id.into(),
            depends_on: depends_on.into(),
        }
    }
}

/// A plan plus its explicit dependency edges.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AgentPlanGraph {
    pub plan: AgentPlan,
    pub dependencies: Vec<AgentDependency>,
}

/// Maximum number of worker invocations accepted in one agent plan.
pub const MAX_AGENT_PLAN_STEPS: usize = 32;

/// Contract implemented by a specialist agent.
///
/// The default matcher uses exact capability identifiers. Planning is
/// deterministic for a given task and agent version; plans are validated and
/// atomically submitted before any worker can be dispatched.
pub trait Agent {
    fn descriptor(&self) -> AgentDescriptor;

    fn can_handle(&self, task: &AgentTask) -> bool {
        self.descriptor()
            .capabilities
            .iter()
            .any(|capability| capability == &task.capability)
    }

    fn plan(&self, task: &AgentTask) -> AgentPlan;

    /// Return a dependency graph. Existing agents remain compatible and default
    /// to independent steps until they explicitly declare dependency edges.
    fn plan_graph(&self, task: &AgentTask) -> AgentPlanGraph {
        AgentPlanGraph {
            plan: self.plan(task),
            dependencies: Vec::new(),
        }
    }
}

/// A rejected agent plan or orchestration operation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AgentError {
    UnsupportedTask,
    InvalidAgentIdentity,
    AgentIdentityMismatch,
    EmptyPlan,
    PlanTooLarge {
        limit: usize,
        actual: usize,
    },
    EmptyTaskId,
    DuplicateTaskId {
        id: String,
    },
    ZeroStepBudget {
        id: String,
    },
    MissingDependency {
        task_id: String,
        dependency_id: String,
    },
    SelfDependency {
        id: String,
    },
    DuplicateDependency {
        task_id: String,
        dependency_id: String,
    },
    DependencyCycle,
    Scheduler(SchedulerError),
}

impl AgentError {
    #[must_use]
    pub const fn code(&self) -> &'static str {
        match self {
            Self::UnsupportedTask => "agent.unsupported_task",
            Self::InvalidAgentIdentity => "agent.invalid_identity",
            Self::AgentIdentityMismatch => "agent.identity_mismatch",
            Self::EmptyPlan => "agent.empty_plan",
            Self::PlanTooLarge { .. } => "agent.plan_too_large",
            Self::EmptyTaskId => "agent.empty_task_id",
            Self::DuplicateTaskId { .. } => "agent.duplicate_task_id",
            Self::ZeroStepBudget { .. } => "agent.zero_step_budget",
            Self::MissingDependency { .. } => "agent.missing_dependency",
            Self::SelfDependency { .. } => "agent.self_dependency",
            Self::DuplicateDependency { .. } => "agent.duplicate_dependency",
            Self::DependencyCycle => "agent.dependency_cycle",
            Self::Scheduler(SchedulerError::BatchQueueFull { .. }) => "agent.scheduler_queue_full",
            Self::Scheduler(_) => "agent.scheduler_rejected_plan",
        }
    }
}

/// Validates and atomically submits plans from specialist agents.
#[derive(Debug, Default, Clone, Copy)]
pub struct AgentExecutor;

impl AgentExecutor {
    #[must_use]
    pub const fn new() -> Self {
        Self
    }

    /// Ask an agent for a plan, validate its identity and bounds, then submit
    /// every step atomically. No task is queued if any validation fails.
    pub fn plan_and_submit(
        &self,
        agent: &impl Agent,
        task: &AgentTask,
        scheduler: &mut Scheduler,
    ) -> Result<AgentPlan, AgentError> {
        if !agent.can_handle(task) {
            return Err(AgentError::UnsupportedTask);
        }

        let descriptor = agent.descriptor();
        if descriptor.id.trim().is_empty() || descriptor.version.trim().is_empty() {
            return Err(AgentError::InvalidAgentIdentity);
        }

        let graph = agent.plan_graph(task);
        let plan = graph.plan;
        if plan.agent_id != descriptor.id || plan.agent_version != descriptor.version {
            return Err(AgentError::AgentIdentityMismatch);
        }
        if plan.steps.is_empty() {
            return Err(AgentError::EmptyPlan);
        }
        if plan.steps.len() > MAX_AGENT_PLAN_STEPS {
            return Err(AgentError::PlanTooLarge {
                limit: MAX_AGENT_PLAN_STEPS,
                actual: plan.steps.len(),
            });
        }

        Self::validate_dependencies(&plan, &graph.dependencies)?;

        let mut seen = std::collections::BTreeSet::new();
        let mut batch = Vec::with_capacity(plan.steps.len());
        for step in &plan.steps {
            if step.task_id.trim().is_empty() {
                return Err(AgentError::EmptyTaskId);
            }
            if !seen.insert(step.task_id.clone()) {
                return Err(AgentError::DuplicateTaskId {
                    id: step.task_id.clone(),
                });
            }
            if step.max_steps == 0 {
                return Err(AgentError::ZeroStepBudget {
                    id: step.task_id.clone(),
                });
            }
            batch.push((
                TaskRecord::new(&step.task_id, step.max_steps)
                    .map_err(|error| AgentError::Scheduler(SchedulerError::Task(error)))?,
                step.request.clone(),
            ));
        }

        let mut dependency_map: std::collections::BTreeMap<String, Vec<String>> =
            std::collections::BTreeMap::new();
        for edge in &graph.dependencies {
            dependency_map
                .entry(edge.step_id.clone())
                .or_default()
                .push(edge.depends_on.clone());
        }

        scheduler
            .submit_work_batch_with_dependencies(batch, dependency_map)
            .map_err(AgentError::Scheduler)?;
        Ok(plan)
    }

    fn validate_dependencies(
        plan: &AgentPlan,
        dependencies: &[AgentDependency],
    ) -> Result<(), AgentError> {
        use std::collections::{BTreeMap, BTreeSet, VecDeque};

        let step_ids: BTreeSet<&str> = plan
            .steps
            .iter()
            .map(|step| step.task_id.as_str())
            .collect();
        let mut edges = BTreeSet::new();
        let mut indegree: BTreeMap<&str, usize> = step_ids.iter().map(|id| (*id, 0)).collect();
        let mut outgoing: BTreeMap<&str, Vec<&str>> = BTreeMap::new();

        for edge in dependencies {
            if !step_ids.contains(edge.step_id.as_str()) {
                return Err(AgentError::MissingDependency {
                    task_id: edge.step_id.clone(),
                    dependency_id: edge.depends_on.clone(),
                });
            }
            if !step_ids.contains(edge.depends_on.as_str()) {
                return Err(AgentError::MissingDependency {
                    task_id: edge.step_id.clone(),
                    dependency_id: edge.depends_on.clone(),
                });
            }
            if edge.step_id == edge.depends_on {
                return Err(AgentError::SelfDependency {
                    id: edge.step_id.clone(),
                });
            }
            if !edges.insert((edge.step_id.as_str(), edge.depends_on.as_str())) {
                return Err(AgentError::DuplicateDependency {
                    task_id: edge.step_id.clone(),
                    dependency_id: edge.depends_on.clone(),
                });
            }
            *indegree
                .get_mut(edge.step_id.as_str())
                .expect("validated step") += 1;
            outgoing
                .entry(edge.depends_on.as_str())
                .or_default()
                .push(edge.step_id.as_str());
        }

        let mut ready: VecDeque<&str> = indegree
            .iter()
            .filter_map(|(id, count)| (*count == 0).then_some(*id))
            .collect();
        let mut visited = 0usize;
        while let Some(id) = ready.pop_front() {
            visited += 1;
            if let Some(children) = outgoing.get(id) {
                for child in children {
                    let count = indegree.get_mut(child).expect("validated step");
                    *count -= 1;
                    if *count == 0 {
                        ready.push_back(child);
                    }
                }
            }
        }

        if visited != step_ids.len() {
            return Err(AgentError::DependencyCycle);
        }
        Ok(())
    }
}

#[cfg(test)]
mod agent_contract_tests {
    use super::{Agent, AgentDescriptor, AgentPlan, AgentStep, AgentTask, WorkerRequest};

    struct CodingAgent;

    impl Agent for CodingAgent {
        fn descriptor(&self) -> AgentDescriptor {
            AgentDescriptor {
                id: "coding".to_owned(),
                version: "0.1.0".to_owned(),
                capabilities: vec!["code.review".to_owned(), "code.generate".to_owned()],
            }
        }

        fn plan(&self, task: &AgentTask) -> AgentPlan {
            AgentPlan {
                agent_id: "coding".to_owned(),
                agent_version: "0.1.0".to_owned(),
                steps: vec![AgentStep {
                    task_id: format!("coding-{}", task.capability),
                    max_steps: 1,
                    request: WorkerRequest::new(task.capability.clone(), "review request"),
                }],
            }
        }
    }

    #[test]
    fn agent_matches_only_an_exactly_declared_capability() {
        let agent = CodingAgent;

        assert!(agent.can_handle(&AgentTask {
            capability: "code.review".to_owned(),
        }));
        assert!(!agent.can_handle(&AgentTask {
            capability: "code".to_owned(),
        }));
        assert!(!agent.can_handle(&AgentTask {
            capability: "video.edit".to_owned(),
        }));
    }

    #[test]
    fn agent_descriptor_exposes_stable_identity_and_version() {
        let descriptor = CodingAgent.descriptor();

        assert_eq!(descriptor.id, "coding");
        assert_eq!(descriptor.version, "0.1.0");
        assert_eq!(descriptor.capabilities.len(), 2);
    }
}
