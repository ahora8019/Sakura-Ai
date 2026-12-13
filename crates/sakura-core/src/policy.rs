//! Deterministic capability-level policy evaluation.

use std::collections::BTreeSet;

use crate::{DecisionOutcome, DecisionReason, PolicyDecision, PolicyEvaluator, WorkerRequest};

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
            (
                DecisionOutcome::Allow,
                DecisionReason::AuthorizedAndFeasible,
            )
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
