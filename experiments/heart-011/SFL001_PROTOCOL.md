# SFL-001 — First Learning Loop Protocol

**Status:** Implementation staged; hosted verification pending.  
**Branch:** experiments/sfl-001-first-learning-loop  
**Base:** 04af4dcfa2522670610ccf711fb4cca7b4531f60  
**Scope:** HEART-011 research experiment only. No promotion or production acceptance.

## Objective

Exercise one complete, reproducible cycle:

1. Load a frozen bilingual byte-level corpus.
2. Measure the untrained model and a train-only frequency baseline.
3. Update the HEART-011 model using its real single-sequence AdamW trainer.
4. Measure training and held-out validation next-byte cross entropy and top-1 byte accuracy.
5. Serialize model weights, reload them from disk, and compare fixed-input logits exactly.
6. Load the checkpoint through the Core model adapter and generate through the real HEART-009 tokenizer and Core GenerationRunner.

## Dataset contract

The corpus is stored in data/sfl001_corpus.tsv as UTF-8 TSV with three fields: split, record ID, and text. It contains 20 training records and 10 validation records. All records are short enough for the existing 64-byte context limit.

The text is original synthetic material authored for this experiment. There are no external sources, personal records, or user-provided private texts. Splitting is by whole record, not by overlapping windows. The loader rejects duplicate IDs, exact duplicate texts, malformed rows, empty/too-short records, and records exceeding the context-byte limit. The split is frozen before training; validation records are never passed to train_step.

This corpus is a pipeline fixture, not a representative Persian/English language benchmark.

## Fixed training protocol

- Architecture: HEART-011 one-block decoder-only Transformer, 256 byte logits, context 64.
- Tokenizer: HEART-009 byte-only artifact contract, no merges and no special tokens.
- Seed: 0x53464C3030312026.
- Epochs: 60, fixed record order, one optimizer update per training record.
- Optimizer: AdamW; learning rate 1e-3, beta1 0.9, beta2 0.999, epsilon 1e-8, weight decay 0.
- Evaluation: aggregate next-byte cross entropy in nats and top-1 byte accuracy over every validation target byte.
- Baseline: unigram byte distribution estimated only from training target bytes, Laplace alpha=1. It is diagnostic and does not influence model selection.

No hyperparameter search or validation-driven early stopping is performed in this run.

## Acceptance

The SFL-001 execution gate requires:
- final validation mean cross entropy is lower than the same model's untrained validation loss;
- checkpoint reload from the written file preserves fixed-input logits exactly;
- the reloaded checkpoint completes a real tokenizer → Core GenerationRunner → HEART-011 generation call and returns decodable non-empty UTF-8 text.

Baseline metrics are reported independently; the experiment does not require beating the unigram baseline to claim that the training, evaluation, and persistence path executed. Any claim about generalization or language capability is out of scope.

## Persistence boundary

The SKH01101 checkpoint contains model parameters and architecture context. DecoderTrainer's AdamW moments and step counter are not serialized. Therefore this experiment proves weight persistence for inference, not exact training resumption.

## Reproduction

From the repository root:

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo run --release -p sakura-model-adapter --example sfl001_learning_loop
```

The run writes metrics.md, training_history.csv, and checkpoint.skh011 under target/sfl001-run. CI uploads these as a workflow artifact and records the dataset/checkpoint SHA-256 values. Host timings describe the CI runner only and are not mobile-device benchmarks.

## Explicit non-goals

This task does not implement mini-batch training, optimizer-state checkpointing, chat formatting, sampling, EOS handling, streaming, a larger tokenizer vocabulary, runtime memory, agent tools, or production model promotion.
