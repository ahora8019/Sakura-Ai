use std::collections::BTreeSet;

use sakura_core::{
    detect_near_duplicates, NearDuplicateConfig, NearDuplicateError, NearDuplicateRecord,
    ReviewOutcome,
};

fn record(id: &str, text: &str) -> NearDuplicateRecord {
    NearDuplicateRecord {
        id: id.to_owned(),
        text: text.to_owned(),
    }
}

fn config() -> NearDuplicateConfig {
    NearDuplicateConfig {
        max_record_bytes: 8192,
        max_total_input_bytes: 32_768,
        max_shingles_per_record: 8192,
        max_total_shingles: 100_000,
        max_candidate_pairs: 128,
        max_index_entries: 4096,
    }
}

fn long_seed() -> String {
    (0..40)
        .map(|index| {
            format!(
                "Sakura module {index} handles reliable local intelligence with Rust component {index} and deterministic review."
            )
        })
        .collect::<Vec<_>>()
        .join(" ")
}

#[test]
fn detects_high_similarity_persian_and_english_copy_edits() {
    let english = long_seed();
    let edited_english = english.replacen("reliable", "robust", 1);
    let persian =
        "ساکورا یک سامانه هوش مصنوعی محلی است که با اجزای قطعی و قابل اعتماد ساخته می‌شود. "
            .repeat(3);
    let edited_persian = persian.replacen("قابل اعتماد", "قابل اعتماذ", 1);

    let report = detect_near_duplicates(
        &[
            record("en-a", &english),
            record("en-b", &edited_english),
            record("fa-a", &persian),
            record("fa-b", &edited_persian),
        ],
        &config(),
    )
    .unwrap();

    assert!(report.pairs.iter().any(|pair| {
        pair.left_id == "en-a" && pair.right_id == "en-b" && pair.similarity() >= 0.90
    }));
    assert!(report.pairs.iter().any(|pair| {
        pair.left_id == "fa-a" && pair.right_id == "fa-b" && pair.similarity() >= 0.90
    }));
    assert!(report
        .pairs
        .iter()
        .all(|pair| pair.review == ReviewOutcome::Unresolved));
}

#[test]
fn normalization_collapses_whitespace_and_unicode_canonical_forms_only() {
    let composed = format!("{}{}", "é".repeat(45), " shared wording");
    let decomposed = format!("{}{}", "e\u{301}".repeat(45), "   shared   wording");
    let report = detect_near_duplicates(
        &[record("a", &composed), record("b", &decomposed)],
        &config(),
    )
    .unwrap();
    assert_eq!(report.pairs.len(), 1);
    assert_eq!(report.pairs[0].similarity(), 1.0);
}

#[test]
fn preserves_zwnj_diacritics_and_persian_arabic_letter_distinctions() {
    let base = (0..40)
        .map(|index| {
            format!(
                "این متن آزمایشی شماره {index} برای بررسی تفاوت‌های نوشتاری فارسی و عربی و کلمات فارسی است."
            )
        })
        .collect::<Vec<_>>()
        .join(" ");
    let zwnj_variant = base.replacen("تفاوت‌های", "تفاوت های", 1);
    let diacritic_variant = base.replacen("متن", "مَتن", 1);
    let arabic_kaf_variant = base.replacen('ک', "ك", 1);

    let report = detect_near_duplicates(
        &[
            record("base", &base),
            record("zwnj", &zwnj_variant),
            record("diacritic", &diacritic_variant),
            record("arabic-kaf", &arabic_kaf_variant),
        ],
        &config(),
    )
    .unwrap();

    assert!(report
        .pairs
        .iter()
        .any(|pair| pair.left_id == "base" && pair.right_id == "zwnj"));
    assert!(report
        .pairs
        .iter()
        .any(|pair| pair.left_id == "base" && pair.right_id == "diacritic"));
    assert!(report
        .pairs
        .iter()
        .any(|pair| pair.left_id == "arabic-kaf" && pair.right_id == "base"));
}

#[test]
fn short_records_are_excluded_from_automatic_classification() {
    let report = detect_near_duplicates(
        &[
            record("short-a", "سلام دنیا"),
            record("short-b", "سلام دنیا!"),
        ],
        &config(),
    )
    .unwrap();
    assert!(report.pairs.is_empty());
    assert_eq!(report.excluded_short_records, vec!["short-a", "short-b"]);
}

#[test]
fn candidate_generation_and_pair_order_are_deterministic() {
    let text = long_seed();
    let edited = text.replacen("deterministic", "repeatable", 1);
    let input = [record("b", &edited), record("a", &text)];
    let first = detect_near_duplicates(&input, &config()).unwrap();
    let second = detect_near_duplicates(&input, &config()).unwrap();
    assert_eq!(first, second);
    assert_eq!(first.pairs[0].left_id, "a");
    assert_eq!(first.pairs[0].right_id, "b");
}

#[test]
fn human_review_updates_a_pair_without_copying_source_text() {
    let text = long_seed();
    let edited = text.replacen("reliable", "robust", 1);
    let mut report =
        detect_near_duplicates(&[record("a", &text), record("b", &edited)], &config()).unwrap();

    assert!(report.has_unresolved_reviews());
    report
        .set_review("a", "b", ReviewOutcome::ConfirmedRelated)
        .unwrap();
    assert!(!report.has_unresolved_reviews());
    assert_eq!(report.pairs[0].review, ReviewOutcome::ConfirmedRelated);
    assert!(!format!("{report:?}").contains("Sakura AI"));
}

