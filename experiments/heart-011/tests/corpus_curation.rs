use heart011_transformer::data::{
    audit_near_duplicate_documents, CorpusBuildConfig, CorpusDocument, CuratedCorpus,
    DataPipelineError, NearDuplicateConfig, NearDuplicateResolution, NearDuplicateReview,
    NearDuplicateReviewDecision,
};

fn document(document_id: &str, text: &str) -> CorpusDocument {
    CorpusDocument {
        document_id: document_id.to_owned(),
        text: text.to_owned(),
    }
}

fn source_documents() -> Vec<CorpusDocument> {
    vec![
        document(
            "a-original",
            "a careful assistant builds reliable software systems",
        ),
        document(
            "b-copy",
            "a careful assistant builds reliable software tools",
        ),
        document(
            "c-unique",
            "astronomy telescopes galaxies stars and distant nebulae",
        ),
        document(
            "d-unique",
            "botanical gardens preserve rare plants and old trees",
        ),
        document(
            "e-unique",
            "ancient pottery reveals trade routes and daily life",
        ),
    ]
}

fn audit_config() -> NearDuplicateConfig {
    NearDuplicateConfig {
        shingle_size: 3,
        threshold_ppm: 800_000,
    }
}

fn review_for(
    documents: &[CorpusDocument],
    resolution: NearDuplicateResolution,
) -> NearDuplicateReview {
    let report = audit_near_duplicate_documents(documents, audit_config()).unwrap();
    assert_eq!(report.candidates.len(), 1);
    let pair = &report.candidates[0];

    NearDuplicateReview {
        audit_sha256: report.audit_sha256,
        reviewer_id: "curator-test-01".to_owned(),
        record_id: "review-run-2026-001".to_owned(),
        decisions: vec![NearDuplicateReviewDecision {
            document_id_a: pair.document_id_a.clone(),
            document_id_b: pair.document_id_b.clone(),
            resolution,
            rationale: "Reviewed the source records and compared the exact text.".to_owned(),
        }],
    }
}

#[test]
fn review_record_round_trips_and_rejects_corruption_or_trailing_bytes() {
    let documents = source_documents();
    let review = review_for(
        &documents,
        NearDuplicateResolution::QuarantineDocument {
            document_id: "b-copy".to_owned(),
        },
    );
    let encoded = review.to_bytes().unwrap();
    let decoded = NearDuplicateReview::from_bytes(&encoded).unwrap();
    assert_eq!(decoded, review);

    let mut corrupted = encoded.clone();
    corrupted[12] ^= 0x40;
    assert_eq!(
        NearDuplicateReview::from_bytes(&corrupted),
        Err(DataPipelineError::InvalidReviewRecord)
    );

    let mut trailing = encoded;
    trailing.push(0);
    assert_eq!(
        NearDuplicateReview::from_bytes(&trailing),
        Err(DataPipelineError::InvalidReviewRecord)
    );
}

#[test]
fn every_reported_candidate_requires_exactly_one_curator_decision() {
    let documents = source_documents();
    let report = audit_near_duplicate_documents(&documents, audit_config()).unwrap();
    let incomplete = NearDuplicateReview {
        audit_sha256: report.audit_sha256,
        reviewer_id: "curator-test-01".to_owned(),
        record_id: "review-run-2026-002".to_owned(),
        decisions: Vec::new(),
    };

    assert_eq!(
        CuratedCorpus::apply_near_duplicate_review(&documents, &report, &incomplete),
        Err(DataPipelineError::IncompleteReview)
    );
}

#[test]
fn stale_or_modified_source_documents_cannot_reuse_a_review_record() {
    let documents = source_documents();
    let report = audit_near_duplicate_documents(&documents, audit_config()).unwrap();
    let review = review_for(
        &documents,
        NearDuplicateResolution::QuarantineDocument {
            document_id: "b-copy".to_owned(),
        },
    );
    let mut changed = documents.clone();
    changed[0].text.push_str(" modified after review");

    assert_eq!(
        CuratedCorpus::apply_near_duplicate_review(&changed, &report, &review),
        Err(DataPipelineError::ReviewAuditMismatch)
    );
}

#[test]
fn quarantine_decision_removes_only_the_selected_document_and_preserves_review_hash() {
    let documents = source_documents();
    let report = audit_near_duplicate_documents(&documents, audit_config()).unwrap();
    let review = review_for(
        &documents,
        NearDuplicateResolution::QuarantineDocument {
            document_id: "b-copy".to_owned(),
        },
    );

    let curated = CuratedCorpus::apply_near_duplicate_review(&documents, &report, &review).unwrap();

    assert_eq!(curated.documents.len(), 4);
    assert!(!curated
        .documents
        .iter()
        .any(|document| document.document_id == "b-copy"));
    assert_eq!(curated.quarantined_document_ids, vec!["b-copy"]);
    assert_ne!(curated.review_sha256, [0; 32]);
    assert_ne!(curated.source_documents_sha256, [0; 32]);
}

