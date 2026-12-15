//! Foundational contracts and runtime primitives for Sakura AI.

pub mod authority_store;
pub mod config;
pub mod dataset;
pub mod dataset_import;
pub mod dataset_quality;
pub mod dataset_store;
pub mod event_store;
pub mod executor;
pub mod generation;
pub mod heart;
pub mod integration;
pub mod learning;
pub mod model_backend;
pub mod model_package;
pub mod prompt_format;
pub mod policy;
pub mod prompt_format;
pub mod process_worker;
pub mod provenance_registry;
pub mod publication;
pub mod scheduler;
pub mod session_context;
pub mod task;
pub mod tokenizer;

pub use authority_store::{
    AuthorityStoreError, HmacReviewerAuthenticator, ReviewerAuthError, ReviewerDecisionAudit,
    ReviewerKeyResolver, ReviewerProof, SqliteAuthorityStore,
};
pub use config::{ConfigError, LogLevel, RuntimeConfig, MIN_MEMORY_BYTES};
pub use dataset::{
    training_payload_sha256, DatasetArtifact, DatasetBuilder, DatasetConfig, DatasetError,
    DatasetManifest, DatasetSplit, TrainingExample,
};
pub use dataset_import::{
    DatasetImportError, DatasetImportOptions, DatasetImporter, ProvenanceResolutionError,
    PublishedTrajectoryResolver, DATASET_IMPORT_SCHEMA_VERSION,
};
pub use dataset_quality::{
    CrossSplitCollision, DatasetQualityDecision, DatasetQualityError, DatasetQualityReport,
    DatasetQualityService, DatasetSplitQuality,
};
pub use dataset_store::{DatasetStore, DatasetStoreError, DEFAULT_MAX_JSONL_RECORD_BYTES};
pub use event_store::{EventStoreError, FileEventStore};
pub use executor::{
    CancellationToken, EventSink, EventSinkError, InMemoryEventSink, RuntimeEvent,
    RuntimeEventKind, Worker, WorkerDescriptor, WorkerExecution, WorkerExecutor, WorkerFailure,
    WorkerRegistryError, WorkerRequest,
};
pub use generation::{GenerationError, GenerationResult, GenerationRunner, GenerationStopReason};
pub use heart::HeartTrainer;
pub use learning::{
    EligibilityStatus, GovernanceAssessment, GovernanceStatus, LearningError, PublishedTrajectory,
    PublishedTrajectoryError, QualityStatus, TrajectoryCandidate,
};
pub use model_backend::{ModelBackend, ModelDescriptor, ModelError, ModelOutput, ModelRunner};
pub use model_package::{
    ModelPackage, ModelPackageError, ModelPackageManifest, ModelPackageStage, VerifiedModelPackage,
};
pub use policy::{CapabilityPolicy, PolicyConfigurationError};
pub use prompt_format::{FormattedPrompt, PromptFormatError, PromptTemplate, RoleMarkers};
pub use process_worker::ProcessWorker;
pub use prompt_format::{FormattedPrompt, PromptFormatError, PromptTemplate, RoleMarkers};
pub use provenance_registry::{ProvenanceRegistry, ProvenanceRegistryError};
pub use publication::{
    EvidenceStatus, GovernanceEvidence, GovernanceEvidenceResolver, SourceAuthorityError,
    TrustedPublicationError, TrustedPublicationRequest, TrustedPublicationResult,
    TrustedPublicationService, TrustedSourceRecord, TrustedSourceResolver,
};
pub use scheduler::{
    Scheduler, SchedulerError, StepOutput, StepOutputBinding, MAX_RETAINED_STEP_OUTPUT_BYTES,
    MAX_STEP_OUTPUT_BYTES,
};
pub use session_context::{
    SessionContext, SessionContextError, SessionTurn, TokenizedSessionContext, TokenizedTurn,
    TurnRole,
};
pub use task::{TaskError, TaskEvent, TaskRecord, TaskStatus};
pub use tokenizer::{
    sha256_hex, TokenizerBackend, TokenizerDescriptor, TokenizerError, TokenizerManifest,
    TokenizerRunner,
};

/// The action the runtime should take after policy evaluation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DecisionOutcome {
    /// The request may proceed without additional constraints.
    Allow,
    /// The request may proceed while honoring the returned constraints.
    AllowWithConstraints,
    /// Execution must pause until the required confirmation is obtained.
    NeedsConfirmation,
    /// The request must not be executed.
    Deny,
}

impl DecisionOutcome {
    /// Returns whether execution may begin immediately.
    #[must_use]
    pub const fn permits_execution(self) -> bool {
        matches!(self, Self::Allow | Self::AllowWithConstraints)
    }

