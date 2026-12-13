//! Foundational contracts and runtime primitives for Sakura AI.

pub mod authority_store;
pub mod config;
pub mod dataset;
pub mod dataset_import;
pub mod dataset_quality;
pub mod dataset_store;
pub mod event_store;
pub mod executor;
pub mod heart;
pub mod learning;
pub mod policy;
pub mod process_worker;
pub mod provenance_registry;
pub mod publication;
pub mod scheduler;
pub mod task;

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
    EventSink, EventSinkError, InMemoryEventSink, RuntimeEvent, RuntimeEventKind, Worker,
    WorkerDescriptor, WorkerExecution, WorkerExecutor, WorkerFailure, WorkerRegistryError,
    WorkerRequest,
};
pub use heart::HeartTrainer;
pub use learning::{
    EligibilityStatus, GovernanceAssessment, GovernanceStatus, LearningError, PublishedTrajectory,
    PublishedTrajectoryError, QualityStatus, TrajectoryCandidate,
};
pub use policy::{CapabilityPolicy, PolicyConfigurationError};
pub use process_worker::ProcessWorker;
pub use provenance_registry::{ProvenanceRegistry, ProvenanceRegistryError};
pub use publication::{
    EvidenceStatus, GovernanceEvidence, GovernanceEvidenceResolver, SourceAuthorityError,
    TrustedPublicationError, TrustedPublicationRequest, TrustedPublicationResult,
    TrustedPublicationService, TrustedSourceRecord, TrustedSourceResolver,
};
pub use scheduler::{Scheduler, SchedulerError};
pub use task::{TaskError, TaskEvent, TaskRecord, TaskStatus};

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

/// Contract implemented by a specialist agent.
///
/// The default matcher uses exact capability identifiers. Agents may override
/// it later when a richer task model and routing policy are specified.
pub trait Agent {
    fn descriptor(&self) -> AgentDescriptor;

    fn can_handle(&self, task: &AgentTask) -> bool {
        self.descriptor()
            .capabilities
            .iter()
            .any(|capability| capability == &task.capability)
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
    use super::{Agent, AgentDescriptor, AgentTask};

    struct CodingAgent;

    impl Agent for CodingAgent {
        fn descriptor(&self) -> AgentDescriptor {
            AgentDescriptor {
                id: "coding".to_owned(),
                version: "0.1.0".to_owned(),
                capabilities: vec!["code.review".to_owned(), "code.generate".to_owned()],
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