#[test]
fn keep_both_is_a_recorded_resolution_and_dataset_manifest_binds_the_review() {
    let documents = source_documents();
    let report = audit_near_duplicate_documents(&documents, audit_config()).unwrap();
    let review = review_for(&documents, NearDuplicateResolution::KeepBoth);

    let curated = CuratedCorpus::apply_near_duplicate_review(&documents, &report, &review).unwrap();
    assert!(curated.quarantined_document_ids.is_empty());
    assert_eq!(curated.documents.len(), documents.len());

    let expected_review_hash = curated.review_sha256;
    let dataset = curated
        .build_training_dataset(
            CorpusBuildConfig {
                corpus_id: "reviewed-fixture-v1".to_owned(),
                corpus_license: "synthetic-test-data".to_owned(),
                split_seed: 17,
                context_length: 16,
            },
            [0xA5; 32],
        )
        .unwrap();
    let manifest = dataset.run_manifest(2, false, 19).unwrap();

    assert_eq!(manifest.curation_review_sha256, expected_review_hash);
    assert_eq!(manifest.source_manifest_sha256, [0xA5; 32]);
    assert_eq!(manifest.corpus_sha256, dataset.corpus_sha256());
}

#[test]
fn quarantine_decision_must_name_one_of_the_candidate_documents() {
    let documents = source_documents();
    let report = audit_near_duplicate_documents(&documents, audit_config()).unwrap();
    let pair = &report.candidates[0];
    let invalid = NearDuplicateReview {
        audit_sha256: report.audit_sha256,
        reviewer_id: "curator-test-01".to_owned(),
        record_id: "review-run-2026-003".to_owned(),
        decisions: vec![NearDuplicateReviewDecision {
            document_id_a: pair.document_id_a.clone(),
            document_id_b: pair.document_id_b.clone(),
            resolution: NearDuplicateResolution::QuarantineDocument {
                document_id: "c-unique".to_owned(),
            },
            rationale: "This identifier is not a member of the reviewed pair.".to_owned(),
        }],
    };

    assert_eq!(
        CuratedCorpus::apply_near_duplicate_review(&documents, &report, &invalid),
        Err(DataPipelineError::InvalidReviewRecord)
    );
}

#[test]
fn curated_corpus_rejects_mutation_before_dataset_splitting() {
    let documents = source_documents();
    let report = audit_near_duplicate_documents(&documents, audit_config()).unwrap();
    let review = review_for(
        &documents,
        NearDuplicateResolution::QuarantineDocument {
            document_id: "b-copy".to_owned(),
        },
    );
    let mut curated =
        CuratedCorpus::apply_near_duplicate_review(&documents, &report, &review).unwrap();

    curated.documents.truncate(2);
    assert_eq!(
        curated.build_training_dataset(
            CorpusBuildConfig {
                corpus_id: "reviewed-fixture-v1".to_owned(),
                corpus_license: "synthetic-test-data".to_owned(),
                split_seed: 17,
                context_length: 16,
            },
            [0xA5; 32],
        ),
        Err(DataPipelineError::ReviewAuditMismatch)
    );
}

#[test]
fn curated_documents_cannot_be_modified_after_review_before_training() {
    let documents = source_documents();
    let report = audit_near_duplicate_documents(&documents, audit_config()).unwrap();
    let review = review_for(
        &documents,
        NearDuplicateResolution::QuarantineDocument {
            document_id: "b-copy".to_owned(),
        },
    );
    let mut curated =
        CuratedCorpus::apply_near_duplicate_review(&documents, &report, &review).unwrap();
    curated.documents[0].text.push_str(" unreviewed mutation");

    assert_eq!(
        curated.build_training_dataset(
            CorpusBuildConfig {
                corpus_id: "reviewed-fixture-v1".to_owned(),
                corpus_license: "synthetic-test-data".to_owned(),
                split_seed: 17,
                context_length: 16,
            },
            [0xA5; 32],
        ),
        Err(DataPipelineError::ReviewAuditMismatch)
    );
}

