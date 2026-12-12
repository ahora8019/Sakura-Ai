use sha2::Digest;

use sakura_core::{
    DatasetBuilder, DatasetConfig, DatasetError, DatasetManifest, DatasetSplit, EligibilityStatus,
    GovernanceAssessment, GovernanceStatus, QualityStatus, TrainingExample, TrajectoryCandidate,
};

fn published_candidate(id: &str, _group: &str) -> TrajectoryCandidate {
    let mut candidate = TrajectoryCandidate::new(id, "tool_task", "code.review", 1, 2)
        .expect("candidate metadata should be valid");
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
    candidate.publish().unwrap();
    assert_eq!(candidate.status(), EligibilityStatus::Published);
    candidate
}

fn example(id: &str, group: &str, input: &str, target: &str) -> TrainingExample {
    TrainingExample::from_published(&published_candidate(id, group), group, input, target)
        .expect("published candidate should become a training example")
}

fn config() -> DatasetConfig {
    DatasetConfig {
        dataset_id: "sakura-synthetic".to_owned(),
        version: "0.1.0".to_owned(),
        preprocessing_revision: "test-revision-1".to_owned(),
        seed: 42,
        train_basis_points: 8_000,
        validation_basis_points: 1_000,
        test_basis_points: 1_000,
    }
}

#[test]
fn training_example_requires_a_published_candidate() {
    let candidate = TrajectoryCandidate::new("candidate-1", "task", "capability", 1, 1).unwrap();
    let result = TrainingExample::from_published(&candidate, "group-1", "input", "target");
    assert_eq!(result, Err(DatasetError::CandidateNotPublished));
}

#[test]
fn training_example_rejects_empty_content_and_group_identity() {
    let candidate = published_candidate("candidate-2", "group-2");
    assert_eq!(
        TrainingExample::from_published(&candidate, "", "input", "target"),
        Err(DatasetError::EmptyField { field: "group_id" })
    );
    assert_eq!(
        TrainingExample::from_published(&candidate, "group-2", "  ", "target"),
        Err(DatasetError::EmptyField { field: "input" })
    );
    assert_eq!(
        TrainingExample::from_published(&candidate, "group-2", "input", ""),
        Err(DatasetError::EmptyField { field: "target" })
    );
}

#[test]
fn builder_rejects_invalid_split_ratios() {
    let invalid = DatasetConfig {
        train_basis_points: 7_000,
        validation_basis_points: 1_000,
        test_basis_points: 1_000,
        ..config()
    };
    assert_eq!(
        DatasetBuilder::new(invalid).build(Vec::new()),
        Err(DatasetError::InvalidSplitRatios)
    );
}

#[test]
fn builder_requires_at_least_one_example() {
    assert_eq!(
        DatasetBuilder::new(config()).build(Vec::new()),
        Err(DatasetError::EmptyDataset)
    );
}

#[test]
fn output_is_deterministic_regardless_of_input_order() {
    let examples = (0..100)
        .map(|index| {
            let id = format!("trajectory-{index:03}");
            let group = format!("conversation-{index:03}");
            example(
                &id,
                &group,
                &format!("question {index}"),
                &format!("answer {index}"),
            )
        })
        .collect::<Vec<_>>();
    let mut reversed = examples.clone();
    reversed.reverse();

    let first = DatasetBuilder::new(config()).build(examples).unwrap();
    let second = DatasetBuilder::new(config()).build(reversed).unwrap();

    assert_eq!(first.manifest(), second.manifest());
    for split in [
        DatasetSplit::Train,
        DatasetSplit::Validation,
        DatasetSplit::Test,
    ] {
        assert_eq!(first.split_bytes(split), second.split_bytes(split));
    }
}

#[test]
fn exact_duplicate_content_is_removed_before_splitting() {
    let examples = vec![
        example("trajectory-a", "group-a", "same question", "same answer"),
        example("trajectory-b", "group-b", "same question", "same answer"),
        example(
            "trajectory-c",
            "group-c",
            "different question",
            "different answer",
        ),
    ];
    let artifact = DatasetBuilder::new(config()).build(examples).unwrap();

    assert_eq!(artifact.manifest().input_examples, 3);
    assert_eq!(artifact.manifest().duplicate_examples_removed, 1);
    assert_eq!(artifact.manifest().unique_examples, 2);
}

#[test]
fn all_examples_from_the_same_group_stay_in_one_split() {
    let examples = (0..100)
        .map(|index| {
            let id = format!("trajectory-{index:03}");
            example(
                &id,
                "one-conversation",
                &format!("question {index}"),
                &format!("answer {index}"),
            )
        })
        .collect::<Vec<_>>();
    let artifact = DatasetBuilder::new(config()).build(examples).unwrap();

    let populated_splits = [
        DatasetSplit::Train,
        DatasetSplit::Validation,
        DatasetSplit::Test,
    ]
    .into_iter()
    .filter(|split| !artifact.split_bytes(*split).is_empty())
    .count();
    assert_eq!(populated_splits, 1);
}

#[test]
fn manifest_contains_sha256_for_each_split() {
    let examples = (0..100)
        .map(|index| {
            let id = format!("trajectory-{index:03}");
            let group = format!("group-{index:03}");
            example(
                &id,
                &group,
                &format!("input {index}"),
                &format!("target {index}"),
            )
        })
        .collect::<Vec<_>>();
    let artifact = DatasetBuilder::new(config()).build(examples).unwrap();

    for split in [
        DatasetSplit::Train,
        DatasetSplit::Validation,
        DatasetSplit::Test,
    ] {
        let digest = artifact.manifest().split_sha256(split);
        assert_eq!(digest.len(), 64);
        assert!(digest
            .chars()
            .all(|character| character.is_ascii_hexdigit()));
    }
}

