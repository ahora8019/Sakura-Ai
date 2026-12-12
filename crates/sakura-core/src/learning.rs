//! Governed eligibility lifecycle for candidate learning trajectories.
//!
//! This module does not store prompts or outputs and does not serialize JSONL.
//! It provides a small fail-closed domain contract for a later dataset pipeline.

/// Eligibility lifecycle state for one candidate trajectory.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EligibilityStatus {
    Quarantined,
    Rejected,
    Redacted,
    Validated,
    Reviewed,
    Published,
}

/// Result of checking one governance requirement.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum GovernanceStatus {
    #[default]
    Unknown,
    Approved,
    Denied,
}

/// Governance checks that must all be explicitly approved.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct GovernanceAssessment {
    pub authorization: GovernanceStatus,
    pub consent: GovernanceStatus,
    pub license: GovernanceStatus,
    pub privacy: GovernanceStatus,
}

impl GovernanceAssessment {
    /// Returns true only when every required governance check is approved.
    #[must_use]
    pub const fn is_fully_approved(self) -> bool {
        matches!(self.authorization, GovernanceStatus::Approved)
            && matches!(self.consent, GovernanceStatus::Approved)
            && matches!(self.license, GovernanceStatus::Approved)
            && matches!(self.privacy, GovernanceStatus::Approved)
    }
}

/// Independent quality assessment for a candidate trajectory.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QualityStatus {
    NotEvaluated,
    Passed,
    Failed,
}

/// Stable errors for candidate construction and eligibility transitions.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LearningError {
    EmptyField { field: &'static str },
    InvalidEventRange,
    InvalidTransition,
    GovernanceNotApproved,
    RedactionRequired,
    QualityNotPassed,
    ReviewRequired,
    EmptyRejectionReason,
}

impl LearningError {
    #[must_use]
    pub const fn code(&self) -> &'static str {
        match self {
            Self::EmptyField { .. } => "learning.empty_field",
            Self::InvalidEventRange => "learning.invalid_event_range",
            Self::InvalidTransition => "learning.invalid_transition",
            Self::GovernanceNotApproved => "learning.governance_not_approved",
            Self::RedactionRequired => "learning.redaction_required",
            Self::QualityNotPassed => "learning.quality_not_passed",
            Self::ReviewRequired => "learning.review_required",
            Self::EmptyRejectionReason => "learning.empty_rejection_reason",
        }
    }
}

impl std::fmt::Display for LearningError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(self.code())
    }
}

impl std::error::Error for LearningError {}

/// Metadata-only candidate reference. User prompts and model/tool payloads are
/// intentionally kept outside this type and should live in an access-controlled
/// content store.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TrajectoryCandidate {
    trajectory_id: String,
    task_type: String,
    requested_capability: String,
    event_sequence_start: u64,
    event_sequence_end: u64,
    status: EligibilityStatus,
    rejection_reason: Option<String>,
}

impl TrajectoryCandidate {
    /// Reconstructs the published metadata projection of a record already
    /// accepted by the trusted provenance registry. This is crate-private so
    /// external callers must use the normal eligibility lifecycle.
    pub(crate) fn from_published_metadata(
        trajectory_id: impl Into<String>,
        task_type: impl Into<String>,
        requested_capability: impl Into<String>,
        event_sequence_start: u64,
        event_sequence_end: u64,
    ) -> Result<Self, LearningError> {
        let mut candidate = Self::new(
            trajectory_id,
            task_type,
            requested_capability,
            event_sequence_start,
            event_sequence_end,
        )?;
        candidate.status = EligibilityStatus::Published;
        Ok(candidate)
    }

