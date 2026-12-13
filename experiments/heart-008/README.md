# HEART-008 — Independent Sequence-Generalization Benchmark

**Status:** Generator, pure-Rust GRU, manual BPTT, bounded Adam trainer, validation-only early stopping, baselines, and six-seed evaluation are implemented and CI-verified. The current 24-unit GRU with a fixed timestep-parity feature improves the aggregate validation result and brings the six-seed mean for all three task families to approximately the provisional 35% floor or higher. However, the weak task remains inconsistent across initialization seeds, and the new architecture has not yet passed a multi-split HEART-008 robustness study. HEART-008 is **NOT ACCEPTED / NOT PROMOTED**. The final-test partition remains untouched.

## Why this milestone exists

HEART-007's five-way split study is a useful partition-sensitivity diagnostic, but every run reuses the same 648-row corpus: all three tasks enumerate every length-3 tuple over a six-symbol alphabet. Repartitioning those rows cannot establish generalization to new task instances or a wider input domain. The prior HEART-007 held-out set has also already been inspected and must not be reused for tuning or represented as a pristine final test.

HEART-008 therefore introduces a new, explicitly versioned benchmark distribution. It is not a continuation of the old six-symbol task corpus and is not a natural-language benchmark.

## Scope

- Keep HEART-007 source and results immutable as a historical baseline.
- Create a separate experiment module/branch for the new benchmark.
- Expand the token alphabet to 16 symbols and support variable sequence lengths from 3 through 8.
- Use learned token and task embeddings plus a fixed timestep-parity scalar as recurrent input.
- Keep output classes at 8.
- Use three deterministic algorithmic task families:
  1. ModularSum8: sum all tokens modulo 8.
  2. AlternatingChecksum8: alternating signed sum (even positions positive, odd positions negative), modulo 8.
  3. RollingProductOffset8: initialize state to 1; for each token at index i, update state = (state * (token + 1) + i) mod 8; output final state.
- The task ID is an explicit input feature. All task families are balanced by split and sequence length.

## Data protocol

- Deterministic, versioned generator: `heart008-v1`.
- Train, validation, and final-test partitions use disjoint PRNG streams and sample-ID ranges.
- Exact duplicate sequences across partitions within the same task family are rejected.
- Partition sizes: 6,000 train / 1,500 validation / 3,000 final-test examples per task family; balanced across lengths 3–8.
- Training and architecture selection may read train and validation only. Final-test access is reserved for a one-time evaluation after architecture, hyperparameters, training budget, and acceptance thresholds are frozen.
- The manifest records generator version, split identifiers, counts, task/length histograms, duplicate-check result, and partition digests.
- This is a protocol boundary, not a cryptographic secrecy claim. The controls are preregistration, no tuning on final test, and independent sample IDs/domains.

## Model and training implementation

- Pure-Rust one-layer GRU with 4D learned token embeddings, 2D learned task embeddings, one fixed parity input (+1 at even positions, -1 at odd positions), variable-length sequence processing, and manual BPTT.
- Current 24-hidden-unit model has **2,574 parameters**. Adam supports decoupled weight decay, global gradient-norm clipping, deterministic mini-batches, and a hard update budget.
- Finite-difference gradient tests cover embeddings, recurrent gates, candidate path, parity input weights, and output head.
- Training harness: six fixed initialization seeds, validation-only early stopping/checkpoint selection, train-only task/class-frequency baseline, non-recurrent task-conditioned token-histogram nearest-centroid baseline, and per-task/per-length reporting.
- Hosted CI verifies format, Clippy with warnings denied, tests, generator smoke check, six-seed training, HEART-007 validation sweep/robustness diagnostics, and artifact upload.
- Hosted CI results are not mobile, ARM, GPU, or local-device performance qualification.

## Validation results (final-test partition not accessed)

All results below use generator `heart008-v1`, fixed train/validation partitions, six initialization seeds, LR=0.003, weight decay=0.01, and a 30,000-update maximum. Validation is used for model selection; the final-test partition is not read.

| Candidate | Parameters | Mean validation CE | Mean validation accuracy |
|---|---:|---:|---:|
| GRU-8 | 502 | 1.268436 | 31.74% |
| GRU-16, no positional embedding | 1,310 | 1.053078 | 43.42% |
| GRU-16 + learned position embedding | 1,422 | 1.063301 | 43.38% |
| GRU-24, no parity feature | 2,502 | 0.952837 | 48.69% |
| **GRU-24 + fixed parity feature** | **2,574** | **0.894555** | **50.94%** |

