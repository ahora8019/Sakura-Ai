use sakura_core::{
    EligibilityStatus, GovernanceAssessment, GovernanceStatus, LearningError, QualityStatus,
    TrajectoryCandidate,
};

fn candidate() -> TrajectoryCandidate {
    TrajectoryCandidate::new(
        "trajectory-001",
        "tool_assisted_task",
        "code.review",
        10,
        14,
    )
    .expect("valid candidate fixture")
}

fn fully_approved_governance() -> GovernanceAssessment {
    GovernanceAssessment {
        authorization: GovernanceStatus::Approved,
        consent: GovernanceStatus::Approved,
        license: GovernanceStatus::Approved,
        privacy: GovernanceStatus::Approved,
    }
}

#[test]
fn new_candidate_starts_quarantined() {
    let candidate = candidate();
    assert_eq!(candidate.status(), EligibilityStatus::Quarantined);
}

#[test]
fn rejects_empty_identifiers_and_invalid_event_ranges() {
    assert_eq!(
        TrajectoryCandidate::new("", "task", "capability", 1, 2),
        Err(LearningError::EmptyField { field: "trajectory_id" })
    );
    assert_eq!(
        TrajectoryCandidate::new("id", "task", "capability", 9, 8),
        Err(LearningError::InvalidEventRange)
    );
}

#[test]
fn unknown_governance_cannot_be_validated() {
    let mut candidate = candidate();
    let result = candidate.validate(
        GovernanceAssessment::default(),
        QualityStatus::Passed,
    );
    assert_eq!(result, Err(LearningError::GovernanceNotApproved));
    assert_eq!(candidate.status(), EligibilityStatus::Quarantined);
}

#[test]
fn failed_quality_cannot_be_validated_even_when_governance_is_approved() {
    let mut candidate = candidate();
    let result = candidate.validate(
        fully_approved_governance(),
        QualityStatus::Failed,
    );
    assert_eq!(result, Err(LearningError::QualityNotPassed));
    assert_eq!(candidate.status(), EligibilityStatus::Quarantined);
}

#[test]
fn candidate_must_be_redacted_before_validation() {
    let mut candidate = candidate();
    assert_eq!(
        candidate.validate(fully_approved_governance(), QualityStatus::Passed),
        Err(LearningError::RedactionRequired)
    );
    candidate.mark_redacted().unwrap();
    candidate
        .validate(fully_approved_governance(), QualityStatus::Passed)
        .unwrap();
    assert_eq!(candidate.status(), EligibilityStatus::Validated);
}

#[test]
fn only_reviewed_validated_candidate_can_be_published() {
    let mut candidate = candidate();
    assert_eq!(
        candidate.publish(),
        Err(LearningError::InvalidTransition)
    );

    candidate.mark_redacted().unwrap();
    candidate
        .validate(fully_approved_governance(), QualityStatus::Passed)
        .unwrap();
    assert_eq!(
        candidate.publish(),
        Err(LearningError::ReviewRequired)
    );

    candidate.mark_reviewed().unwrap();
    candidate.publish().unwrap();
    assert_eq!(candidate.status(), EligibilityStatus::Published);
}

#[test]
fn rejected_candidate_is_terminal() {
    let mut candidate = candidate();
    candidate.reject("rights_not_established").unwrap();
    assert_eq!(candidate.status(), EligibilityStatus::Rejected);
    assert_eq!(
        candidate.mark_redacted(),
        Err(LearningError::InvalidTransition)
    );
}

#[test]
fn unknown_or_failed_quality_status_fails_closed() {
    let mut candidate = candidate();
    candidate.mark_redacted().unwrap();
    assert_eq!(
        candidate.validate(
            fully_approved_governance(),
            QualityStatus::NotEvaluated,
        ),
        Err(LearningError::QualityNotPassed)
    );
    assert_eq!(candidate.status(), EligibilityStatus::Redacted);
}
