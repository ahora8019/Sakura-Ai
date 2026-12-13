# HEART-008 — Independent Sequence-Generalization Benchmark

**Status:** Generator, compact pure-Rust GRU, manual BPTT, bounded Adam trainer, validation-only early stopping, baselines, and six-seed evaluation are implemented and CI-verified. The current 24-unit candidate substantially beats the train-only baselines on validation, but one task family remains below the provisional 35% per-task floor. HEART-008 is **NOT ACCEPTED / NOT PROMOTED**. The final-test partition remains untouched.

## Why this milestone exists

HEART-007's five-way split study is a useful partition-sensitivity diagnostic, but every run reuses the same 648-row corpus: all three tasks enumerate every length-3 tuple over a six-symbol alphabet. Repartitioning those rows cannot establish generalization to new task instances or a wider input domain. The prior HEART-007 held-out set has also already been inspected and must not be reused for tuning or represented as a pristine final test.

HEART-008 therefore introduces a new, explicitly versioned benchmark distribution. It is not a continuation of the old six-symbol task corpus and is not a natural-language benchmark.

## Scope

- Keep HEART-007 source and results immutable as a historical baseline.
- Create a separate experiment module/branch for the new benchmark.
- Expand the token alphabet to 16 symbols and support variable sequence lengths from 3 through 8.
- Use a learned token embedding and a task embedding as recurrent input.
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

- Pure-Rust one-layer GRU with learned 4D token embeddings, 2D task embeddings, variable-length sequence processing, and manual BPTT.
- Current 24-hidden-unit model has **2,502 parameters**. Adam supports decoupled weight decay, global gradient-norm clipping, deterministic mini-batches, and a hard update budget.
- Finite-difference gradient tests cover embeddings, recurrent gates, candidate path, and output head.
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
| **GRU-24, no positional embedding** | **2,502** | **0.952837** | **48.69%** |

The learned position-embedding ablation did not improve the 16-unit model and was removed. Increasing hidden width to 24 improved aggregate validation metrics over the 16-unit candidate.

### GRU-24 task-level validation

Six-seed mean accuracy, computed from each seed's validation task slices:

| Task | Mean validation accuracy |
|---|---:|
| ModularSum8 | 36.88% |
| AlternatingChecksum8 | 30.88% |
| RollingProductOffset8 | 78.30% |

The task/class-frequency baseline achieved validation CE 2.073692 and accuracy 13.20%; the non-recurrent histogram-centroid baseline achieved 12.00% accuracy (CE is not reported for this uncalibrated hard classifier). GRU-24 beats both aggregate baselines, but AlternatingChecksum8 remains below the provisional 35% per-task floor. Seed sensitivity also remains material: individual seed validation accuracy ranged from 41.87% to 56.60%.

Most runs selected checkpoints near the 30,000-step cap, so convergence is not established. The 24-unit experiment took about 144.2 seconds for all six seeds on hosted CI. This timing is not a device benchmark.

## Acceptance gates

1. Generator tests prove determinism, valid ranges, balanced task/length coverage, disjoint IDs, and no cross-partition duplicate sequences.
2. Model tests prove finite outputs, normalized probabilities, deterministic prediction, bounded training, and gradient correctness.
3. CI passes format, Clippy, all tests, reproducible training, and artifact verification.
4. Across six initialization seeds, the candidate beats both baselines on mean validation cross-entropy and meets the preregistered per-task validation floor. The 35% floor remains provisional and is not yet a final frozen acceptance protocol.
5. Freeze architecture, hyperparameters, training budget, and thresholds before a single final-test run. Report all task/length slices. If final-test performance fails, do not retune on that test set; create a new benchmark version.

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
6. **In progress:** targeted architecture ablation for the weak alternating-sum task. The current input has no explicit timestep/parity signal; test a fixed parity feature before considering more capacity.
7. Freeze a candidate and preregister final-test acceptance thresholds only after validation robustness is satisfactory.
8. Run the final test exactly once and record the outcome.
