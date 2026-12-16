//! Deterministic capability-level policy evaluation.

use std::collections::BTreeSet;

use crate::worker_request::WorkerRequest;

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

/// Immutable exact-capability policy. Unknown capabilities are denied by default.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CapabilityPolicy {
    policy_version: String,
    allowed_capabilities: BTreeSet<String>,
    confirmation_capabilities: BTreeSet<String>,
    denied_capabilities: BTreeSet<String>,
}

impl CapabilityPolicy {
    /// Build a policy from explicit allow, confirmation, and deny lists.
    ///
    /// Lists must contain non-empty, unique capability identifiers, and a
    /// capability may appear in exactly one list. Matching is exact and
    /// case-sensitive; there are no wildcard or prefix rules.
    pub fn new(
        policy_version: impl Into<String>,
        allowed_capabilities: Vec<String>,
        confirmation_capabilities: Vec<String>,
        denied_capabilities: Vec<String>,
    ) -> Result<Self, PolicyConfigurationError> {
        let policy_version = policy_version.into();
        if policy_version.trim().is_empty() {
            return Err(PolicyConfigurationError::EmptyVersion);
        }

        let allowed_capabilities = collect_capabilities(allowed_capabilities)?;
        let confirmation_capabilities = collect_capabilities(confirmation_capabilities)?;
        let denied_capabilities = collect_capabilities(denied_capabilities)?;

        if let Some(capability) = allowed_capabilities
            .intersection(&confirmation_capabilities)
            .chain(allowed_capabilities.intersection(&denied_capabilities))
            .chain(confirmation_capabilities.intersection(&denied_capabilities))
            .next()
        {
            return Err(PolicyConfigurationError::ConflictingRules {
                capability: capability.clone(),
            });
        }

        Ok(Self {
            policy_version,
            allowed_capabilities,
            confirmation_capabilities,
            denied_capabilities,
        })
    }

    /// Return the immutable version identifier for this policy.
    #[must_use]
    pub fn policy_version(&self) -> &str {
        &self.policy_version
    }
}

impl PolicyEvaluator for CapabilityPolicy {
    fn evaluate(&self, request: &WorkerRequest) -> PolicyDecision {
        let (outcome, reason) = if self.denied_capabilities.contains(&request.capability) {
            (DecisionOutcome::Deny, DecisionReason::SecurityConstraint)
        } else if self.confirmation_capabilities.contains(&request.capability) {
            (
                DecisionOutcome::NeedsConfirmation,
                DecisionReason::ConsentRequired,
            )
        } else if self.allowed_capabilities.contains(&request.capability) {
            (DecisionOutcome::Allow, DecisionReason::CapabilityAllowed)
        } else {
            (DecisionOutcome::Deny, DecisionReason::MissingAuthorization)
        };

        PolicyDecision {
            outcome,
            reason,
            policy_version: self.policy_version.clone(),
            constraints: Vec::new(),
        }
    }
}

fn collect_capabilities(
    capabilities: Vec<String>,
) -> Result<BTreeSet<String>, PolicyConfigurationError> {
    let mut collected = BTreeSet::new();
    for capability in capabilities {
        if capability.trim().is_empty() {
            return Err(PolicyConfigurationError::EmptyCapability);
        }
        if !collected.insert(capability.clone()) {
            return Err(PolicyConfigurationError::DuplicateCapability { capability });
        }
    }
    Ok(collected)
}

/// Invalid or ambiguous capability-policy configuration.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PolicyConfigurationError {
    EmptyVersion,
    EmptyCapability,
    DuplicateCapability { capability: String },
    ConflictingRules { capability: String },
}

impl PolicyConfigurationError {
    /// Return the stable machine-readable error identifier.
    #[must_use]
    pub const fn code(&self) -> &'static str {
        match self {
            Self::EmptyVersion => "policy.empty_version",
            Self::EmptyCapability => "policy.empty_capability",
            Self::DuplicateCapability { .. } => "policy.duplicate_capability",
            Self::ConflictingRules { .. } => "policy.conflicting_rules",
        }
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