    /// Creates a candidate in quarantine. Event ranges are inclusive.
    pub fn new(
        trajectory_id: impl Into<String>,
        task_type: impl Into<String>,
        requested_capability: impl Into<String>,
        event_sequence_start: u64,
        event_sequence_end: u64,
    ) -> Result<Self, LearningError> {
        let trajectory_id = trajectory_id.into();
        let task_type = task_type.into();
        let requested_capability = requested_capability.into();

        if trajectory_id.trim().is_empty() {
            return Err(LearningError::EmptyField {
                field: "trajectory_id",
            });
        }
        if task_type.trim().is_empty() {
            return Err(LearningError::EmptyField { field: "task_type" });
        }
        if requested_capability.trim().is_empty() {
            return Err(LearningError::EmptyField {
                field: "requested_capability",
            });
        }
        if event_sequence_start == 0 || event_sequence_end < event_sequence_start {
            return Err(LearningError::InvalidEventRange);
        }

        Ok(Self {
            trajectory_id,
            task_type,
            requested_capability,
            event_sequence_start,
            event_sequence_end,
            status: EligibilityStatus::Quarantined,
            rejection_reason: None,
        })
    }

    #[must_use]
    pub const fn status(&self) -> EligibilityStatus {
        self.status
    }

    #[must_use]
    pub fn trajectory_id(&self) -> &str {
        &self.trajectory_id
    }

    #[must_use]
    pub fn task_type(&self) -> &str {
        &self.task_type
    }

    #[must_use]
    pub fn requested_capability(&self) -> &str {
        &self.requested_capability
    }

    #[must_use]
    pub const fn event_sequence_range(&self) -> (u64, u64) {
        (self.event_sequence_start, self.event_sequence_end)
    }

    #[must_use]
    pub fn rejection_reason(&self) -> Option<&str> {
        self.rejection_reason.as_deref()
    }

    /// Records that sensitive content has been reviewed and redacted.
    ///
    /// Redaction does not establish consent, authorization, or licensing.
    pub fn mark_redacted(&mut self) -> Result<(), LearningError> {
        if self.status != EligibilityStatus::Quarantined {
            return Err(LearningError::InvalidTransition);
        }
        self.status = EligibilityStatus::Redacted;
        Ok(())
    }

    /// Validates governance and independently assessed quality after redaction.
    ///
    /// Unknown or denied governance status fails closed.
    pub fn validate(
        &mut self,
        governance: GovernanceAssessment,
        quality: QualityStatus,
    ) -> Result<(), LearningError> {
        if self.status != EligibilityStatus::Redacted {
            return Err(LearningError::RedactionRequired);
        }
        if !governance.is_fully_approved() {
            return Err(LearningError::GovernanceNotApproved);
        }
        if quality != QualityStatus::Passed {
            return Err(LearningError::QualityNotPassed);
        }
        self.status = EligibilityStatus::Validated;
        Ok(())
    }

    /// Records that required human/evaluator review has passed.
    pub fn mark_reviewed(&mut self) -> Result<(), LearningError> {
        if self.status != EligibilityStatus::Validated {
            return Err(LearningError::InvalidTransition);
        }
        self.status = EligibilityStatus::Reviewed;
        Ok(())
    }

    /// Publishes a candidate only after validation and required review.
    pub fn publish(&mut self) -> Result<(), LearningError> {
        if self.status == EligibilityStatus::Validated {
            return Err(LearningError::ReviewRequired);
        }
        if self.status != EligibilityStatus::Reviewed {
            return Err(LearningError::InvalidTransition);
        }
        self.status = EligibilityStatus::Published;
        Ok(())
    }

    /// Rejects a candidate with a stable, non-empty reason.
    pub fn reject(&mut self, reason: impl Into<String>) -> Result<(), LearningError> {
        if matches!(
            self.status,
            EligibilityStatus::Rejected | EligibilityStatus::Published
        ) {
            return Err(LearningError::InvalidTransition);
        }
        let reason = reason.into();
        if reason.trim().is_empty() {
            return Err(LearningError::EmptyRejectionReason);
        }
        self.rejection_reason = Some(reason);
        self.status = EligibilityStatus::Rejected;
        Ok(())
    }
}

/// A published trajectory paired with provenance resolved by a trusted
/// application-level source of record.
///
/// The source reference and group identifier are not accepted as authoritative
/// merely because they appear in an import file. A resolver must construct this
/// value from its trusted metadata store after verifying that relationship.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PublishedTrajectory {
    candidate: TrajectoryCandidate,
    source_ref: String,
    group_id: String,
    payload_sha256: String,
}

