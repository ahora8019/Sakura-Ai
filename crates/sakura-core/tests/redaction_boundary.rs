use sakura_core::{
    EvidenceStatus, FileEventStore, GovernanceAssessment, GovernanceEvidence,
    GovernanceEvidenceResolver, GovernanceStatus, ProvenanceRegistry, QualityStatus,
    RedactionReviewEvidence, RedactionReviewResolver, RuntimeEvent, RuntimeEventKind,
    SourceAuthorityError, TrajectoryCandidate, TrustedPublicationRequest,
    TrustedPublicationService, TrustedSourceRecord, TrustedSourceResolver,
};

use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT_DIR: AtomicU64 = AtomicU64::new(0);

fn root() -> PathBuf {
    std::env::temp_dir().join(format!(
        "sakura-redaction-boundary-{}-{}",
        std::process::id(),
        NEXT_DIR.fetch_add(1, Ordering::Relaxed)
    ))
}

fn candidate() -> TrajectoryCandidate {
    let mut candidate =
        TrajectoryCandidate::new("trajectory-1", "coding", "code.generate", 1, 1).unwrap();
    candidate.mark_redacted().unwrap();
    candidate
        .validate(
            GovernanceAssessment {
                authorization: GovernanceStatus::Approved,
                consent: GovernanceStatus::Approved,
                license: GovernanceStatus::Approved,
                privacy: GovernanceStatus::Approved,
            },
            QualityStatus::Passed,
        )
        .unwrap();
    candidate.mark_reviewed().unwrap();
    candidate
}

fn governance() -> GovernanceEvidence {
    GovernanceEvidence {
        authorization: EvidenceStatus::Approved,
        consent: EvidenceStatus::Approved,
        license: EvidenceStatus::Approved,
        privacy: EvidenceStatus::Approved,
        quality: EvidenceStatus::Approved,
        review: EvidenceStatus::Approved,
        reviewer_ref: "reviewer:17".to_owned(),
        evidence_ref: "governance:42".to_owned(),
        trajectory_id: "trajectory-1".to_owned(),
        task_id: "task-1".to_owned(),
        source_ref: "source:1".to_owned(),
        group_id: "group:1".to_owned(),
    }
}

fn redaction(payload_sha256: &str) -> RedactionReviewEvidence {
    RedactionReviewEvidence {
        evidence_ref: "redaction:42".to_owned(),
        reviewer_ref: "reviewer:17".to_owned(),
        trajectory_id: "trajectory-1".to_owned(),
        task_id: "task-1".to_owned(),
        source_ref: "source:1".to_owned(),
        group_id: "group:1".to_owned(),
        policy_id: "sakura.pii-redaction".to_owned(),
        policy_version: "1.0.0".to_owned(),
        payload_sha256: payload_sha256.to_owned(),
        approved: true,
    }
}

struct Authorities {
    source: TrustedSourceRecord,
    governance: GovernanceEvidence,
    redaction: RedactionReviewEvidence,
}

impl TrustedSourceResolver for Authorities {
    fn resolve_source(
        &self,
        source_ref: &str,
    ) -> Result<Option<TrustedSourceRecord>, SourceAuthorityError> {
        Ok((source_ref == self.source.source_ref).then(|| self.source.clone()))
    }
}

impl GovernanceEvidenceResolver for Authorities {
    fn resolve_evidence(
        &self,
        evidence_ref: &str,
    ) -> Result<Option<GovernanceEvidence>, SourceAuthorityError> {
        Ok((evidence_ref == self.governance.evidence_ref).then(|| self.governance.clone()))
    }
}

impl RedactionReviewResolver for Authorities {
    fn resolve_redaction_review(
        &self,
        evidence_ref: &str,
    ) -> Result<Option<RedactionReviewEvidence>, SourceAuthorityError> {
        Ok((evidence_ref == self.redaction.evidence_ref).then(|| self.redaction.clone()))
    }
}

fn request(input: &str, target: &str) -> TrustedPublicationRequest {
    TrustedPublicationRequest {
        candidate: candidate(),
        input: input.to_owned(),
        target: target.to_owned(),
        source_ref: "source:1".to_owned(),
        group_id: "group:1".to_owned(),
        event_sequence_start: 1,
        event_sequence_end: 1,
        task_id: "task-1".to_owned(),
        governance_evidence: governance(),
        redaction_evidence_ref: "redaction:42".to_owned(),
    }
}

fn setup(
    label: &str,
    payload_sha256: &str,
) -> (PathBuf, FileEventStore, ProvenanceRegistry, Authorities) {
    let root = root();
    fs::create_dir_all(&root).unwrap();
    let event_path = root.join("events.log");
    let mut events = FileEventStore::open(&event_path).unwrap();
    events
        .append(RuntimeEvent::new(
            1,
            "task-1",
            RuntimeEventKind::TaskCompleted,
            "completed",
        ))
        .unwrap();
    let events = FileEventStore::open(&event_path).unwrap();
    let authorities = Authorities {
        source: TrustedSourceRecord {
            source_ref: "source:1".to_owned(),
            event_store_path: event_path,
            group_id: "group:1".to_owned(),
        },
        governance: governance(),
        redaction: redaction(payload_sha256),
    };
    let registry = ProvenanceRegistry::open(root.join(format!("{label}.sqlite3"))).unwrap();
    (root, events, registry, authorities)
}

#[test]
fn publication_rejects_redaction_receipt_for_different_payload() {
    let (root, events, registry, authorities) = setup("mismatch", &"0".repeat(64));
    let service = TrustedPublicationService::new(&events, &registry, &authorities, &authorities)
        .with_redaction_review_resolver(&authorities);

    let result = service.publish(request("redacted input", "redacted target"));

    assert_eq!(
        result.unwrap_err().code(),
        "trusted_publication.redaction_evidence_mismatch"
    );
    assert_eq!(registry.resolve("trajectory-1").unwrap(), None);
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn publication_rejects_unapproved_redaction_receipt() {
    let payload_sha256 = sakura_core::training_payload_sha256("redacted input", "redacted target");
    let (root, events, registry, mut authorities) = setup("denied", &payload_sha256);
    authorities.redaction.approved = false;
    let service = TrustedPublicationService::new(&events, &registry, &authorities, &authorities)
        .with_redaction_review_resolver(&authorities);

    let result = service.publish(request("redacted input", "redacted target"));

    assert_eq!(
        result.unwrap_err().code(),
        "trusted_publication.redaction_not_approved"
    );
    assert_eq!(registry.resolve("trajectory-1").unwrap(), None);
    fs::remove_dir_all(root).unwrap();
}