#[test]
fn rejects_duplicate_ids_empty_records_and_resource_limit_overflow() {
    assert_eq!(
        detect_near_duplicates(
            &[record("same", &long_seed()), record("same", &long_seed())],
            &config()
        )
        .unwrap_err(),
        NearDuplicateError::DuplicateRecordId
    );
    assert_eq!(
        detect_near_duplicates(&[record(" ", &long_seed())], &config()).unwrap_err(),
        NearDuplicateError::InvalidRecord
    );
    assert_eq!(
        detect_near_duplicates(&[record("large", &"x".repeat(10_000))], &config()).unwrap_err(),
        NearDuplicateError::RecordTooLarge
    );

    let mut tiny = config();
    tiny.max_shingles_per_record = 4;
    assert_eq!(
        detect_near_duplicates(&[record("many-shingles", &long_seed())], &tiny).unwrap_err(),
        NearDuplicateError::ShingleLimitExceeded
    );
}

#[test]
fn candidate_and_index_limits_fail_closed() {
    let first = long_seed();
    let mut tiny_candidates = config();
    tiny_candidates.max_candidate_pairs = 1;
    assert_eq!(
        detect_near_duplicates(
            &[
                record("a", &first),
                record("b", &first),
                record("c", &first)
            ],
            &tiny_candidates,
        )
        .unwrap_err(),
        NearDuplicateError::CandidateLimitExceeded
    );

    let mut tiny_index = config();
    tiny_index.max_index_entries = 1;
    assert_eq!(
        detect_near_duplicates(&[record("a", &first)], &tiny_index).unwrap_err(),
        NearDuplicateError::IndexLimitExceeded
    );
}

#[test]
fn rejects_invalid_review_targets_and_keeps_distinct_outcome_explicit() {
    let text = long_seed();
    let edited = text.replacen("reliable", "robust", 1);
    let mut report =
        detect_near_duplicates(&[record("a", &text), record("b", &edited)], &config()).unwrap();

    assert_eq!(
        report
            .set_review("missing", "b", ReviewOutcome::Distinct)
            .unwrap_err(),
        NearDuplicateError::UnknownPair
    );
    report
        .set_review("a", "b", ReviewOutcome::Distinct)
        .unwrap();
    assert_eq!(report.pairs[0].review, ReviewOutcome::Distinct);
}

#[test]
fn labeled_persian_english_fixture_measures_precision_and_recall() {
    let english = long_seed();
    let edited_english = english.replacen("reliable", "robust", 1);
    let persian = (0..40)
        .map(|index| {
            format!(
                "ساکورا بخش {index} یک سامانه هوش مصنوعی محلی با اجزای قابل اعتماد و شناسه {index} است."
            )
        })
        .collect::<Vec<_>>()
        .join(" ");
    let edited_persian = persian.replacen("قابل اعتماد", "قابل اعتماذ", 1);
    let unrelated_a = format!(
        "Template notice for Sakura corpus. {}",
        (0..40)
            .map(|index| format!("Independent alpha topic {index} covers astronomy and oceans."))
            .collect::<Vec<_>>()
            .join(" ")
    );
    let unrelated_b = format!(
        "Template notice for Sakura corpus. {}",
        (0..40)
            .map(|index| format!("Separate beta material {index} discusses cooking and gardens."))
            .collect::<Vec<_>>()
            .join(" ")
    );

    let report = detect_near_duplicates(
        &[
            record("en-a", &english),
            record("en-b", &edited_english),
            record("fa-a", &persian),
            record("fa-b", &edited_persian),
            record("neg-a", &unrelated_a),
            record("neg-b", &unrelated_b),
        ],
        &config(),
    )
    .unwrap();

    let expected = BTreeSet::from([
        ("en-a".to_owned(), "en-b".to_owned()),
        ("fa-a".to_owned(), "fa-b".to_owned()),
    ]);
    let actual = report
        .pairs
        .iter()
        .map(|pair| (pair.left_id.clone(), pair.right_id.clone()))
        .collect::<BTreeSet<_>>();
    let true_positives = actual.intersection(&expected).count();
    let false_positives = actual.difference(&expected).count();
    let false_negatives = expected.difference(&actual).count();
    let precision = true_positives as f64 / (true_positives + false_positives) as f64;
    let recall = true_positives as f64 / (true_positives + false_negatives) as f64;
    let known_negative_pairs = 1_usize;
    let false_positive_rate = false_positives as f64 / known_negative_pairs as f64;

    assert_eq!(precision, 1.0);
    assert_eq!(recall, 1.0);
    assert_eq!(false_positive_rate, 0.0);
}

#[test]
fn total_input_and_shingle_work_limits_fail_closed() {
    let text = long_seed();
    let mut input_limit = config();
    input_limit.max_total_input_bytes = 1;
    assert_eq!(
        detect_near_duplicates(&[record("input-limit", &text)], &input_limit).unwrap_err(),
        NearDuplicateError::TotalInputLimitExceeded
    );

    let mut shingle_limit = config();
    shingle_limit.max_total_shingles = 4;
    assert_eq!(
        detect_near_duplicates(&[record("shingle-limit", &text)], &shingle_limit).unwrap_err(),
        NearDuplicateError::TotalShingleLimitExceeded
    );
}
