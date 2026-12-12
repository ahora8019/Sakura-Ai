use std::fs;
use std::io::Cursor;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

use sakura_core::{
    DatasetConfig, DatasetImportOptions, DatasetImporter, DatasetStore, EvidenceStatus,
    FileEventStore, GovernanceAssessment, GovernanceEvidence, GovernanceEvidenceResolver,
    GovernanceStatus, ProvenanceRegistry, QualityStatus, RedactionReviewEvidence,
    RedactionReviewResolver, RuntimeEvent, RuntimeEventKind, SourceAuthorityError,
    TrajectoryCandidate, TrustedPublicationRequest, TrustedPublicationService, TrustedSourceRecord,
    TrustedSourceResolver,
};

static NEXT_DIR: AtomicU64 = AtomicU64::new(0);

fn temp_root(label: &str) -> PathBuf {
    std::env::temp_dir().join(format!(
        "sakura-trusted-publication-{label}-{}-{}",
        std::process::id(),
        NEXT_DIR.fetch_add(1, Ordering::Relaxed)
    ))
}

fn candidate(id: &str, start: u64, end: u64, reviewed: bool) -> TrajectoryCandidate {
    let mut candidate =
        TrajectoryCandidate::new(id, "coding", "code.generate", start, end).unwrap();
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
    if reviewed {
        candidate.mark_reviewed().unwrap();
    }
    candidate
}

fn evidence() -> GovernanceEvidence {
    GovernanceEvidence {
        authorization: EvidenceStatus::Approved,
        consent: EvidenceStatus::Approved,
        license: EvidenceStatus::Approved,
        privacy: EvidenceStatus::Approved,
        quality: EvidenceStatus::Approved,
        review: EvidenceStatus::Approved,
        reviewer_ref: "reviewer:human-17".to_owned(),
        evidence_ref: "governance:evidence-42".to_owned(),
        trajectory_id: "trajectory-1".to_owned(),
        task_id: "task-1".to_owned(),
        source_ref: "event-store:primary".to_owned(),
        group_id: "conversation:one".to_owned(),
    }
}

struct TestAuthorities {
    source: TrustedSourceRecord,
    evidence: GovernanceEvidence,
    redaction: RedactionReviewEvidence,
}

