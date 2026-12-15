use heart011_transformer::sfl001::{
    evaluate_model, load_embedded_dataset, unigram_baseline, Dataset, DatasetError,
};
use heart011_transformer::{DecoderConfig, DecoderModel};

#[test]
fn embedded_corpus_has_document_level_disjoint_train_and_validation_splits() {
    let dataset = load_embedded_dataset().unwrap();

    assert_eq!(dataset.training_records().len(), 20);
    assert_eq!(dataset.validation_records().len(), 10);

    let train_ids: std::collections::HashSet<_> = dataset
        .training_records()
        .iter()
        .map(|record| record.id.as_str())
        .collect();
    let validation_ids: std::collections::HashSet<_> = dataset
        .validation_records()
        .iter()
        .map(|record| record.id.as_str())
        .collect();
    assert!(train_ids.is_disjoint(&validation_ids));

    for record in dataset
        .training_records()
        .iter()
        .chain(dataset.validation_records())
    {
        assert!(record.text.len() >= 2);
        assert!(record.text.len() <= 64, "{} is too long", record.id);
    }
}

#[test]
fn embedded_corpus_contains_both_persian_and_english_in_each_split() {
    let dataset = load_embedded_dataset().unwrap();

    for records in [
        dataset.training_records(),
        dataset.validation_records(),
    ] {
        assert!(records.iter().any(|record| record.text.is_ascii()));
        assert!(records.iter().any(|record| !record.text.is_ascii()));
    }
}

#[test]
fn parser_rejects_duplicate_ids_and_duplicate_text() {
    let duplicate_ids = "train\ta\tone\nvalidation\ta\ttwo\n";
    assert!(matches!(
        Dataset::parse_tsv(duplicate_ids, 64),
        Err(DatasetError::DuplicateId { .. })
    ));

    let duplicate_text = "train\ta\tshared text\nvalidation\tb\tshared text\n";
    assert!(matches!(
        Dataset::parse_tsv(duplicate_text, 64),
        Err(DatasetError::DuplicateText { .. })
    ));
}

#[test]
fn parser_rejects_oversized_records_and_missing_splits() {
    let oversized = format!("train\ta\t{}\nvalidation\tb\tvalid\n", "x".repeat(65));
    assert!(matches!(
        Dataset::parse_tsv(&oversized, 64),
        Err(DatasetError::SequenceTooLong { .. })
    ));

    assert!(matches!(
        Dataset::parse_tsv("train\ta\ttraining text\n", 64),
        Err(DatasetError::MissingValidation)
    ));
}

#[test]
fn frequency_baseline_and_model_evaluation_return_finite_metrics() {
    let dataset = load_embedded_dataset().unwrap();
    let baseline = unigram_baseline(
        dataset.training_records(),
        dataset.validation_records(),
    )
    .unwrap();

    let model = DecoderModel::new(2026, DecoderConfig::default()).unwrap();
    let initial = evaluate_model(&model, dataset.validation_records()).unwrap();

    assert!(baseline.mean_loss.is_finite());
    assert!(initial.mean_loss.is_finite());
    assert!(baseline.accuracy.is_finite());
    assert!(initial.accuracy.is_finite());
    assert!(baseline.token_count > 0);
    assert_eq!(initial.token_count, baseline.token_count);
    assert!((0.0..=1.0).contains(&baseline.accuracy));
    assert!((0.0..=1.0).contains(&initial.accuracy));
}
