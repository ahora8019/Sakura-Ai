# HEART-008 — Independent Sequence-Generalization Benchmark

**Status:** Data generator, compact GRU, manual BPTT, bounded Adam mini-batch training, evaluation API, and six-seed validation harness are implemented. The 10,000-update validation experiment passed; the 30,000-update experiment's training step completed, but its artifact-upload step failed and the run did not produce an inspectable artifact. HEART-008 remains not accepted; no final-test evaluation or promotion has occurred.

## Why this milestone exists

HEART-007's five-way split study is a useful partition-sensitivity diagnostic, but every run reuses the same 648-row corpus: all three tasks enumerate every length-3 tuple over a six-symbol alphabet. Repartitioning those rows cannot establish generalization to new task instances or a wider input domain. The prior HEART-007 held-out set has also already been inspected and must not be reused for tuning or represented as a pristine final test.

HEART-008 therefore introduces a new, explicitly versioned benchmark distribution. It is not a continuation of the old six-symbol task corpus and is not a natural-language benchmark.

## Scope

- Keep HEART-007 source and results immutable as a historical baseline.
- Create a separate experiment module/branch for the new benchmark.
- Expand the token alphabet to 16 symbols and support variable sequence lengths from 3 through 8.
- Use a learned token embedding and a task embedding as recurrent input; do not hard-code the old 9-feature input.
- Keep output classes at 8.
- Use three deterministic algorithmic task families:
  1. ModularSum8: sum all tokens modulo 8.
  2. AlternatingChecksum8: alternating signed sum (even positions positive, odd positions negative), modulo 8.
  3. RollingProductOffset8: initialize state to 1; for each token at index i, update state = (state * (token + 1) + i) mod 8; output final state.
- The task ID is an explicit input feature. All task families must be balanced by split and sequence length.

## Data protocol

- Dataset generator must be deterministic and versioned, with a recorded generator version and seeds.
- Generate train, validation, and final-test partitions from disjoint PRNG streams and disjoint sample-ID ranges. Never derive final-test examples by reshuffling training/validation data.
- Enforce no exact sequence duplicates across partitions within the same task family. Assert this in tests.
- Suggested initial sizes: 6,000 train / 1,500 validation / 3,000 final-test examples per task family, balanced across lengths 3–8. Adjust only if runtime constraints require it, and record any adjustment before evaluating the model.
- Training and architecture selection may read train and validation only. Final-test access is a one-time, post-freeze evaluation after architecture, hyperparameters, training budget, and acceptance thresholds have been committed.
- Store a manifest containing generator version, split seed identifiers, sample counts, task/length histograms, duplicate-check result, and a digest of each partition. Do not store or print final-test labels in tuning logs.
- Because the generator is deterministic and code is public, this is a protocol boundary rather than a cryptographic secrecy claim. The important controls are preregistration, no tuning on final test, and independent sample IDs/domains.

## Model experiment

- Implemented foundation: pure-Rust one-layer GRU, 4D token embeddings, 2D task embeddings, 8 hidden units, 8 output classes (502 parameters total), variable-length sequence processing, and manual BPTT.
- Training API now includes configurable Adam, decoupled weight decay, global gradient-norm clipping, a hard maximum-step budget, deterministic batch updates, and mean cross-entropy/accuracy evaluation.
- Training API tests verify parameter updates, same-seed determinism, empty-batch rejection, and no parameter mutation after the step budget is exhausted.
- The six-seed training harness is implemented: bounded mini-batch updates, validation-only early stopping, a train-only task/class-frequency baseline, a non-recurrent task-conditioned token-histogram nearest-centroid baseline, and per-task/per-length validation reporting. The first strict-Clippy run exposed one style issue in the example; it was corrected. CI run #49 completed the 30,000-update trainer step successfully, but artifact upload failed; the branch workflow is being hardened to verify result files and surface the training report in the job summary.
- Add a train-only majority/class-frequency baseline and a simple non-recurrent baseline.
- Include finite-difference gradient checks for embedding, recurrent gates, and output head.
- Use at least six initialization seeds for validation robustness.
- Record parameter count, training steps, validation CE/accuracy, per-task metrics, per-length metrics, and wall-clock time.
- Do not claim mobile/GPU performance from hosted CI.

## Acceptance gates

1. Generator tests prove determinism, valid ranges, balanced task/length coverage, disjoint IDs, and no cross-partition duplicate sequences.
2. Model tests prove finite outputs, valid probability normalization, deterministic prediction, bounded training, and gradient correctness.
3. CI passes format, Clippy with warnings denied, all tests, and reproducible validation experiment.
4. Across six initialization seeds, the candidate beats both baselines on mean validation cross-entropy and has no task-family validation accuracy below the preregistered floor (initial proposal: 35%; finalize before running).
5. Freeze the candidate and all evaluation settings before a single final-test run. Report results honestly, including any failed task/length slices. If final-test performance fails, do not retune on that test set; create a new benchmark version.

## Non-goals

- This benchmark does not establish language understanding, reasoning, code generation, or useful assistant capability.
- It does not complete L0 or HEART-005.
- It does not qualify execution on Redmi 13C, iPhone, CPU/GPU backends, SSD-as-VRAM, or low-memory devices.
- It does not authorize edits to main, production promotion, or changes to protected directories.

## Implementation status and next sequence

1. **Done:** benchmark data types, deterministic generator, partition manifest, and generator tests.
2. **Done:** learned token/task embeddings, variable-length GRU forward pass, manual BPTT, and finite-difference gradient tests.
3. **Done:** bounded Adam training/evaluation API and training-state tests.
4. **Done:** six-seed trainer, validation-only early stopping, train-only baselines, and per-task/per-length reporting.
5. Recover and inspect the 30,000-update validation report; only then decide whether the fixed GRU is under-trained or needs architectural changes.
6. Freeze a candidate and preregister final-test acceptance thresholds before any final-test access.
7. Run the final test exactly once and record the outcome.