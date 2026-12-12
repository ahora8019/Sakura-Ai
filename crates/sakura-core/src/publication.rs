//! Trusted application boundary for trajectory publication.
//!
//! This adapter verifies a reviewed candidate against a validated runtime
//! event log and explicit governance evidence before registering provenance.
//! It does not cryptographically authenticate the caller or the referenced
//! evidence; production callers must load GovernanceEvidence from an
//! authoritative, access-controlled, persisted governance source.

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::dataset::training_payload_sha256;
use crate::event_store::FileEventStore;
use crate::executor::RuntimeEvent;
use crate::learning::{EligibilityStatus, PublishedTrajectory, TrajectoryCandidate};
use crate::provenance_registry::{ProvenanceRegistry, ProvenanceRegistryError};

/// One explicit governance decision. Unknown and denied never authorize
/// publication.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum EvidenceStatus {
    Unknown,
    Approved,
    Denied,
}

/// Governance snapshot returned by an authoritative host resolver.
///
/// The record is bound to a single trajectory, task, source, and isolation group.
/// The resolver is responsible for reading it from an access-controlled,
/// durable governance system. It must not be reconstructed from request data.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GovernanceEvidence {
    pub authorization: EvidenceStatus,
    pub consent: EvidenceStatus,
    pub license: EvidenceStatus,
    pub privacy: EvidenceStatus,
    pub quality: EvidenceStatus,
    pub review: EvidenceStatus,
    pub reviewer_ref: String,
    pub evidence_ref: String,
    /// Publication identity this evidence authorizes.
    pub trajectory_id: String,
    pub task_id: String,
    pub source_ref: String,
    pub group_id: String,
}

impl GovernanceEvidence {
    /// Returns true only for six explicit approvals and two non-empty refs.
    #[must_use]
    pub fn is_fully_approved(&self) -> bool {
        [
            self.authorization,
            self.consent,
            self.license,
            self.privacy,
            self.quality,
            self.review,
        ]
        .iter()
        .all(|status| *status == EvidenceStatus::Approved)
            && !self.reviewer_ref.trim().is_empty()
            && !self.evidence_ref.trim().is_empty()
    }
}

/// All information required for one trusted publication attempt.
///
/// Input and target text are held only for the duration of this call. They are
/// hashed and are never copied into FileEventStore or ProvenanceRegistry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TrustedPublicationRequest {
    pub candidate: TrajectoryCandidate,
    pub input: String,
    pub target: String,
    pub source_ref: String,
    pub group_id: String,
    pub event_sequence_start: u64,
    pub event_sequence_end: u64,
    pub task_id: String,
    pub governance_evidence: GovernanceEvidence,
    /// Opaque reference to the separately reviewed redaction receipt.
    pub redaction_evidence_ref: String,
}

/// Immutable metadata proving that a reviewer approved the exact redacted
/// payload under a named redaction policy. Raw content is never stored here.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RedactionReviewEvidence {
    pub evidence_ref: String,
    pub reviewer_ref: String,
    pub trajectory_id: String,
    pub task_id: String,
    pub source_ref: String,
    pub group_id: String,
    pub policy_id: String,
    pub policy_version: String,
    /// SHA-256 of the canonical input/target payload after redaction.
    pub payload_sha256: String,
    pub approved: bool,
}

/// Resolves redaction-review receipts from the host's trusted authority store.
/// Implementations must return canonical persisted evidence, not request data.
pub trait RedactionReviewResolver {
    fn resolve_redaction_review(
        &self,
        evidence_ref: &str,
    ) -> Result<Option<RedactionReviewEvidence>, SourceAuthorityError>;
}

/// A trusted source record binds a source reference to one event log and
/// one data-isolation group. The resolver must use a host-controlled registry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TrustedSourceRecord {
    pub source_ref: String,
    pub event_store_path: PathBuf,
    pub group_id: String,
}

/// Fail-closed failure modes from an authority backend.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SourceAuthorityError {
    Unavailable,
    IntegrityFailure,
}

impl SourceAuthorityError {
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::Unavailable => "source_authority.unavailable",
            Self::IntegrityFailure => "source_authority.integrity_failure",
        }
    }
}

impl std::fmt::Display for SourceAuthorityError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(self.code())
    }
}

impl std::error::Error for SourceAuthorityError {}

/// Resolves source references using an authoritative host-controlled registry.
/// Implementations must not treat a request-provided source reference as proof.
pub trait TrustedSourceResolver {
    fn resolve_source(
        &self,
        source_ref: &str,
    ) -> Result<Option<TrustedSourceRecord>, SourceAuthorityError>;
}

/// Resolves persisted governance evidence by its opaque stable reference.
/// Implementations must enforce access control and return the canonical stored record.
pub trait GovernanceEvidenceResolver {
    fn resolve_evidence(
        &self,
        evidence_ref: &str,
    ) -> Result<Option<GovernanceEvidence>, SourceAuthorityError>;
}

/// Minimal confirmation returned after durable provenance registration.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TrustedPublicationResult {
    pub trajectory_id: String,
    pub payload_sha256: String,
}