impl TestAuthorities {
    fn for_event_store(path: &std::path::Path, input: &str, target: &str) -> Self {
        Self {
            source: TrustedSourceRecord {
                source_ref: "event-store:primary".to_owned(),
                event_store_path: path.to_path_buf(),
                group_id: "conversation:one".to_owned(),
            },
            evidence: evidence(),
            redaction: RedactionReviewEvidence {
                evidence_ref: "redaction:evidence-42".to_owned(),
                reviewer_ref: "reviewer:human-17".to_owned(),
                trajectory_id: "trajectory-1".to_owned(),
                task_id: "task-1".to_owned(),
                source_ref: "event-store:primary".to_owned(),
                group_id: "conversation:one".to_owned(),
                policy_id: "sakura.pii-redaction".to_owned(),
                policy_version: "1.0.0".to_owned(),
                payload_sha256: sakura_core::training_payload_sha256(input, target),
                approved: true,
            },
        }
    }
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

fn append_events(path: &PathBuf, events: &[(&str, RuntimeEventKind, &str)]) {
    let mut store = FileEventStore::open(path).unwrap();
    for (index, (task_id, kind, detail)) in events.iter().enumerate() {
        store
            .append(RuntimeEvent::new(
                index as u64 + 1,
                *task_id,
                *kind,
                *detail,
            ))
            .unwrap();
    }
}

fn request(
    id: &str,
    start: u64,
    end: u64,
    task_id: &str,
    input: &str,
    target: &str,
) -> TrustedPublicationRequest {
    TrustedPublicationRequest {
        candidate: candidate(id, start, end, true),
        input: input.to_owned(),
        target: target.to_owned(),
        source_ref: "event-store:primary".to_owned(),
        group_id: "conversation:one".to_owned(),
        event_sequence_start: start,
        event_sequence_end: end,
        task_id: task_id.to_owned(),
        governance_evidence: evidence(),
        redaction_evidence_ref: "redaction:evidence-42".to_owned(),
    }
}

fn config() -> DatasetConfig {
    DatasetConfig {
        dataset_id: "trusted-set".to_owned(),
        version: "1.0.0".to_owned(),
        preprocessing_revision: "trusted-publication-test-v1".to_owned(),
        seed: 23,
        train_basis_points: 8_000,
        validation_basis_points: 1_000,
        test_basis_points: 1_000,
    }
}

fn import_record(
    trajectory_id: &str,
    source_ref: &str,
    group_id: &str,
    start: u64,
    end: u64,
    input: &str,
    target: &str,
) -> String {
    serde_json::json!({
        "schema_version": "sakura.learning-import.v1",
        "trajectory_id": trajectory_id,
        "group_id": group_id,
        "task_type": "coding",
        "requested_capability": "code.generate",
        "source_ref": source_ref,
        "event_sequence_start": start,
        "event_sequence_end": end,
        "input": input,
        "target": target
    })
    .to_string()
}

#[test]
fn trusted_publication_survives_restart_and_imports_into_a_verified_dataset() {
    let root = temp_root("end-to-end");
    fs::create_dir_all(&root).unwrap();
    let event_path = root.join("runtime.events");
    append_events(
        &event_path,
        &[
            ("task-1", RuntimeEventKind::TaskAccepted, "accepted"),
            ("task-1", RuntimeEventKind::WorkerStarted, "started"),
            ("task-1", RuntimeEventKind::TaskCompleted, "completed"),
        ],
    );
    let registry_path = root.join("provenance.sqlite3");
    let payload_input = "write a parser";
    let payload_target = "implement parser";
    let result = {
        let events = FileEventStore::open(&event_path).unwrap();
        let authorities =
            TestAuthorities::for_event_store(&event_path, payload_input, payload_target);
        let registry = ProvenanceRegistry::open(&registry_path).unwrap();
        TrustedPublicationService::new(&events, &registry, &authorities, &authorities)
            .with_redaction_review_resolver(&authorities)
            .publish(request(
                "trajectory-1",
                1,
                3,
                "task-1",
                payload_input,
                payload_target,
            ))
            .unwrap()
    };

    let mut registry = ProvenanceRegistry::open(&registry_path).unwrap();
    let store = DatasetStore::new(root.join("datasets"));
    let source = format!(
        "{}\n",
        import_record(
            &result.trajectory_id,
            "event-store:primary",
            "conversation:one",
            1,
            3,
            payload_input,
            payload_target,
        )
    );
    let (_, manifest) =
        DatasetImporter::new(store.clone(), config(), DatasetImportOptions::default())
            .import(Cursor::new(source), &mut registry)
            .unwrap();

    assert_eq!(manifest.unique_examples, 1);
    assert_eq!(manifest.input_examples, 1);
    assert_eq!(store.verify("trusted-set", "1.0.0").unwrap(), manifest);
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn rejects_a_range_that_claims_an_event_that_does_not_exist() {
    let root = temp_root("gapped-range");
    fs::create_dir_all(&root).unwrap();
    let event_path = root.join("runtime.events");
    append_events(
        &event_path,
        &[
            ("task-1", RuntimeEventKind::TaskAccepted, "accepted"),
            ("task-1", RuntimeEventKind::TaskCompleted, "completed"),
        ],
    );
    let events = FileEventStore::open(&event_path).unwrap();
    let authorities = TestAuthorities::for_event_store(&event_path, "input", "target");
    let registry = ProvenanceRegistry::open(root.join("provenance.sqlite3")).unwrap();

    let mut publication = request("trajectory-1", 1, 3, "task-1", "input", "target");
    publication.candidate = candidate("trajectory-1", 1, 3, true);
    assert!(
        TrustedPublicationService::new(&events, &registry, &authorities, &authorities)
            .with_redaction_review_resolver(&authorities)
            .publish(publication)
            .is_err()
    );
    assert_eq!(registry.resolve("trajectory-1").unwrap(), None);
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn rejects_an_event_range_containing_another_tasks_event() {
    let root = temp_root("wrong-task");
    fs::create_dir_all(&root).unwrap();
    let event_path = root.join("runtime.events");
    append_events(
        &event_path,
        &[
            ("task-1", RuntimeEventKind::TaskAccepted, "accepted"),
            ("task-2", RuntimeEventKind::WorkerStarted, "started"),
            ("task-1", RuntimeEventKind::TaskCompleted, "completed"),
        ],
    );
    let events = FileEventStore::open(&event_path).unwrap();
    let authorities = TestAuthorities::for_event_store(&event_path, "input", "target");
    let registry = ProvenanceRegistry::open(root.join("provenance.sqlite3")).unwrap();

    assert!(
        TrustedPublicationService::new(&events, &registry, &authorities, &authorities)
            .with_redaction_review_resolver(&authorities)
            .publish(request("trajectory-1", 1, 3, "task-1", "input", "target"))
            .is_err()
    );
    assert_eq!(registry.resolve("trajectory-1").unwrap(), None);
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn unknown_or_denied_governance_evidence_fails_closed() {
    for status in [EvidenceStatus::Unknown, EvidenceStatus::Denied] {
        let root = temp_root("governance");
        fs::create_dir_all(&root).unwrap();
        let event_path = root.join("runtime.events");
        append_events(
            &event_path,
            &[("task-1", RuntimeEventKind::TaskCompleted, "completed")],
        );
        let events = FileEventStore::open(&event_path).unwrap();
        let mut authorities = TestAuthorities::for_event_store(&event_path, "input", "target");
        let registry = ProvenanceRegistry::open(root.join("provenance.sqlite3")).unwrap();
        let mut publication = request("trajectory-1", 1, 1, "task-1", "input", "target");
        publication.governance_evidence.consent = status;
        authorities.evidence.consent = status;

        assert!(
            TrustedPublicationService::new(&events, &registry, &authorities, &authorities)
                .with_redaction_review_resolver(&authorities)
                .publish(publication)
                .is_err()
        );
        assert_eq!(registry.resolve("trajectory-1").unwrap(), None);
        fs::remove_dir_all(root).unwrap();
    }
}

#[test]
fn candidate_must_already_be_reviewed() {
    let root = temp_root("unreviewed");
    fs::create_dir_all(&root).unwrap();
    let event_path = root.join("runtime.events");
    append_events(
        &event_path,
        &[("task-1", RuntimeEventKind::TaskCompleted, "completed")],
    );
    let events = FileEventStore::open(&event_path).unwrap();
    let authorities = TestAuthorities::for_event_store(&event_path, "input", "target");
    let registry = ProvenanceRegistry::open(root.join("provenance.sqlite3")).unwrap();
    let mut publication = request("trajectory-1", 1, 1, "task-1", "input", "target");
    publication.candidate = candidate("trajectory-1", 1, 1, false);

    assert!(
        TrustedPublicationService::new(&events, &registry, &authorities, &authorities)
            .with_redaction_review_resolver(&authorities)
            .publish(publication)
            .is_err()
    );
    assert_eq!(registry.resolve("trajectory-1").unwrap(), None);
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn duplicate_trajectory_id_never_overwrites_the_first_registration() {
    let root = temp_root("duplicate");
    fs::create_dir_all(&root).unwrap();
    let event_path = root.join("runtime.events");
    append_events(
        &event_path,
        &[("task-1", RuntimeEventKind::TaskCompleted, "completed")],
    );
    let events = FileEventStore::open(&event_path).unwrap();
    let authorities = TestAuthorities::for_event_store(&event_path, "input", "target");
    let registry = ProvenanceRegistry::open(root.join("provenance.sqlite3")).unwrap();
    let service = TrustedPublicationService::new(&events, &registry, &authorities, &authorities)
        .with_redaction_review_resolver(&authorities);

    let first = service
        .publish(request("trajectory-1", 1, 1, "task-1", "input", "target"))
        .unwrap();
    assert!(service
        .publish(request("trajectory-1", 1, 1, "task-1", "input", "target"))
        .is_err());
    let stored = registry.resolve("trajectory-1").unwrap().unwrap();

    assert_eq!(stored.payload_sha256(), first.payload_sha256);
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn payload_digest_is_recomputed_and_mutated_target_cannot_import_as_original() {
    let root = temp_root("payload-mutation");
    fs::create_dir_all(&root).unwrap();
    let event_path = root.join("runtime.events");
    append_events(
        &event_path,
        &[("task-1", RuntimeEventKind::TaskCompleted, "completed")],
    );
    let events = FileEventStore::open(&event_path).unwrap();
    let authorities =
        TestAuthorities::for_event_store(&event_path, "original input", "mutated target");
    let registry_path = root.join("provenance.sqlite3");
    let registry = ProvenanceRegistry::open(&registry_path).unwrap();
    let result = TrustedPublicationService::new(&events, &registry, &authorities, &authorities)
        .with_redaction_review_resolver(&authorities)
        .publish(request(
            "trajectory-1",
            1,
            1,
            "task-1",
            "original input",
            "mutated target",
        ))
        .unwrap();
    assert_ne!(
        result.payload_sha256,
        sakura_core::training_payload_sha256("original input", "original target")
    );
    drop(registry);

    let mut reopened = ProvenanceRegistry::open(&registry_path).unwrap();
    let store = DatasetStore::new(root.join("datasets"));
    let source = format!(
        "{}\n",
        import_record(
            "trajectory-1",
            "event-store:primary",
            "conversation:one",
            1,
            1,
            "original input",
            "original target",
        )
    );
    assert!(
        DatasetImporter::new(store, config(), DatasetImportOptions::default())
            .import(Cursor::new(source), &mut reopened)
            .is_err()
    );
    fs::remove_dir_all(root).unwrap();
}