The learned position-embedding ablation did not improve the 16-unit model and was removed. The fixed parity scalar is a distinct, non-learned feature that directly exposes even/odd timestep information needed by AlternatingChecksum8. It improves aggregate validation metrics over the 24-unit no-parity candidate.

### Task-level validation for GRU-24 + fixed parity

Six-seed mean accuracy, computed from the six validation task slices:

| Task | Mean validation accuracy |
|---|---:|
| ModularSum8 | 37.26% |
| AlternatingChecksum8 | 35.08% |
| RollingProductOffset8 | 80.49% |

The task/class-frequency baseline achieved validation CE 2.073692 and accuracy 13.20%; the non-recurrent histogram-centroid baseline achieved 12.00% accuracy (CE is not reported for this uncalibrated hard classifier). The candidate beats both aggregate baselines. AlternatingChecksum8 only narrowly clears the provisional 35% six-seed mean floor: its per-seed accuracy values range from 23.40% to 51.80%, showing substantial initialization sensitivity. Overall per-seed validation accuracy ranges from 43.40% to 60.07%.

The six selected checkpoints used 22,500 to 30,000 updates; three selected the 30,000-step cap. Convergence is not established. The six-seed experiment took 137.068 seconds on hosted CI. This timing is not a device benchmark.

## Acceptance gates

1. Generator tests prove determinism, valid ranges, balanced task/length coverage, disjoint IDs, and no cross-partition duplicate sequences.
2. Model tests prove finite outputs, normalized probabilities, deterministic prediction, bounded training, and gradient correctness.
3. CI passes format, Clippy, all tests, reproducible training, and artifact verification.
4. Across six initialization seeds, the candidate beats both baselines on mean validation cross-entropy and meets the provisional per-task validation floor. The current mean barely clears 35% for AlternatingChecksum8, but individual-seed spread is material.
5. A multi-split HEART-008 robustness study must confirm the candidate is not an artifact of one train/validation partition. This study must continue to use train/validation only.
6. Freeze architecture, hyperparameters, training budget, and thresholds before a single final-test run. Report all task/length slices. If final-test performance fails, do not retune on that test set; create a new benchmark version.

## Non-goals

- This benchmark does not establish language understanding, reasoning, code generation, or useful assistant capability.
- It does not complete L0 or HEART-005.
- It does not qualify execution on Redmi 13C, iPhone, CPU/GPU backends, SSD-as-VRAM, or low-memory devices.
- It does not authorize edits to main, production promotion, or changes to protected directories.

## Implementation status and next sequence

1. **Done:** deterministic benchmark generator, partition manifest, and generator tests.
2. **Done:** learned embeddings, variable-length GRU, manual BPTT, and finite-difference gradient tests.
3. **Done:** bounded Adam training/evaluation API and state/budget tests.
4. **Done:** six-seed trainer, validation-only early stopping, baselines, and per-task/per-length reporting.
5. **Done:** GRU-8/16/24 capacity comparisons and learned-position ablation.
6. **Done:** fixed timestep-parity feature and six-seed validation-only comparison.
7. **Done (implementation only):** add the three-split × three-initialization validation-only robustness study and pairwise cross-split sequence-overlap diagnostics with unit tests. CI execution and numeric results are still pending.
8. Review the robustness results and decide whether the current candidate meets pre-registered stability gates; do not tune against final-test.
9. Freeze a candidate and preregister final-test acceptance thresholds only after validation robustness is satisfactory.
10. Run the final test exactly once and record the outcome.


## Multi-split robustness study protocol

A dedicated HEART-008 validation-only robustness study is implemented in `examples/robustness_study.rs` and wired into the experiment workflow. The preregistered matrix is three data-partition seeds (`13, 77, 2027`) crossed with three initialization seeds (`0, 42, 2026`), for nine training runs. Each run retains the 24-unit GRU with the fixed timestep-parity feature, LR=0.003, weight decay=0.01, a 30,000-update cap, validation-only checkpoint selection, and the same early-stopping policy as the six-seed trainer. The study reports split-level, run-level, and per-task validation metrics. It never reads the `final_test` field; logs explicitly state `final_test_accessed=false`. It also reports pairwise overlap counts for task-conditioned sequences across the three generated splits (train↔train, validation↔validation, and cross train↔validation), with unit tests confirming overlap is keyed by `(task, sequence)` rather than sample ID. This overlap report is descriptive: because each split seed independently samples from the same finite sequence space, the nine runs are not nine independent external datasets and some sequence reuse across split seeds is expected. These split changes quantify sensitivity to generated train/validation partitions and initialization, not external-domain or natural-language generalization. Results are pending CI execution. HEART-008 remains **NOT ACCEPTED / NOT PROMOTED**.