/// Fail-closed outcomes from trusted publication.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TrustedPublicationError {
    CandidateNotReviewed,
    InvalidEventRange,
    EventRangeMismatch,
    EventRangeNotFound,
    EventTaskMismatch,
    GovernanceNotApproved,
    GovernanceEvidenceNotFound,
    GovernanceEvidenceMismatch,
    RedactionReviewUnavailable,
    RedactionNotApproved,
    RedactionEvidenceMismatch,
    SourceNotAuthorized,
    SourceAuthorityUnavailable,
    SourceAuthorityIntegrityFailure,
    EmptyTaskId,
    EmptySourceRef,
    EmptyGroupId,
    InvalidPublishedCandidate,
    Registry(ProvenanceRegistryError),
}

impl TrustedPublicationError {
    /// Stable machine-readable error identifier.
    #[must_use]
    pub fn code(&self) -> &'static str {
        match self {
            Self::CandidateNotReviewed => "trusted_publication.candidate_not_reviewed",
            Self::InvalidEventRange => "trusted_publication.invalid_event_range",
            Self::EventRangeMismatch => "trusted_publication.event_range_mismatch",
            Self::EventRangeNotFound => "trusted_publication.event_range_not_found",
            Self::EventTaskMismatch => "trusted_publication.event_task_mismatch",
            Self::GovernanceNotApproved => "trusted_publication.governance_not_approved",
            Self::GovernanceEvidenceNotFound => "trusted_publication.governance_evidence_not_found",
            Self::GovernanceEvidenceMismatch => "trusted_publication.governance_evidence_mismatch",
            Self::RedactionReviewUnavailable => "trusted_publication.redaction_review_unavailable",
            Self::RedactionNotApproved => "trusted_publication.redaction_not_approved",
            Self::RedactionEvidenceMismatch => "trusted_publication.redaction_evidence_mismatch",
            Self::SourceNotAuthorized => "trusted_publication.source_not_authorized",
            Self::SourceAuthorityUnavailable => "trusted_publication.authority_unavailable",
            Self::SourceAuthorityIntegrityFailure => {
                "trusted_publication.authority_integrity_failure"
            }
            Self::EmptyTaskId => "trusted_publication.empty_task_id",
            Self::EmptySourceRef => "trusted_publication.empty_source_ref",
            Self::EmptyGroupId => "trusted_publication.empty_group_id",
            Self::InvalidPublishedCandidate => "trusted_publication.invalid_published_candidate",
            Self::Registry(error) => error.code(),
        }
    }
}

impl std::fmt::Display for TrustedPublicationError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(self.code())
    }
}

impl std::error::Error for TrustedPublicationError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Registry(error) => Some(error),
            _ => None,
        }
    }
}

impl From<ProvenanceRegistryError> for TrustedPublicationError {
    fn from(error: ProvenanceRegistryError) -> Self {
        Self::Registry(error)
    }
}

/// Verifies source, governance, and event prerequisites before registering a trajectory.
///
/// The FileEventStore must already have been opened successfully, which means
/// its complete log has passed record decoding and global sequence validation.
/// This service additionally checks the requested inclusive range and task ID.
pub struct TrustedPublicationService<'a> {
    event_store: &'a FileEventStore,
    registry: &'a ProvenanceRegistry,
    source_resolver: &'a dyn TrustedSourceResolver,
    governance_resolver: &'a dyn GovernanceEvidenceResolver,
    redaction_resolver: Option<&'a dyn RedactionReviewResolver>,
}

impl<'a> TrustedPublicationService<'a> {
    /// Binds the service to one validated event store and one provenance
    /// registry. The caller is the trusted application boundary.
    #[must_use]
    pub const fn new(
        event_store: &'a FileEventStore,
        registry: &'a ProvenanceRegistry,
        source_resolver: &'a dyn TrustedSourceResolver,
        governance_resolver: &'a dyn GovernanceEvidenceResolver,
    ) -> Self {
        Self {
            event_store,
            registry,
            source_resolver,
            governance_resolver,
            redaction_resolver: None,
        }
    }

    /// Attach the host-controlled resolver for payload-bound redaction reviews.
    #[must_use]
    pub const fn with_redaction_review_resolver(
        mut self,
        resolver: &'a dyn RedactionReviewResolver,
    ) -> Self {
        self.redaction_resolver = Some(resolver);
        self
    }

