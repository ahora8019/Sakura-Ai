use std::time::Instant;

use serde::Deserialize;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use sakura_core::{
    ByteBpeConfig, ByteBpeTokenizer, TokenizerBackend, TokenizerEvaluationMetrics,
    TokenizerEvaluationReport, TokenizerEvaluationSample,
};

const TRAIN_CORPUS: &str = include_str!("../../../data/tokenizer_eval/v0.1/train.jsonl");
const HELDOUT_CORPUS: &str = include_str!("../../../data/tokenizer_eval/v0.1/heldout.jsonl");
const THROUGHPUT_ITERATIONS: usize = 100;

#[derive(Debug, Deserialize)]
struct CorpusRecord {
    id: String,
    language: String,
    text: String,
}

fn parse_corpus(contents: &str) -> Result<Vec<CorpusRecord>, Box<dyn std::error::Error>> {
    contents
        .lines()
        .map(|line| serde_json::from_str(line).map_err(Into::into))
        .collect()
}

fn to_samples(records: Vec<CorpusRecord>) -> Vec<TokenizerEvaluationSample> {
    records
        .into_iter()
        .map(|record| TokenizerEvaluationSample {
            id: record.id,
            language: record.language,
            text: record.text,
        })
        .collect()
}

fn sha256(contents: &str) -> String {
    let mut digest = Sha256::new();
    digest.update(contents.as_bytes());
    format!("{:x}", digest.finalize())
}

fn metrics_json(metrics: &TokenizerEvaluationMetrics) -> Value {
    json!({
        "samples": metrics.sample_count,
        "input_bytes": metrics.input_bytes,
        "byte_baseline_tokens": metrics.byte_baseline_tokens,
        "bpe_tokens": metrics.bpe_tokens,
        "token_reduction_percent": metrics.token_reduction_basis_points as f64 / 100.0,
        "exact_round_trips": metrics.exact_round_trips
    })
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let train_records = parse_corpus(TRAIN_CORPUS)?;
    let heldout = to_samples(parse_corpus(HELDOUT_CORPUS)?);
    let train_texts = train_records
        .iter()
        .map(|record| record.text.as_str())
        .collect::<Vec<_>>();

    let config = ByteBpeConfig::new(512, 2, 65_536, 65_536, 16_384);
    let tokenizer = ByteBpeTokenizer::train(&train_texts, &config)?;
    let report = TokenizerEvaluationReport::evaluate(&tokenizer, &heldout)
        .map_err(|error| std::io::Error::other(format!("{error:?}")))?;

    let benchmark_start = Instant::now();
    for _ in 0..THROUGHPUT_ITERATIONS {
        for sample in &heldout {
            std::hint::black_box(tokenizer.encode(&sample.text)?);
        }
    }
    let elapsed_seconds = benchmark_start.elapsed().as_secs_f64().max(0.000_001);
    let benchmark_samples = heldout.len() * THROUGHPUT_ITERATIONS;
    let benchmark_bytes = heldout
        .iter()
        .map(|sample| sample.text.len())
        .sum::<usize>()
        * THROUGHPUT_ITERATIONS;

    let per_language = report
        .by_language
        .iter()
        .map(|(language, metrics)| (language.clone(), metrics_json(metrics)))
        .collect::<serde_json::Map<String, Value>>();
    let output = json!({
        "dataset_id": "sakura.tokenizer.eval.synthetic",
        "dataset_version": "0.1.0",
        "tokenizer_id": tokenizer.descriptor().id,
        "tokenizer_version": tokenizer.descriptor().version,
        "vocabulary_size": tokenizer.descriptor().vocabulary_size,
        "train_samples": train_records.len(),
        "heldout": metrics_json(&report.overall),
        "per_language": per_language,
        "corpus_sha256": {
            "train_jsonl": sha256(TRAIN_CORPUS),
            "heldout_jsonl": sha256(HELDOUT_CORPUS)
        },
        "encode_throughput_smoke": {
            "iterations": THROUGHPUT_ITERATIONS,
            "elapsed_seconds": elapsed_seconds,
            "samples_per_second": benchmark_samples as f64 / elapsed_seconds,
            "input_bytes_per_second": benchmark_bytes as f64 / elapsed_seconds,
            "note": "Environment-dependent smoke measurement; not a benchmark-grade result."
        },
        "peak_memory_measured": false,
        "interpretation": "Synthetic smoke fixture only; token reduction is not evidence of linguistic quality or language understanding."
    });

    println!("{}", serde_json::to_string_pretty(&output)?);
    Ok(())
}
