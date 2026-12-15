use heart011_transformer::sfl001::{
    evaluate_model, load_embedded_dataset, unigram_baseline, Dataset, DatasetError,
};
use heart011_transformer::{DecoderConfig, DecoderModel};
use std::collections::HashSet;

#[test]
fn embedded_corpus_has_document_level_disjoint_train_validation_and_test_splits() {
    let dataset = load_embedded_dataset().unwrap();

    assert_eq!(dataset.training_records().len(), 20);
    assert_eq!(dataset.validation_records().len(), 10);
    assert_eq!(dataset.test_records().len(), 4);

    let train_ids: HashSet<_> = dataset
        .training_records()
        .iter()
        .map(|record| record.id.as_str())
        .collect();
    let validation_ids: HashSet<_> = dataset
        .validation_records()
        .iter()
        .map(|record| record.id.as_str())
        .collect();
    let test_ids: HashSet<_> = dataset
        .test_records()
        .iter()
        .map(|record| record.id.as_str())
        .collect();

    assert!(train_ids.is_disjoint(&validation_ids));
    assert!(train_ids.is_disjoint(&test_ids));
    assert!(validation_ids.is_disjoint(&test_ids));

    for record in dataset
        .training_records()
        .iter()
        .chain(dataset.validation_records())
        .chain(dataset.test_records())
    {
        assert!(record.text.len() >= 2);
        assert!(record.text.len() <= 64, "{} is too long", record.id);
    }
}

#[test]
fn every_split_contains_persian_and_english_records() {
    let dataset = load_embedded_dataset().unwrap();

    for records in [
        dataset.training_records(),
        dataset.validation_records(),
        dataset.test_records(),
    ] {
        assert!(records.iter().any(|record| record.text.is_ascii()));
        assert!(records.iter().any(|record| !record.text.is_ascii()));
    }
}

#[test]
fn parser_rejects_duplicate_ids_and_duplicate_text_across_all_splits() {
    let duplicate_ids = "train\ta\tone\nvalidation\ta\ttwo\ntest\tc\tthree\n";
    assert!(matches!(
        Dataset::parse_tsv(duplicate_ids, 64),
        Err(DatasetError::DuplicateId { .. })
    ));

    let duplicate_text = "train\ta\tshared text\nvalidation\tb\tother text\ntest\tc\tshared text\n";
    assert!(matches!(
        Dataset::parse_tsv(duplicate_text, 64),
        Err(DatasetError::DuplicateText { .. })
    ));
}

#[test]
fn parser_rejects_oversized_records_and_missing_splits() {
    let oversized = format!(
        "train\ta\t{}\nvalidation\tb\tvalid\ntest\tc\ttest\n",
        "x".repeat(65)
    );
    assert!(matches!(
        Dataset::parse_tsv(&oversized, 64),
        Err(DatasetError::SequenceTooLong { .. })
    ));

    assert!(matches!(
        Dataset::parse_tsv("train\ta\ttraining text\n", 64),
        Err(DatasetError::MissingValidation)
    ));

    assert!(matches!(
        Dataset::parse_tsv(
            "train\ta\ttraining text\nvalidation\tb\tvalidation text\n",
            64
        ),
        Err(DatasetError::MissingTest)
    ));
}

#[test]
fn validation_and_test_baselines_use_train_only_statistics() {
    let dataset = load_embedded_dataset().unwrap();
    let validation_baseline =
        unigram_baseline(dataset.training_records(), dataset.validation_records()).unwrap();
    let test_baseline =
        unigram_baseline(dataset.training_records(), dataset.test_records()).unwrap();

    let model = DecoderModel::new(2026, DecoderConfig::default()).unwrap();
    let initial_validation = evaluate_model(&model, dataset.validation_records()).unwrap();
    let initial_test = evaluate_model(&model, dataset.test_records()).unwrap();

    assert!(validation_baseline.mean_loss.is_finite());
    assert!(test_baseline.mean_loss.is_finite());
    assert!(initial_validation.mean_loss.is_finite());
    assert!(initial_test.mean_loss.is_finite());
    assert!(validation_baseline.accuracy.is_finite());
    assert!(test_baseline.accuracy.is_finite());
    assert_eq!(
        initial_validation.token_count,
        validation_baseline.token_count
    );
    assert_eq!(initial_test.token_count, test_baseline.token_count);
    assert!((0.0..=1.0).contains(&validation_baseline.accuracy));
    assert!((0.0..=1.0).contains(&test_baseline.accuracy));
}