    /// Publishes only a reviewed candidate with fully approved governance
    /// evidence and a complete event range belonging to the claimed task.
    pub fn publish(
        &self,
        mut request: TrustedPublicationRequest,
    ) -> Result<TrustedPublicationResult, TrustedPublicationError> {
        if request.candidate.status() != EligibilityStatus::Reviewed {
            return Err(TrustedPublicationError::CandidateNotReviewed);
        }
        if !request.governance_evidence.is_fully_approved() {
            return Err(TrustedPublicationError::GovernanceNotApproved);
        }
        if request.task_id.trim().is_empty() {
            return Err(TrustedPublicationError::EmptyTaskId);
        }
        if request.source_ref.trim().is_empty() {
            return Err(TrustedPublicationError::EmptySourceRef);
        }
        if request.group_id.trim().is_empty() {
            return Err(TrustedPublicationError::EmptyGroupId);
        }

        // Resolve source identity and scope from the trusted host registry.
        let source = self
            .source_resolver
            .resolve_source(&request.source_ref)
            .map_err(map_authority_error)?
            .ok_or(TrustedPublicationError::SourceNotAuthorized)?;
        if source.source_ref != request.source_ref
            || source.event_store_path.as_path() != self.event_store.path()
            || source.group_id != request.group_id
        {
            return Err(TrustedPublicationError::SourceNotAuthorized);
        }

        // The request's snapshot is only a restrictive hint; the persisted
        // authority record is the actual source of publication permission.
        let evidence = self
            .governance_resolver
            .resolve_evidence(&request.governance_evidence.evidence_ref)
            .map_err(map_authority_error)?
            .ok_or(TrustedPublicationError::GovernanceEvidenceNotFound)?;
        if evidence.evidence_ref != request.governance_evidence.evidence_ref
            || evidence.trajectory_id != request.candidate.trajectory_id()
            || evidence.task_id != request.task_id
            || evidence.source_ref != request.source_ref
            || evidence.group_id != request.group_id
        {
            return Err(TrustedPublicationError::GovernanceEvidenceMismatch);
        }
        if !evidence.is_fully_approved() {
            return Err(TrustedPublicationError::GovernanceNotApproved);
        }

        // A lifecycle flag and general privacy approval are not proof that the
        // exact payload was redacted. Require a separately resolved receipt.
        let redaction_ref = request.redaction_evidence_ref.trim();
        if redaction_ref.is_empty() {
            return Err(TrustedPublicationError::RedactionReviewUnavailable);
        }
        let redaction_resolver = self
            .redaction_resolver
            .ok_or(TrustedPublicationError::RedactionReviewUnavailable)?;
        let redaction = redaction_resolver
            .resolve_redaction_review(redaction_ref)
            .map_err(map_authority_error)?
            .ok_or(TrustedPublicationError::RedactionReviewUnavailable)?;
        if !redaction.approved {
            return Err(TrustedPublicationError::RedactionNotApproved);
        }
        let payload_sha256 =
            crate::dataset::training_payload_sha256(&request.input, &request.target);
        if redaction.evidence_ref != redaction_ref
            || redaction.reviewer_ref != evidence.reviewer_ref
            || redaction.trajectory_id != request.candidate.trajectory_id()
            || redaction.task_id != request.task_id
            || redaction.source_ref != request.source_ref
            || redaction.group_id != request.group_id
            || redaction.policy_id.trim().is_empty()
            || redaction.policy_version.trim().is_empty()
            || redaction.payload_sha256 != payload_sha256
        {
            return Err(TrustedPublicationError::RedactionEvidenceMismatch);
        }

        let candidate_range = request.candidate.event_sequence_range();
        if request.event_sequence_start == 0
            || request.event_sequence_end < request.event_sequence_start
        {
            return Err(TrustedPublicationError::InvalidEventRange);
        }
        if candidate_range != (request.event_sequence_start, request.event_sequence_end) {
            return Err(TrustedPublicationError::EventRangeMismatch);
        }
        self.verify_event_range(
            request.event_sequence_start,
            request.event_sequence_end,
            &request.task_id,
        )?;

        let payload_sha256 = training_payload_sha256(&request.input, &request.target);
        request
            .candidate
            .publish()
            .map_err(|_| TrustedPublicationError::InvalidPublishedCandidate)?;
        let trajectory = PublishedTrajectory::new(
            request.candidate,
            request.source_ref,
            request.group_id,
            payload_sha256.clone(),
        )
        .map_err(|_| TrustedPublicationError::InvalidPublishedCandidate)?;

        self.registry.register_published(&trajectory)?;

        Ok(TrustedPublicationResult {
            trajectory_id: trajectory.candidate().trajectory_id().to_owned(),
            payload_sha256,
        })
    }

    fn verify_event_range(
        &self,
        start: u64,
        end: u64,
        task_id: &str,
    ) -> Result<(), TrustedPublicationError> {
        let mut expected = start;
        let mut found_end = false;

        for event in self
            .event_store
            .events()
            .iter()
            .filter(|event: &&RuntimeEvent| event.sequence >= start && event.sequence <= end)
        {
            if event.sequence != expected {
                return Err(TrustedPublicationError::EventRangeNotFound);
            }
            if event.task_id != task_id {
                return Err(TrustedPublicationError::EventTaskMismatch);
            }
            if event.sequence == end {
                found_end = true;
                break;
            }
            expected = expected
                .checked_add(1)
                .ok_or(TrustedPublicationError::InvalidEventRange)?;
        }

        if found_end {
            Ok(())
        } else {
            Err(TrustedPublicationError::EventRangeNotFound)
        }
    }
}

fn map_authority_error(error: SourceAuthorityError) -> TrustedPublicationError {
    match error {
        SourceAuthorityError::Unavailable => TrustedPublicationError::SourceAuthorityUnavailable,
        SourceAuthorityError::IntegrityFailure => {
            TrustedPublicationError::SourceAuthorityIntegrityFailure
        }
    }
}
