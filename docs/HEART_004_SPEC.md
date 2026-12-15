# HEART-004 — Tiny character-level next-token model

- **Status:** COMPLETE — all acceptance gates passed on 2026-12-13.
- **Prerequisites:** HEART-002 checkpoint persistence and HEART-003 backend qualification are complete.
- **Branch:** `milestones/heart-004`, based on the completed `milestones/heart-003` branch.
- **Implementation boundary:** Isolated under `experiments/heart-004`. No production workspace, HEART-001/002 code, L0 governance, or dataset-ingestion lifecycle changes.

## Goal

Prove a complete, bounded neural-learning loop using a tiny character-level next-token model initialized from a deterministic seed and trained only on a generated synthetic corpus.

## Model and data

- Pure Rust; no Burn/Candle production dependency.
- Vocabulary: `abcdef` (6 characters).
- Architecture: two position-specific learned embeddings (embedding width 4) feeding a linear projection to vocabulary logits with softmax cross-entropy.
- Context length: 2 characters.
- Trainable parameter count: 102 (48 embedding parameters + 48 output weights + 6 biases).
- Training rule: for a context `(x, y)`, predict `x`; the generated continuation therefore alternates the initial two characters.
- The 36 possible context pairs are split deterministically: six `(x, next(x))` pairs are held out and never used for gradient updates; the other 30 pairs form the training set. Every vocabulary character remains represented in both context positions in the training split.
- This is a deliberately small compositional rule-learning smoke test, not natural-language generalization.
- Baseline: add-one-smoothed unigram distribution computed from training targets only.

## Resource and reproducibility limits

- Deterministic seeded initialization and deterministic sample order.
- Hard maximum of 10,000 training steps; an over-budget call fails before mutating model parameters.
- Checkpoint schema version 2 records vocabulary, context length, embedding dimension, seed, training cursor, and parameters. Loading validates version, shape, size, cursor, and finite parameter values.
- Checkpoint writes use a same-directory temporary file and atomic rename.
- Generation accepts exactly two valid initial characters and is limited to 128 generated characters.

## Acceptance results

1. Training cross-entropy decreases on the training split.
2. Held-out cross-entropy improves over the train-only unigram baseline; held-out exact-match accuracy reaches 100% on the six held-out pairs.
3. An exhaustive acceptance test evaluates all 36 context pairs across six independent initialization seeds (`0, 1, 7, 42, 2026, u64::MAX)); all predictions and four-character autoregressive continuations match the synthetic rule.
4. Generation rejects invalid contexts and requests above the 128-character limit.
5. Fixed seed/configuration reproduces metrics and predictions.
6. Save/load preserves predictions, evaluation metrics, and continued-training parity.
7. Truncated, unknown-version, incompatible-shape, oversized, and failed-write checkpoint cases fail closed; failed atomic writes leave no temporary files.
8. The 102-parameter model and 10,000-step ceiling are enforced.
9. Dedicated CI passed Format, Clippy, all 12 acceptance tests, release benchmark, and artifact upload. Workspace Rust CI passed Format, Clippy, and all workspace tests.

## Final benchmark evidence

- Environment: Linux x86_64, AMD EPYC 9V74, 2 vCPUs, Rust/Cargo 1.100.1.
- Training: 8,000 steps in 868,841 ns on the hosted runner.
- Training cross-entropy: 0.00030692.
- Held-out cross-entropy: 0.00031055.
- Train-only unigram baseline cross-entropy: 1.79175947.
- Held-out exact-match accuracy: 1.0000.
- 20,000 inference calls averaged 35 ns/call.
- Checkpoint size: 2,220 bytes.
- Process peak RSS: 2,844 KiB.

These are microbenchmark figures for a 102-parameter toy model on a hosted x86_64 runner. They do not predict larger-model throughput or Android/ARM/Redmi 13C/iOS performance.

## Explicit non-goals

No production LLM, Transformer, large-scale pretraining, fine-tuning, external dataset ingestion, BPE/tokenizer, model-provider integration, autonomous-agent claims, GPU/mobile performance claims, or SSD-as-VRAM claims. No production backend is adopted by this experiment.

## Exit decision

**HEART-004 is complete.** The experiment proves an end-to-end, deterministic, bounded neural-learning and autoregressive-generation path for one tiny synthetic rule. It does not prove broad language generalization or production readiness. Keep the pure-Rust path for this prototype; any larger architecture or backend decision requires a separately scoped milestone and representative benchmarks.

No PR, merge, or changes to `main` were made.