    /// Returns a stable machine-readable outcome identifier.
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::Allow => "allow",
            Self::AllowWithConstraints => "allow_with_constraints",
            Self::NeedsConfirmation => "needs_confirmation",
            Self::Deny => "deny",
        }
    }
}

/// A stable, machine-readable explanation for a policy decision.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DecisionReason {
    AuthorizedAndFeasible,
    CapabilityAllowed,
    OwnerPreference,
    MissingAuthorization,
    LegalConstraint,
    ConsentRequired,
    PrivacyConstraint,
    SecurityConstraint,
    RightsConstraint,
    MissingCapability,
    InsufficientResources,
    TechnicalFailure,
}

impl DecisionReason {
    /// Returns the stable identifier intended for logs and integrations.
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::AuthorizedAndFeasible => "authorized_and_feasible",
            Self::CapabilityAllowed => "capability_allowed",
            Self::OwnerPreference => "owner_preference",
            Self::MissingAuthorization => "missing_authorization",
            Self::LegalConstraint => "legal_constraint",
            Self::ConsentRequired => "consent_required",
            Self::PrivacyConstraint => "privacy_constraint",
            Self::SecurityConstraint => "security_constraint",
            Self::RightsConstraint => "rights_constraint",
            Self::MissingCapability => "missing_capability",
            Self::InsufficientResources => "insufficient_resources",
            Self::TechnicalFailure => "technical_failure",
        }
    }
}

/// The auditable result of evaluating a request against the active policy.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PolicyDecision {
    pub outcome: DecisionOutcome,
    pub reason: DecisionReason,
    pub policy_version: String,
    pub constraints: Vec<String>,
}

impl PolicyDecision {
    /// Returns whether the runtime may start executing this decision.
    ///
    /// This does not replace authorization checks at individual tool
    /// boundaries; each tool must still enforce its own permission scope.
    #[must_use]
    pub const fn permits_execution(&self) -> bool {
        self.outcome.permits_execution()
    }
}

/// Evaluates every worker request before it can begin execution.
///
/// Implementations must be deterministic for a given request and active policy
/// version. Runtime execution fails closed when the returned decision is invalid.
pub trait PolicyEvaluator {
    fn evaluate(&self, request: &WorkerRequest) -> PolicyDecision;
}

/// A capability that must be explicitly granted before a tool can run.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PermissionScope {
    ReadFiles,
    WriteFiles,
    ExecuteProcess,
    NetworkAccess,
    PublishExternally,
}

/// The broadest side-effect class a tool may produce.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SideEffect {
    ReadOnly,
    LocalMutation,
    ExternalMutation,
    Destructive,
}

/// Reviewed metadata describing a tool's identity and permission requirements.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ToolDescriptor {
    pub id: String,
    pub version: String,
    pub required_permissions: Vec<PermissionScope>,
    pub side_effect: SideEffect,
}

/// Permissions granted to one bounded tool invocation.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ToolContext {
    pub granted_permissions: Vec<PermissionScope>,
}

/// A failure to authorize or execute a tool.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ToolError {
    PermissionDenied { missing: PermissionScope },
    ExecutionFailed { code: String },
}

/// A statically typed tool contract.
///
/// Associated input/output types avoid forcing a serialization format before
/// the runtime and plugin boundary are designed.
pub trait Tool {
    type Input;
    type Output;

    fn descriptor(&self) -> ToolDescriptor;

    fn execute(&self, input: Self::Input, context: &ToolContext)
        -> Result<Self::Output, ToolError>;
}

