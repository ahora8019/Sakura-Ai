use heart011_transformer::data::{
    audit_near_duplicate_documents, CorpusDocument, DataPipelineError, NearDuplicateConfig,
};

fn document(document_id: &str, text: &str) -> CorpusDocument {
    CorpusDocument {
        document_id: document_id.to_owned(),
        text: text.to_owned(),
    }
}

fn config() -> NearDuplicateConfig {
    NearDuplicateConfig {
        shingle_size: 3,
        threshold_ppm: 800_000,
    }
}

#[test]
fn audit_normalizes_arabic_persian_letters_case_and_punctuation_without_mutating_sources() {
    let source = vec![
        document(
            "persian",
            "سیستم هوشمند کاگه کچ می تواند متن فارسی را درست بخواند",
        ),
        document(
            "arabic",
            "سيستم هوشمند كاگه كچ مي تواند متن فارسي را درست بخواند",
        ),
    ];
    let original = source.clone();

    let report = audit_near_duplicate_documents(&source, NearDuplicateConfig::default()).unwrap();

    assert_eq!(source, original);
    assert_eq!(report.candidates.len(), 1);
    let pair = &report.candidates[0];
    assert_eq!(pair.document_id_a, "arabic");
    assert_eq!(pair.document_id_b, "persian");
    assert_eq!(pair.jaccard_ppm, 1_000_000);
    assert_eq!(pair.smaller_side_coverage_ppm, 1_000_000);
}

#[test]
fn audit_detects_a_short_document_repeated_inside_a_longer_document() {
    let short = "sakura assistant builds reliable systems with careful testing";
    let long = format!(
        "an unrelated opening section appears before the copied material. {short}.          a separate closing section adds new information"
    );

    let report = audit_near_duplicate_documents(
        &[document("short", short), document("long", &long)],
        config(),
    )
    .unwrap();

    assert_eq!(report.candidates.len(), 1);
    let pair = &report.candidates[0];
    assert_eq!(pair.document_id_a, "long");
    assert_eq!(pair.document_id_b, "short");
    assert_eq!(pair.smaller_side_coverage_ppm, 1_000_000);
    assert!(pair.jaccard_ppm < 800_000);
}

#[test]
fn audit_is_order_independent_and_returns_candidates_in_stable_id_order() {
    let source = vec![
        document(
            "z-copy",
            "a careful assistant builds reliable software systems",
        ),
        document(
            "a-original",
            "a careful assistant builds reliable software systems",
        ),
        document(
            "m-unrelated",
            "ocean astronomy botanical garden ancient architecture",
        ),
    ];
    let mut reversed = source.clone();
    reversed.reverse();

    let first = audit_near_duplicate_documents(&source, config()).unwrap();
    let second = audit_near_duplicate_documents(&reversed, config()).unwrap();

    assert_eq!(first, second);
    assert_eq!(first.candidates.len(), 1);
    assert_eq!(first.candidates[0].document_id_a, "a-original");
    assert_eq!(first.candidates[0].document_id_b, "z-copy");
}

#[test]
fn audit_does_not_flag_unrelated_documents() {
    let report = audit_near_duplicate_documents(
        &[
            document("one", "amber forest river mountain cloud"),
            document("two", "binary compiler kernel socket protocol"),
            document("three", "canvas pigment sculpture gallery portrait"),
        ],
        config(),
    )
    .unwrap();

    assert!(report.candidates.is_empty());
}

#[test]
fn audit_ignores_shingles_common_to_more_than_sixty_four_documents() {
    let documents = (0..65)
        .map(|index| {
            document(
                &format!("doc-{index:02}"),
                &format!(
                    "shared boilerplate phrase appears across every document. unique{index}                      marker{index} segment{index}"
                ),
            )
        })
        .collect::<Vec<_>>();

    let report = audit_near_duplicate_documents(&documents, config()).unwrap();

    assert!(report.candidates.is_empty());
}

#[test]
fn audit_rejects_invalid_config_duplicate_ids_and_similarity_budget_overflow() {
    let invalid = NearDuplicateConfig {
        shingle_size: 1,
        threshold_ppm: 800_000,
    };
    assert_eq!(
        audit_near_duplicate_documents(&[document("one", "some useful words")], invalid),
        Err(DataPipelineError::InvalidSimilarityConfig)
    );

    assert_eq!(
        audit_near_duplicate_documents(
            &[
                document("same-id", "one set of useful words"),
                document("same-id", "another set of useful words"),
            ],
            config()
        ),
        Err(DataPipelineError::DuplicateDocumentId)
    );

    let large_text = (0..9_000)
        .map(|index| format!("unique{index}"))
        .collect::<Vec<_>>()
        .join(" ");
    assert_eq!(
        audit_near_duplicate_documents(
            &[document("large", &large_text)],
            NearDuplicateConfig {
                shingle_size: 2,
                threshold_ppm: 800_000,
            }
        ),
        Err(DataPipelineError::SimilarityBudgetExceeded)
    );
}


#[test]
fn audit_stops_when_pair_update_budget_is_exceeded() {
    let repeated = (0..1_500)
        .map(|index| format!("token{index} value{index}"))
        .collect::<Vec<_>>()
        .join(" ");
    let documents = (0..64)
        .map(|index| document(&format!("doc-{index:02}"), &repeated))
        .collect::<Vec<_>>();

    assert_eq!(
        audit_near_duplicate_documents(
            &documents,
            NearDuplicateConfig {
                shingle_size: 2,
                threshold_ppm: 800_000,
            }
        ),
        Err(DataPipelineError::SimilarityBudgetExceeded)
    );
}