#[test]
fn review_rejects_keep_both_and_quarantine_conflicts_for_shared_documents() {
    let documents = vec![
        document("a", "identical shared software review text"),
        document("b", "identical shared software review text"),
        document("c", "identical shared software review text"),
    ];
    let report = audit_near_duplicate_documents(&documents, audit_config()).unwrap();
    assert_eq!(report.candidates.len(), 3);

    let decisions = report
        .candidates
        .iter()
        .map(|pair| NearDuplicateReviewDecision {
            document_id_a: pair.document_id_a.clone(),
            document_id_b: pair.document_id_b.clone(),
            resolution: if pair.document_id_a == "a" && pair.document_id_b == "c" {
                NearDuplicateResolution::QuarantineDocument {
                    document_id: "a".to_owned(),
                }
            } else {
                NearDuplicateResolution::KeepBoth
            },
            rationale: "Conflict-detection fixture.".to_owned(),
        })
        .collect();
    let review = NearDuplicateReview {
        audit_sha256: report.audit_sha256,
        reviewer_id: "curator-test-04".to_owned(),
        record_id: "review-run-2026-004".to_owned(),
        decisions,
    };

    assert_eq!(
        CuratedCorpus::apply_near_duplicate_review(&documents, &report, &review),
        Err(DataPipelineError::ConflictingReviewDecisions)
    );
}

#[test]
fn keep_both_review_candidates_are_kept_in_the_same_train_validation_or_test_split() {
    let documents = source_documents();
    let review = review_for(&documents, NearDuplicateResolution::KeepBoth);
    let curated = CuratedCorpus::apply_near_duplicate_review(
        &documents,
        &audit_near_duplicate_documents(&documents, audit_config()).unwrap(),
        &review,
    )
    .unwrap();
    let dataset = curated
        .build_training_dataset(
            CorpusBuildConfig {
                corpus_id: "reviewed-fixture-v1".to_owned(),
                corpus_license: "synthetic-test-data".to_owned(),
                split_seed: 1,
                context_length: 16,
            },
            [0xA5; 32],
        )
        .unwrap();

    let split_for = |document_id: &str| {
        let splits = [
            ("train", dataset.train_samples()),
            ("validation", dataset.validation_samples()),
            ("test", dataset.test_samples()),
        ];
        let matching = splits
            .iter()
            .filter(|(_, samples)| {
                samples
                    .iter()
                    .any(|sample| sample.document_id == document_id)
            })
            .map(|(name, _)| *name)
            .collect::<Vec<_>>();
        assert_eq!(matching.len(), 1);
        matching[0]
    };

    assert_eq!(split_for("a-original"), split_for("b-copy"));
}


#[test]
fn transitive_keep_both_components_are_never_split_across_evaluation_sets() {
    let mut documents = source_documents();
    documents[2].text = "a careful assistant builds reliable software platforms".to_owned();
    let report = audit_near_duplicate_documents(&documents, audit_config()).unwrap();
    assert_eq!(report.candidates.len(), 3);

    let review = NearDuplicateReview {
        audit_sha256: report.audit_sha256,
        reviewer_id: "curator-test-04".to_owned(),
        record_id: "review-run-transitive-001".to_owned(),
        decisions: report
            .candidates
            .iter()
            .map(|pair| NearDuplicateReviewDecision {
                document_id_a: pair.document_id_a.clone(),
                document_id_b: pair.document_id_b.clone(),
                resolution: NearDuplicateResolution::KeepBoth,
                rationale: "All three synthetic source records are retained together.".to_owned(),
            })
            .collect(),
    };
    let curated =
        CuratedCorpus::apply_near_duplicate_review(&documents, &report, &review).unwrap();
    let dataset = curated
        .build_training_dataset(
            CorpusBuildConfig {
                corpus_id: "transitive-reviewed-fixture-v1".to_owned(),
                corpus_license: "synthetic-test-data".to_owned(),
                split_seed: 31,
                context_length: 16,
            },
            [0x31; 32],
        )
        .unwrap();

    let split_for = |document_id: &str| {
        let splits = [
            ("train", dataset.train_samples()),
            ("validation", dataset.validation_samples()),
            ("test", dataset.test_samples()),
        ];
        let matching = splits
            .iter()
            .filter(|(_, samples)| {
                samples
                    .iter()
                    .any(|sample| sample.document_id == document_id)
            })
            .map(|(name, _)| *name)
            .collect::<Vec<_>>();
        assert_eq!(matching.len(), 1);
        matching[0]
    };

    let original_split = split_for("a-original");
    assert_eq!(original_split, split_for("b-copy"));
    assert_eq!(original_split, split_for("c-unique"));
}

#[test]
fn reviewed_dataset_rejects_fewer_than_three_independent_split_groups() {
    let mut documents = source_documents();
    documents.truncate(3);
    let review = review_for(&documents, NearDuplicateResolution::KeepBoth);
    let report = audit_near_duplicate_documents(&documents, audit_config()).unwrap();
    let curated =
        CuratedCorpus::apply_near_duplicate_review(&documents, &report, &review).unwrap();

    assert_eq!(
        curated.build_training_dataset(
            CorpusBuildConfig {
                corpus_id: "too-few-groups-v1".to_owned(),
                corpus_license: "synthetic-test-data".to_owned(),
                split_seed: 17,
                context_length: 16,
            },
            [0x17; 32],
        ),
        Err(DataPipelineError::TooFewSplitGroups)
    );
}
