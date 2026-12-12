use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use sakura_core::{
    EvidenceStatus, FileEventStore, GovernanceEvidence, GovernanceEvidenceResolver,
    ProvenanceRegistry, RedactionReviewEvidence, RedactionReviewResolver, RuntimeEvent,
    RuntimeEventKind, SourceAuthorityError, TrustedPublicationError,
    TrustedPublicationRequest, TrustedPublicationService, TrustedSourceRecord,
    TrustedSourceResolver,
};

static NEXT_DIR: AtomicU64 = AtomicU64::new(0);

struct TestAuthorities {
    source: TrustedSourceRecord,
    evidence: GovernanceEvidence,
    redaction: RedactionReviewEvidence,
}

impl TrustedSourceResolver for TestAuthorities {
    fn resolve_source(
        &self,
        source_ref: &str,
    ) -> Result<Option<TrustedSourceRecord>, SourceAuthorityError> {
        Ok((source_ref == self.source.source_ref).then(|| self.source.clone()))
    }
}

impl GovernanceEvidenceResolver for TestAuthorities {
    fn resolve_evidence(
        &self,
        evidence_ref: &str,
    ) -> Result<Option<GovernanceEvidence>, SourceAuthorityError> {
        Ok((evidence_ref == self.evidence.evidence_ref).then(|| self.evidence.clone()))
    }
}

impl RedactionReviewResolver for TestAuthorities {
    fn resolve_redaction_review(
        &self,
        evidence_ref: &str,
    ) -> Result<Option<RedactionReviewEvidence>, SourceAuthorityError> {
        Ok((evidence_ref == self.redaction.evidence_ref).then(|| self.redaction.clone()))
    }
}

fn temp_root() -> PathBuf {
    std::env::temp_dir().join(format!(
        "sakura-authority-{}-{}",
        std::process::id(),
        NEXT_DIR.fetch_add(1, Ordering::Relaxed)
    ))
}

fn setup(root: &Path) -> (FileEventStore, ProvenanceRegistry, TestAuthorities) {
    fs::create_dir_all(root).unwrap();
    let event_path = root.join("runtime.events");
    let mut events = FileEventStore::open(&event_path).unwrap();
    events
        .append(RuntimeEvent::new(
            1,
            "task-1",
            RuntimeEventKind::TaskCompleted,
            "done",
        ))
        .unwrap();

    let registry = ProvenanceRegistry::open(root.join("provenance.sqlite3")).unwrap();
    let authorities = TestAuthorities {
        source: TrustedSourceRecord {
            source_ref: "source:primary".to_owned(),
            event_store_path: event_path,
            group_id: "group:conversation-1".to_owned(),
        },
        evidence: GovernanceEvidence {
            authorization: EvidenceStatus::Approved,
            consent: EvidenceStatus::Approved,
            license: EvidenceStatus::Approved,
            privacy: EvidenceStatus::Approved,
            quality: EvidenceStatus::Approved,
            review: EvidenceStatus::Approved,
            reviewer_ref: "reviewer:17".to_owned(),
            evidence_ref: "evidence:42".to_owned(),
            trajectory_id: "trajectory-1".to_owned(),
            task_id: "task-1".to_owned(),
            source_ref: "source:primary".to_owned(),
            group_id: "group:conversation-1".to_owned(),
        },
        redaction: RedactionReviewEvidence {
            evidence_ref: "redaction:42".to_owned(),
            reviewer_ref: "reviewer:17".to_owned(),
            trajectory_id: "trajectory-1".to_owned(),
            task_id: "task-1".to_owned(),
            source_ref: "source:primary".to_owned(),
            group_id: "group:conversation-1".to_owned(),
            policy_id: "sakura.pii-redaction".to_owned(),
            policy_version: "1.0.0".to_owned(),
            payload_sha256: sakura_core::training_payload_sha256("input", "target"),
            approved: true,
        },
    };
    (events, registry, authorities)
}