#[test]
fn jsonl_output_has_one_valid_json_object_per_line() {
    let examples = (0..100)
        .map(|index| {
            let id = format!("trajectory-{index:03}");
            let group = format!("group-{index:03}");
            example(
                &id,
                &group,
                &format!("input {index}"),
                &format!("target {index}"),
            )
        })
        .collect::<Vec<_>>();
    let artifact = DatasetBuilder::new(config()).build(examples).unwrap();

    for split in [
        DatasetSplit::Train,
        DatasetSplit::Validation,
        DatasetSplit::Test,
    ] {
        let bytes = artifact.split_bytes(split);
        if bytes.is_empty() {
            continue;
        }
        let text = std::str::from_utf8(bytes).unwrap();
        assert!(text.ends_with('\n'));
        for line in text.lines() {
            let value: serde_json::Value = serde_json::from_str(line).unwrap();
            assert!(value.get("trajectory_id").is_some());
            assert!(value.get("input").is_some());
            assert!(value.get("target").is_some());
        }
    }
}

#[test]
fn duplicate_trajectory_ids_with_conflicting_content_are_rejected() {
    let examples = vec![
        example("same-id", "group-a", "question A", "answer A"),
        example("same-id", "group-b", "question B", "answer B"),
    ];
    assert_eq!(
        DatasetBuilder::new(config()).build(examples),
        Err(DatasetError::ConflictingTrajectoryId)
    );
}

#[test]
fn exported_records_and_manifest_preserve_the_declared_schema() {
    let examples = (0..100)
        .map(|index| {
            let id = format!("trajectory-{index:03}");
            let group = format!("group-{index:03}");
            example(
                &id,
                &group,
                &format!("input {index}"),
                &format!("target {index}"),
            )
        })
        .collect::<Vec<_>>();
    let artifact = DatasetBuilder::new(config()).build(examples).unwrap();

    let manifest: DatasetManifest = serde_json::from_slice(artifact.manifest_json()).unwrap();
    assert_eq!(&manifest, artifact.manifest());

    for split in [
        DatasetSplit::Train,
        DatasetSplit::Validation,
        DatasetSplit::Test,
    ] {
        let bytes = artifact.split_bytes(split);
        let text = std::str::from_utf8(bytes).unwrap();
        let mut line_count = 0;
        for line in text.lines() {
            let value: serde_json::Value = serde_json::from_str(line).unwrap();
            assert_eq!(
                value
                    .get("schema_version")
                    .and_then(serde_json::Value::as_str),
                Some("sakura.dataset-example.v1")
            );
            line_count += 1;
        }
        assert_eq!(line_count, manifest.split_count(split));
        let digest = sha2::Sha256::digest(bytes);
        let actual = digest
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect::<String>();
        assert_eq!(actual, manifest.split_sha256(split));
    }
}

#[test]
fn dataset_errors_expose_stable_machine_readable_codes() {
    assert_eq!(
        DatasetError::CandidateNotPublished.code(),
        "dataset.candidate_not_published"
    );
    assert_eq!(
        DatasetError::InvalidSplitRatios.code(),
        "dataset.invalid_split_ratios"
    );
}

#[test]
fn manifest_records_preprocessing_and_algorithm_revisions() {
    let examples = vec![example(
        "trajectory-revision",
        "group-revision",
        "input",
        "target",
    )];
    let artifact = DatasetBuilder::new(config()).build(examples).unwrap();

    assert_eq!(
        artifact.manifest().preprocessing_revision,
        "test-revision-1"
    );
    assert_eq!(artifact.manifest().split_strategy, "sha256_seeded_group_v1");
    assert_eq!(
        artifact.manifest().deduplication_strategy,
        "exact_content_v1"
    );
}

#[test]
fn builder_rejects_missing_preprocessing_revision() {
    let invalid = DatasetConfig {
        preprocessing_revision: "  ".to_owned(),
        ..config()
    };
    assert_eq!(
        DatasetBuilder::new(invalid).build(vec![example(
            "trajectory-revision-empty",
            "group-revision-empty",
            "input",
            "target",
        )]),
        Err(DatasetError::EmptyField {
            field: "preprocessing_revision"
        })
    );
}

#[test]
fn published_trajectory_flows_into_a_reproducible_dataset_artifact() {
    let mut candidate =
        TrajectoryCandidate::new("e2e-trajectory", "tool_task", "code.review", 1, 3).unwrap();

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
    candidate.publish().unwrap();

    let training_example = TrainingExample::from_published(
        &candidate,
        "e2e-conversation",
        "Review this Rust function.",
        "The function is correct and handles its error case.",
    )
    .unwrap();

    let artifact = DatasetBuilder::new(config())
        .build(vec![training_example])
        .unwrap();

    assert_eq!(artifact.manifest().input_examples, 1);
    assert_eq!(artifact.manifest().unique_examples, 1);
    assert_eq!(
        artifact.manifest().train_examples
            + artifact.manifest().validation_examples
            + artifact.manifest().test_examples,
        1
    );

    let matching_records = [
        DatasetSplit::Train,
        DatasetSplit::Validation,
        DatasetSplit::Test,
    ]
    .into_iter()
    .flat_map(|split| {
        std::str::from_utf8(artifact.split_bytes(split))
            .unwrap()
            .lines()
            .map(serde_json::from_str::<serde_json::Value>)
    })
    .map(Result::unwrap)
    .filter(|record| {
        record
            .get("trajectory_id")
            .and_then(serde_json::Value::as_str)
            == Some("e2e-trajectory")
    })
    .count();

    assert_eq!(matching_records, 1);
    assert_eq!(
        artifact.manifest().schema_version,
        "sakura.dataset-example.v1"
    );
}
