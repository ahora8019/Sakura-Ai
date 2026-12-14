use std::collections::HashSet;

use sakura_core::{
    ByteBpeConfig, ByteBpeTokenizer, TokenizerEvaluationReport, TokenizerEvaluationSample,
};
use serde::Deserialize;

const TRAIN_CORPUS: &str = include_str!("../../../data/tokenizer_eval/v0.1/train.jsonl");
const HELDOUT_CORPUS: &str = include_str!("../../../data/tokenizer_eval/v0.1/heldout.jsonl");

#[derive(Debug, Deserialize)]
struct CorpusRecord {
    id: String,
    language: String,
    text: String,
}

fn parse_corpus(contents: &str) -> Vec<CorpusRecord> {
    contents
        .lines()
        .map(|line| serde_json::from_str(line).expect("valid JSONL record"))
        .collect()
}

#[test]
fn governed_synthetic_fixture_has_disjoint_splits_and_evaluates_exactly() {
    let train = parse_corpus(TRAIN_CORPUS);
    let heldout = parse_corpus(HELDOUT_CORPUS);
    assert_eq!(train.len(), 14);
    assert_eq!(heldout.len(), 8);

    let mut ids = HashSet::new();
    let mut texts = HashSet::new();
    for record in train.iter().chain(&heldout) {
        assert!(
            ids.insert(record.id.as_str()),
            "duplicate ID: {}",
            record.id
        );
        assert!(
            texts.insert(record.text.as_str()),
            "exact text contamination: {}",
            record.id
        );
        assert!(!record.text.trim().is_empty());
        assert!(!record.language.trim().is_empty());
    }

    let train_texts = train
        .iter()
        .map(|record| record.text.as_str())
        .collect::<Vec<_>>();
    let config = ByteBpeConfig::new(512, 2, 65_536, 65_536, 16_384);
    let tokenizer = ByteBpeTokenizer::train(&train_texts, &config).expect("train on train split");
    let heldout_samples = heldout
        .into_iter()
        .map(|record| TokenizerEvaluationSample {
            id: record.id,
            language: record.language,
            text: record.text,
        })
        .collect::<Vec<_>>();

    let report = TokenizerEvaluationReport::evaluate(&tokenizer, &heldout_samples)
        .expect("evaluate only held-out samples");

    assert_eq!(report.overall.sample_count, 8);
    assert_eq!(report.overall.exact_round_trips, 8);
    assert_eq!(report.by_language["fa"].sample_count, 3);
    assert_eq!(report.by_language["en"].sample_count, 3);
    assert_eq!(report.by_language["mixed"].sample_count, 2);
    assert_eq!(
        report.overall.byte_baseline_tokens,
        report.overall.input_bytes
    );
}
