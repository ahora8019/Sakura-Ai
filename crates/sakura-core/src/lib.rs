//! Foundational contracts for Sakura AI.
//!
//! This crate intentionally starts with stable, dependency-free domain types.
//! Runtime orchestration and policy evaluation will be added only after their
//! behavior and permission boundaries are specified.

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
}

/// A stable, machine-readable explanation for a policy decision.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DecisionReason {
    AuthorizedAndFeasible,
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
            required_permissions: vec![
                PermissionScope::ReadFiles,
                PermissionScope::ExecuteProcess,
            ],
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
