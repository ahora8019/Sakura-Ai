use sakura_core::{
    CapabilityPolicy, DecisionOutcome, DecisionReason, PolicyEvaluator, WorkerRequest,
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
    assert_eq!(decision.reason, DecisionReason::AuthorizedAndFeasible);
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

    let empty_capability = CapabilityPolicy::new(
        "v1",
        vec!["  ".to_owned()],
        vec![],
        vec![],
    )
    .unwrap_err();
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