/// Construction failures for a provenance-resolved published trajectory.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PublishedTrajectoryError {
    CandidateNotPublished,
    EmptySourceRef,
    EmptyGroupId,
    InvalidPayloadDigest,
}

impl PublishedTrajectoryError {
    /// Returns a stable machine-readable error identifier.
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::CandidateNotPublished => "published_trajectory.candidate_not_published",
            Self::EmptySourceRef => "published_trajectory.empty_source_ref",
            Self::EmptyGroupId => "published_trajectory.empty_group_id",
            Self::InvalidPayloadDigest => "published_trajectory.invalid_payload_digest",
        }
    }
}

impl PublishedTrajectory {
    /// Binds an already-published candidate to authoritative source/group
    /// metadata supplied by the trusted provenance resolver.
    pub fn new(
        candidate: TrajectoryCandidate,
        source_ref: impl Into<String>,
        group_id: impl Into<String>,
        payload_sha256: impl Into<String>,
    ) -> Result<Self, PublishedTrajectoryError> {
        if candidate.status() != EligibilityStatus::Published {
            return Err(PublishedTrajectoryError::CandidateNotPublished);
        }

        let source_ref = source_ref.into();
        if source_ref.trim().is_empty() {
            return Err(PublishedTrajectoryError::EmptySourceRef);
        }

        let group_id = group_id.into();
        if group_id.trim().is_empty() {
            return Err(PublishedTrajectoryError::EmptyGroupId);
        }

        let payload_sha256 = payload_sha256.into();
        if !is_sha256_hex(&payload_sha256) {
            return Err(PublishedTrajectoryError::InvalidPayloadDigest);
        }

        Ok(Self {
            candidate,
            source_ref: source_ref.trim().to_owned(),
            group_id: group_id.trim().to_owned(),
            payload_sha256,
        })
    }

    #[must_use]
    pub fn candidate(&self) -> &TrajectoryCandidate {
        &self.candidate
    }

    #[must_use]
    pub fn source_ref(&self) -> &str {
        &self.source_ref
    }

    #[must_use]
    pub fn group_id(&self) -> &str {
        &self.group_id
    }

    /// SHA-256 digest of the reviewed input/target payload, computed by the
    /// trusted provenance adapter using the documented length-prefixed format.
    #[must_use]
    pub fn payload_sha256(&self) -> &str {
        &self.payload_sha256
    }
}

fn is_sha256_hex(value: &str) -> bool {
    value.len() == 64
        && value
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
}

impl std::fmt::Display for PublishedTrajectoryError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(self.code())
    }
}

impl std::error::Error for PublishedTrajectoryError {}

#[cfg(test)]
mod tests {
    use super::{GovernanceAssessment, GovernanceStatus, LearningError, TrajectoryCandidate};

    #[test]
    fn governance_requires_every_gate_to_be_approved() {
        let approved = GovernanceAssessment {
            authorization: GovernanceStatus::Approved,
            consent: GovernanceStatus::Approved,
            license: GovernanceStatus::Approved,
            privacy: GovernanceStatus::Approved,
        };
        assert!(approved.is_fully_approved());

        let unknown = GovernanceAssessment {
            privacy: GovernanceStatus::Unknown,
            ..approved
        };
        assert!(!unknown.is_fully_approved());

        let denied = GovernanceAssessment {
            license: GovernanceStatus::Denied,
            ..approved
        };
        assert!(!denied.is_fully_approved());
    }

    #[test]
    fn candidate_exposes_only_metadata_references() {
        let candidate = TrajectoryCandidate::new("t-1", "task", "capability", 3, 5).unwrap();

        assert_eq!(candidate.trajectory_id(), "t-1");
        assert_eq!(candidate.task_type(), "task");
        assert_eq!(candidate.requested_capability(), "capability");
        assert_eq!(candidate.event_sequence_range(), (3, 5));
    }

    #[test]
    fn empty_rejection_reason_is_not_accepted() {
        let mut candidate = TrajectoryCandidate::new("t-1", "task", "capability", 3, 5).unwrap();

        assert_eq!(
            candidate.reject("  "),
            Err(LearningError::EmptyRejectionReason)
        );
    }
}
