# HEART-005 implementation plan

- **Design:** `docs/superpowers/specs/2026-12-13-heart-005-multi-pattern-learning-design.md`
- **Branch:** `milestones/heart-005`
- **Design approval:** Product Owner approved on 2026-12-13.
- **Execution rule:** Test-first. Keep all HEART-005 code under `experiments/heart-005`; do not modify HEART-001/002 runtime, L0, or `main`.

## Task 1 — Isolated Rust experiment scaffold and acceptance contract

1. Add an isolated Cargo package with only existing lightweight dependencies (`serde`, `serde_json`, test-only `tempfile`).
2. Add acceptance tests for the three rule definitions, 648-example generation, stratified/disjoint split, train-only baseline, no held-out leakage, model training/evaluation, six-seed reproducibility, checkpoint round-trip/resume/corruption/atomicity, and resource limits.
3. Add a dedicated GitHub Actions workflow matching the repository's Rust format/Clippy/test gates.
4. Capture a genuine RED result from the tests-only state before implementation. A compile failure due to missing model APIs is valid RED; formatting or workflow configuration failures are not.

## Task 2 — Dataset and independent rule oracle

1. Implement explicit rule IDs and a pure reference target function for modular sum, modular product-plus-offset, and folded XOR.
2. Generate exactly 648 deterministic examples.
3. Produce a deterministic, stratified 75/25 split per pattern (162 train / 54 held out); verify disjointness and required coverage.
4. Compute add-one-smoothed per-pattern target-frequency baseline exclusively from training examples.
5. Expose auditable split metadata and training iterator boundaries for leakage tests.

## Task 3 — Pure-Rust MLP

1. Implement 21 input features (3 pattern one-hot + 18 symbol one-hot), 48 ReLU hidden units, and 6 output logits.
2. Keep parameter count exactly 1,350; deterministic seeded initialization and deterministic sample ordering.
3. Implement numerically stable softmax cross-entropy, gradients, and SGD.
4. Enforce the 20,000-step hard budget before any mutation.
5. Report training/held-out metrics overall and per pattern, confusion matrix, and incorrect held-out examples.
6. Evaluate fixed seeds 0, 1, 7, 42, 2026, and `u64::MAX`; do not tune against held-out metrics.

## Task 4 — Versioned checkpoint and bounded inference

1. Persist schema version, architecture dimensions, vocabulary, rule-set version, seed, training cursor, and parameters.
2. Enforce a bounded checkpoint size and reject invalid version, metadata, shape, non-finite parameters, truncation, and oversized input before exposing model state.
3. Use same-directory temporary file + flush/sync + atomic rename; clean temporary files on failure.
4. Verify prediction/evaluation parity after reload and resumed-training parity against uninterrupted training.

## Task 5 — Benchmark, documentation, and final verification

1. Benchmark training time, inference latency, checkpoint size, and peak RSS when available.
2. Record exact runner OS/CPU/Rust toolchain and raw output; do not extrapolate hosted x86_64 metrics to mobile.
3. Run experiment format, Clippy, tests, release benchmark, and root workspace format/Clippy/tests.
4. Update `AGENT_WORKLOG.md` with actual RED/GREEN evidence, exact metrics, CI run IDs, limitations, and next gate.
5. Mark HEART-005 complete only if training loss decreases and held-out cross-entropy beats the train-only baseline overall, with per-pattern results transparently reported. If it fails, preserve the failure evidence and leave the milestone open.

## Explicit non-goals

No Transformer, attention, language-model claims, tokenizer/BPE, external/private data, GPU, Burn/Candle, SSD-as-VRAM, mobile-performance claims, production ingestion, L0 changes, PR, merge, or main-branch edits.