fn request(source_ref: &str, evidence_ref: &str, group_id: &str) -> TrustedPublicationRequest {
    TrustedPublicationRequest {
        candidate: {
            let mut candidate = sakura_core::TrajectoryCandidate::new(
                "trajectory-1",
                "coding",
                "code.generate",
                1,
                1,
            )
            .unwrap();
            candidate.mark_redacted().unwrap();
            candidate
                .validate(
                    sakura_core::GovernanceAssessment {
                        authorization: sakura_core::GovernanceStatus::Approved,
                        consent: sakura_core::GovernanceStatus::Approved,
                        license: sakura_core::GovernanceStatus::Approved,
                        privacy: sakura_core::GovernanceStatus::Approved,
                    },
                    sakura_core::QualityStatus::Passed,
                )
                .unwrap();
            candidate.mark_reviewed().unwrap();
            candidate
        },
        input: "input".to_owned(),
        target: "target".to_owned(),
        source_ref: source_ref.to_owned(),
        group_id: group_id.to_owned(),
        event_sequence_start: 1,
        event_sequence_end: 1,
        task_id: "task-1".to_owned(),
        governance_evidence: GovernanceEvidence {
            authorization: EvidenceStatus::Approved,
            consent: EvidenceStatus::Approved,
            license: EvidenceStatus::Approved,
            privacy: EvidenceStatus::Approved,
            quality: EvidenceStatus::Approved,
            review: EvidenceStatus::Approved,
            reviewer_ref: "reviewer:17".to_owned(),
            evidence_ref: evidence_ref.to_owned(),
            trajectory_id: "trajectory-1".to_owned(),
            task_id: "task-1".to_owned(),
            source_ref: source_ref.to_owned(),
            group_id: group_id.to_owned(),
        },
        redaction_evidence_ref: "redaction:42".to_owned(),
    }
}