/// Authorizes a tool against the invocation context before calling it.
///
/// Tool metadata must come from a reviewed/registered tool implementation.
/// This gate does not replace process isolation or validation of tool output.
pub fn execute_tool<T: Tool>(
    tool: &T,
    input: T::Input,
    context: &ToolContext,
) -> Result<T::Output, ToolError> {
    let descriptor = tool.descriptor();

    if let Some(missing) = descriptor
        .required_permissions
        .iter()
        .copied()
        .find(|permission| !context.granted_permissions.contains(permission))
    {
        return Err(ToolError::PermissionDenied { missing });
    }

    tool.execute(input, context)
}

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

    /// Explicitly bind predecessor text outputs to complete downstream inputs.
    ///
    /// The default is no dataflow: dependency ordering alone never copies data
    /// between steps. Bindings are validated atomically with the plan.
    fn output_bindings(&self, _task: &AgentTask) -> Vec<StepOutputBinding> {
        Vec::new()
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

        let output_bindings = agent.output_bindings(task);
        scheduler
            .submit_work_batch_with_output_bindings(batch, dependency_map, output_bindings)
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
mod tests {
    use super::{DecisionOutcome, DecisionReason, PolicyDecision};

    #[test]
    fn only_allow_outcomes_permit_execution() {
        let cases = [
            (DecisionOutcome::Allow, true),
            (DecisionOutcome::AllowWithConstraints, true),
            (DecisionOutcome::NeedsConfirmation, false),
            (DecisionOutcome::Deny, false),
        ];

        for (outcome, expected) in cases {
            assert_eq!(outcome.permits_execution(), expected);
        }
    }

    #[test]
    fn decision_delegates_execution_permission_to_its_outcome() {
        let decision = PolicyDecision {
            outcome: DecisionOutcome::AllowWithConstraints,
            reason: DecisionReason::AuthorizedAndFeasible,
            policy_version: "0.1".to_owned(),
            constraints: vec!["use_read_only_tools".to_owned()],
        };

        assert!(decision.permits_execution());
    }

    #[test]
    fn reason_codes_are_stable_machine_readable_identifiers() {
        let cases = [
            (
                DecisionReason::AuthorizedAndFeasible,
                "authorized_and_feasible",
            ),
            (DecisionReason::CapabilityAllowed, "capability_allowed"),
            (DecisionReason::OwnerPreference, "owner_preference"),
            (
                DecisionReason::MissingAuthorization,
                "missing_authorization",
            ),
            (DecisionReason::LegalConstraint, "legal_constraint"),
            (DecisionReason::ConsentRequired, "consent_required"),
            (DecisionReason::PrivacyConstraint, "privacy_constraint"),
            (DecisionReason::SecurityConstraint, "security_constraint"),
            (DecisionReason::RightsConstraint, "rights_constraint"),
            (DecisionReason::MissingCapability, "missing_capability"),
            (
                DecisionReason::InsufficientResources,
                "insufficient_resources",
            ),
            (DecisionReason::TechnicalFailure, "technical_failure"),
        ];

        for (reason, expected) in cases {
            assert_eq!(reason.code(), expected);
        }
    }
}

#[cfg(test)]
mod tool_contract_tests {
    use std::cell::Cell;

    use super::{
        execute_tool, PermissionScope, SideEffect, Tool, ToolContext, ToolDescriptor, ToolError,
    };

    struct EchoTool {
        executed: Cell<bool>,
        required_permissions: Vec<PermissionScope>,
    }

    impl Tool for EchoTool {
        type Input = String;
        type Output = String;

        fn descriptor(&self) -> ToolDescriptor {
            ToolDescriptor {
                id: "test.echo".to_owned(),
                version: "0.1.0".to_owned(),
                required_permissions: self.required_permissions.clone(),
                side_effect: SideEffect::ReadOnly,
            }
        }

        fn execute(
            &self,
            input: Self::Input,
            _context: &ToolContext,
        ) -> Result<Self::Output, ToolError> {
            self.executed.set(true);
            Ok(input)
        }
    }

    #[test]
    fn tool_is_not_invoked_when_any_required_permission_is_missing() {
        let tool = EchoTool {
            executed: Cell::new(false),
            required_permissions: vec![PermissionScope::ReadFiles, PermissionScope::ExecuteProcess],
        };
        let context = ToolContext {
            granted_permissions: vec![PermissionScope::ReadFiles],
        };

        let result = execute_tool(&tool, "payload".to_owned(), &context);

        assert_eq!(
            result,
            Err(ToolError::PermissionDenied {
                missing: PermissionScope::ExecuteProcess,
            })
        );
        assert!(!tool.executed.get());
    }

    #[test]
    fn tool_runs_when_all_required_permissions_are_granted() {
        let tool = EchoTool {
            executed: Cell::new(false),
            required_permissions: vec![PermissionScope::ReadFiles],
        };
        let context = ToolContext {
            granted_permissions: vec![PermissionScope::ReadFiles],
        };

        let result = execute_tool(&tool, "payload".to_owned(), &context);

        assert_eq!(result, Ok("payload".to_owned()));
        assert!(tool.executed.get());
    }

    #[test]
    fn tool_without_required_permissions_can_run_with_empty_context() {
        let tool = EchoTool {
            executed: Cell::new(false),
            required_permissions: Vec::new(),
        };
        let context = ToolContext {
            granted_permissions: Vec::new(),
        };

        let result = execute_tool(&tool, "payload".to_owned(), &context);

        assert_eq!(result, Ok("payload".to_owned()));
        assert!(tool.executed.get());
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
