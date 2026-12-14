use sakura_core::{
    ByteBpeConfig, ByteBpeTokenizer, TokenizerEvaluationError, TokenizerEvaluationReport,
    TokenizerEvaluationSample,
};

fn tokenizer() -> ByteBpeTokenizer {
    let config = ByteBpeConfig::new(300, 2, 4096, 4096, 2048);
    ByteBpeTokenizer::train(&["سلام سلام دنیا", "hello hello world", "Sakura AI"], &config)
        .expect("train tokenizer")
}

fn sample(id: &str, language: &str, text: &str) -> TokenizerEvaluationSample {
    TokenizerEvaluationSample {
        id: id.to_owned(),
        language: language.to_owned(),
        text: text.to_owned(),
    }
}

#[test]
fn evaluation_reports_byte_baseline_bpe_reduction_and_language_groups() {
    let tokenizer = tokenizer();
    let samples = [
        sample("fa-1", "fa", "سلام سلام دنیا"),
        sample("en-1", "en", "hello hello world"),
        sample("mix-1", "mixed", "Sakura AI 🌸"),
    ];

    let report = TokenizerEvaluationReport::evaluate(&tokenizer, &samples)
        .expect("evaluate held-out samples");

    assert_eq!(report.overall.sample_count, 3);
    assert_eq!(
        report.overall.input_bytes,
        samples
            .iter()
            .map(|sample| sample.text.len())
            .sum::<usize>()
    );
    assert_eq!(
        report.overall.byte_baseline_tokens,
        report.overall.input_bytes
    );
    assert!(report.overall.bpe_tokens > 0);
    assert!(report.overall.bpe_tokens <= report.overall.byte_baseline_tokens);
    assert_eq!(report.overall.exact_round_trips, 3);
    assert_eq!(report.by_language.len(), 3);
    assert_eq!(report.by_language["fa"].sample_count, 1);
    assert_eq!(report.by_language["en"].sample_count, 1);
    assert_eq!(report.by_language["mixed"].sample_count, 1);
}

#[test]
fn evaluation_is_deterministic_for_identical_inputs() {
    let tokenizer = tokenizer();
    let samples = [
        sample("fa-1", "fa", "می‌روم و سلام"),
        sample("en-1", "en", "Hello, Sakura!"),
    ];

    let first = TokenizerEvaluationReport::evaluate(&tokenizer, &samples).expect("first report");
    let second = TokenizerEvaluationReport::evaluate(&tokenizer, &samples).expect("second report");

    assert_eq!(first, second);
}

#[test]
fn evaluation_rejects_an_empty_dataset() {
    let error = TokenizerEvaluationReport::evaluate(&tokenizer(), &[]).expect_err("empty dataset");
    assert_eq!(error, TokenizerEvaluationError::EmptyDataset);
}

#[test]
fn evaluation_rejects_duplicate_ids_and_invalid_sample_metadata() {
    let tokenizer = tokenizer();
    let duplicate = [sample("same", "fa", "سلام"), sample("same", "en", "hello")];
    assert_eq!(
        TokenizerEvaluationReport::evaluate(&tokenizer, &duplicate).unwrap_err(),
        TokenizerEvaluationError::DuplicateSampleId {
            sample_id: "same".to_owned(),
        }
    );

    for invalid in [
        sample("", "fa", "سلام"),
        sample("id", " ", "سلام"),
        sample("id", "fa", ""),
    ] {
        assert_eq!(
            TokenizerEvaluationReport::evaluate(&tokenizer, &[invalid]).unwrap_err(),
            TokenizerEvaluationError::InvalidSample
        );
    }
}