#[test]
fn publication_resolves_source_and_governance_from_authoritative_resolvers() {
    let root = temp_root();
    let (events, registry, authorities) = setup(&root);
    let service = TrustedPublicationService::new(&events, &registry, &authorities, &authorities)
        .with_redaction_review_resolver(&authorities);

    let published = service
        .publish(request(
            "source:primary",
            "evidence:42",
            "group:conversation-1",
        ))
        .unwrap();

    assert_eq!(published.trajectory_id, "trajectory-1");
    assert!(registry.resolve("trajectory-1").unwrap().is_some());
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn rejects_a_source_reference_that_does_not_resolve() {
    let root = temp_root();
    let (events, registry, authorities) = setup(&root);
    let service = TrustedPublicationService::new(&events, &registry, &authorities, &authorities)
        .with_redaction_review_resolver(&authorities);

    assert_eq!(
        service
            .publish(request(
                "source:forged",
                "evidence:42",
                "group:conversation-1",
            ))
            .unwrap_err(),
        TrustedPublicationError::SourceNotAuthorized
    );
    assert!(registry.resolve("trajectory-1").unwrap().is_none());
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn rejects_source_bound_to_a_different_event_store() {
    let root = temp_root();
    let (events, registry, mut authorities) = setup(&root);
    authorities.source.event_store_path = root.join("other.events");
    let service = TrustedPublicationService::new(&events, &registry, &authorities, &authorities)
        .with_redaction_review_resolver(&authorities);

    assert_eq!(
        service
            .publish(request(
                "source:primary",
                "evidence:42",
                "group:conversation-1",
            ))
            .unwrap_err(),
        TrustedPublicationError::SourceNotAuthorized
    );
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn rejects_governance_evidence_not_bound_to_the_exact_publication() {
    let root = temp_root();
    let (events, registry, mut authorities) = setup(&root);
    authorities.evidence.task_id = "another-task".to_owned();
    let service = TrustedPublicationService::new(&events, &registry, &authorities, &authorities)
        .with_redaction_review_resolver(&authorities);

    assert_eq!(
        service
            .publish(request(
                "source:primary",
                "evidence:42",
                "group:conversation-1",
            ))
            .unwrap_err(),
        TrustedPublicationError::GovernanceEvidenceMismatch
    );
    assert!(registry.resolve("trajectory-1").unwrap().is_none());
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn rejects_governance_evidence_that_is_missing_or_not_approved() {
    let root = temp_root();
    let (events, registry, mut authorities) = setup(&root);
    authorities.evidence.consent = EvidenceStatus::Denied;
    let service = TrustedPublicationService::new(&events, &registry, &authorities, &authorities)
        .with_redaction_review_resolver(&authorities);

    assert_eq!(
        service
            .publish(request(
                "source:primary",
                "evidence:42",
                "group:conversation-1",
            ))
            .unwrap_err(),
        TrustedPublicationError::GovernanceNotApproved
    );
    assert!(registry.resolve("trajectory-1").unwrap().is_none());
    fs::remove_dir_all(root).unwrap();
}

struct FailingAuthorities {
    error: SourceAuthorityError,
}

impl TrustedSourceResolver for FailingAuthorities {
    fn resolve_source(
        &self,
        _source_ref: &str,
    ) -> Result<Option<TrustedSourceRecord>, SourceAuthorityError> {
        Err(self.error)
    }
}

impl GovernanceEvidenceResolver for FailingAuthorities {
    fn resolve_evidence(
        &self,
        _evidence_ref: &str,
    ) -> Result<Option<GovernanceEvidence>, SourceAuthorityError> {
        Err(self.error)
    }
}

impl RedactionReviewResolver for FailingAuthorities {
    fn resolve_redaction_review(
        &self,
        _evidence_ref: &str,
    ) -> Result<Option<RedactionReviewEvidence>, SourceAuthorityError> {
        Err(self.error)
    }
}

#[test]
fn rejects_missing_governance_evidence() {
    let root = temp_root();
    let (events, registry, authorities) = setup(&root);
    let service = TrustedPublicationService::new(&events, &registry, &authorities, &authorities)
        .with_redaction_review_resolver(&authorities);

    assert_eq!(
        service
            .publish(request(
                "source:primary",
                "evidence:missing",
                "group:conversation-1",
            ))
            .unwrap_err(),
        TrustedPublicationError::GovernanceEvidenceNotFound
    );
    assert!(registry.resolve("trajectory-1").unwrap().is_none());
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn authority_backend_unavailability_fails_closed() {
    let root = temp_root();
    let (events, registry, _) = setup(&root);
    let failing = FailingAuthorities {
        error: SourceAuthorityError::Unavailable,
    };
    let service = TrustedPublicationService::new(&events, &registry, &failing, &failing)
        .with_redaction_review_resolver(&failing);

    assert_eq!(
        service
            .publish(request(
                "source:primary",
                "evidence:42",
                "group:conversation-1",
            ))
            .unwrap_err(),
        TrustedPublicationError::SourceAuthorityUnavailable
    );
    assert!(registry.resolve("trajectory-1").unwrap().is_none());
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn authority_integrity_failure_fails_closed() {
    let root = temp_root();
    let (events, registry, _) = setup(&root);
    let failing = FailingAuthorities {
        error: SourceAuthorityError::IntegrityFailure,
    };
    let service = TrustedPublicationService::new(&events, &registry, &failing, &failing)
        .with_redaction_review_resolver(&failing);

    assert_eq!(
        service
            .publish(request(
                "source:primary",
                "evidence:42",
                "group:conversation-1",
            ))
            .unwrap_err(),
        TrustedPublicationError::SourceAuthorityIntegrityFailure
    );
    assert!(registry.resolve("trajectory-1").unwrap().is_none());
    fs::remove_dir_all(root).unwrap();
}
