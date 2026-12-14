# HEART-008 — Independent Sequence-Generalization Benchmark

**Status:** Generator, pure-Rust GRU, manual BPTT, bounded Adam trainer, validation-only early stopping, baselines, six-seed evaluation, and the preregistered three-split × three-initialization robustness study are implemented and CI-verified. The 24-unit GRU with fixed timestep parity now exceeds the provisional 35% **nine-run mean** floor for every task in the fixed-order seed-factorization study: ModularSum8 45.85%, AlternatingChecksum8 43.97%, RollingProductOffset8 79.44%. However, individual initialization/split combinations remain below 35% on the first two tasks, so seed robustness is not yet established and HEART-008 remains **NOT ACCEPTED / NOT PROMOTED**. The preregistered 18-run study is complete. Overall task means pass, and all six initialization-seed means pass narrowly, but the split-level AlternatingChecksum8 mean on split 77 is 33.93%, below the 35% gate. HEART-008 remains **NOT ACCEPTED / NOT PROMOTED**. HEART-008 is **NOT ACCEPTED / NOT PROMOTED**. The final-test partition remains untouched.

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

The task/class-frequency baseline achieved validation CE 2.073692 and accuracy 13.20%; the non-recurrent histogram-centroid baseline achieved 12.00% accuracy (CE is not reported for this uncalibrated hard classifier). The candidate beats both aggregate baselines on this fixed split. However, AlternatingChecksum8 only narrowly clears the provisional 35% six-seed mean floor: its per-seed accuracy values range from 23.40% to 51.80%, showing substantial initialization sensitivity. Overall per-seed validation accuracy ranges from 43.40% to 60.07%. This single-split result was provisional and is superseded for robustness decisions by the multi-split study below.

The six selected checkpoints used 22,500 to 30,000 updates; three selected the 30,000-step cap. Convergence is not established. The six-seed experiment took 137.068 seconds on hosted CI. This timing is not a device benchmark.

## Acceptance gates

1. Generator tests prove determinism, valid ranges, balanced task/length coverage, disjoint IDs, and no cross-partition duplicate sequences.
2. Model tests prove finite outputs, normalized probabilities, deterministic prediction, bounded training, and gradient correctness.
3. CI passes format, Clippy, all tests, reproducible training, and artifact verification.
4. Across six initialization seeds, the candidate beats both baselines on mean validation cross-entropy and meets the provisional per-task validation floor. The current mean barely clears 35% for AlternatingChecksum8, but individual-seed spread is material.
5. **Failed:** the preregistered multi-split HEART-008 robustness study did not meet the provisional 35% per-task mean floor for ModularSum8 or AlternatingChecksum8. Do not freeze or promote this candidate.
6. A future candidate requires a new validation-only experiment with a clearly stated protocol and no use of final-test. Only after all validation robustness gates pass may architecture, hyperparameters, training budget, and final-test thresholds be frozen for a single final-test run.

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
7. **Done:** three-split × three-initialization validation-only robustness study and pairwise cross-split sequence-overlap diagnostics with unit tests; CI run #72 passed and the report artifact was inspected.
8. **Done — candidate rejected:** robustness metrics fail the provisional 35% mean floor on ModularSum8 and AlternatingChecksum8. Do not access final-test.
9. Define a new candidate/protocol and rerun validation-only experiments; freeze a candidate and preregister final-test thresholds only after robustness is satisfactory.
10. Run the final test exactly once only after the freeze gate passes.


## Multi-split robustness study protocol

A dedicated HEART-008 validation-only robustness study is implemented in `examples/robustness_study.rs` and wired into the experiment workflow. The preregistered matrix is three data-partition seeds (`13, 77, 2027`) crossed with three initialization seeds (`0, 42, 2026`), for nine training runs. Each run retains the 24-unit GRU with the fixed timestep-parity feature, LR=0.003, weight decay=0.01, a 30,000-update cap, validation-only checkpoint selection, and the same early-stopping policy as the six-seed trainer. The study reports split-level, run-level, and per-task validation metrics. It never reads the `final_test` field; logs explicitly state `final_test_accessed=false`. It also reports pairwise overlap counts for task-conditioned sequences across the three generated splits (train↔train, validation↔validation, and cross train↔validation), with unit tests confirming overlap is keyed by `(task, sequence)` rather than sample ID. This overlap report is descriptive: because each split seed independently samples from the same finite sequence space, the nine runs are not nine independent external datasets and some sequence reuse across split seeds is expected. These split changes quantify sensitivity to generated train/validation partitions and initialization, not external-domain or natural-language generalization. Results are pending CI execution. HEART-008 remains **NOT ACCEPTED / NOT PROMOTED**.

## Initial multi-split diagnostic with cross-split overlap (CI run #72; superseded)

The preregistered matrix used partition seeds [13, 77, 2027] × initialization seeds [0, 42, 2026] = 9 runs. The architecture and configuration were frozen at 24 hidden units + fixed timestep parity, 2,574 parameters, LR=0.003, WD=0.01, and a 30,000-update cap. Checkpoint selection used validation only.

| Split seed | Mean validation CE | Mean validation accuracy |
|---|---:|---:|
| 13 | 0.928903 | 48.59% |
| 77 | 1.081483 | 43.86% |
| 2027 | 0.908979 | 51.01% |
| **All 9 runs** | **0.973122** | **47.82%** |

Nine-run mean task accuracy:

| Task | Mean validation accuracy |
|---|---:|
| ModularSum8 | 30.90% |
| AlternatingChecksum8 | 31.64% |
| RollingProductOffset8 | 80.90% |

This initial diagnostic showed 30.90% ModularSum8 and 31.64% AlternatingChecksum8. It used independently generated split seeds that had sequence overlap; the result is retained as a historical diagnostic and is superseded by the globally disjoint rerun below. The nine-run hosted-CI training study took 200.642 seconds; this is not a local/mobile/ARM/GPU benchmark.

### Cross-split overlap diagnostics

Pairwise overlap is counted by unique (task, sequence) pairs, not sample IDs:

| Split pair | Train/train | Validation/validation | Cross train/validation (both directions) |
|---|---:|---:|---:|
| 13 ↔ 77 | 783 | 43 | 382 |
| 13 ↔ 2027 | 784 | 48 | 364 |
| 77 ↔ 2027 | 781 | 39 | 388 |

These non-zero counts were expected because each split sampled from the same finite sequence domain. This diagnostic is retained to explain why the robustness protocol was strengthened.

CI run #72 (49166238564) passed all workflow steps, including format, Clippy, tests, generator smoke check, six-seed training, the nine-run robustness study, report verification, and artifact upload. Artifact 16697812870 was inspected. The report explicitly records final_test_accessed=false; final-test remains untouched.

**Decision:** HEART-008 remains **NOT ACCEPTED / NOT PROMOTED**. Do not tune against final-test, claim general reasoning/language capability, or infer device performance from hosted CI.

## Globally disjoint train/validation robustness rerun (CI run #76)

To remove cross-split sequence reuse from the robustness comparison, the generator now supports a group of split seeds with one shared uniqueness set for train and validation rows. Each split retains its own final-test partition, disjoint from that split's train/validation rows; final-test is never included in the shared robustness set or read by the study. Sample IDs are namespaced per split. A test verifies globally unique task-conditioned train/validation sequences and IDs, plus local final-test separation.

The preregistered 3 partition seeds × 3 initialization seeds = 9 runs were repeated with the same model and training configuration. Pairwise overlap is now zero for train/train, validation/validation, and both train/validation directions across all split pairs.

| Split seed | Mean validation CE | Mean validation accuracy |
|---|---:|---:|
| 13 | 0.928903 | 48.59% |
| 77 | 0.913812 | 49.67% |
| 2027 | 0.895130 | 51.25% |
| **All 9 runs** | **0.912615** | **49.83%** |

Nine-run mean task accuracy:

| Task | Mean validation accuracy |
|---|---:|
| ModularSum8 | 34.30% |
| AlternatingChecksum8 | 34.67% |
| RollingProductOffset8 | 80.53% |

Despite zero cross-split overlap, ModularSum8 and AlternatingChecksum8 remain below the provisional 35% task floor. The aggregate result improves to 49.83%, but the candidate still fails the predeclared per-task gate. Selected checkpoints used 18,000–30,000 updates; convergence is not established. Nine-run hosted-CI runtime was 215.374 seconds, not a local/mobile/ARM/GPU benchmark.

### Remaining experimental confound

The robustness trainer currently derives both model initialization and minibatch shuffle order from the same run seed. Therefore, the observed run-to-run spread cannot yet be attributed to initialization alone; it combines initialization and sample-order effects. The next diagnostic should freeze the minibatch order within each data split while varying initialization seeds, or otherwise factor those seed dimensions explicitly. Do not tune against final-test.

CI run #76 (49167425809) passed format, Clippy, HEART-007/HEART-008 tests, generator smoke check, six-seed training, the disjoint nine-run robustness study, HEART-007 validation diagnostics, report verification, and artifact upload. Artifact 16698632540 was inspected. The report explicitly records final_test_accessed=false.

**Decision:** HEART-008 remains **NOT ACCEPTED / NOT PROMOTED**. The globally disjoint robustness rerun is stronger evidence, but the current candidate fails two task floors. Final-test remains untouched.

## Factorized initialization vs minibatch-order study (CI run #80)

The previous robustness trainer coupled model initialization and minibatch-order RNG to one seed. This study separates them: initialization varies over [0, 42, 2026], while each data split uses one fixed, split-specific minibatch order shared across all three initialization runs. Train/validation partitions remain globally disjoint across split seeds [13, 77, 2027]. The final-test partition is not read.

| Split seed | Mean validation CE | Mean validation accuracy |
|---|---:|---:|
| 13 | 0.778484 | 56.41% |
| 77 | 0.865395 | 53.36% |
| 2027 | 0.626755 | 59.49% |
| **All 9 runs** | **0.756878** | **56.42%** |

Nine-run mean task accuracy:

| Task | Mean validation accuracy |
|---|---:|
| ModularSum8 | 45.85% |
| AlternatingChecksum8 | 43.97% |
| RollingProductOffset8 | 79.44% |

All three task means exceed the provisional 35% mean floor. Nevertheless, individual run values still show material initialization sensitivity: ModularSum8 ranges from 32.13% to 52.53%; AlternatingChecksum8 ranges from 29.00% to 52.20%. Thus the mean-floor gate passes, but the robustness gate is not considered satisfied: the sample is only three initialization seeds × three splits, and several individual task/run cells remain below 35%.

| Split | Initialization seed | ModularSum8 | AlternatingChecksum8 | RollingProductOffset8 |
|---|---:|---:|---:|---:|
| 13 | 0 | 52.07% | 49.93% | 82.40% |
| 13 | 42 | 52.53% | 50.60% | 75.93% |
| 13 | 2026 | 32.13% | 29.27% | 82.87% |
| 77 | 0 | 50.47% | 52.20% | 78.60% |
| 77 | 42 | 34.47% | 29.00% | 81.53% |
| 77 | 2026 | 40.20% | 32.47% | 81.33% |
| 2027 | 0 | 49.40% | 52.00% | 77.87% |
| 2027 | 42 | 49.80% | 49.07% | 73.40% |
| 2027 | 2026 | 51.60% | 51.20% | 81.07% |

Because the batch order is now held constant within each split, the remaining variation across the three runs per split is attributable to initialization under this protocol, rather than a different minibatch permutation. The split-specific permutations still differ between data splits. This is a controlled sensitivity study, not proof of out-of-domain generalization.

CI run #80 (`49169122403`) passed format, Clippy, HEART-007 and HEART-008 tests, generator smoke check, six-seed training, the factorized nine-run study, HEART-007 validation diagnostics, result verification, and artifact upload. Artifact `16699328020` was inspected. The report states `final_test_accessed=false`. Nine-run hosted-CI runtime was 258.423 seconds; not a device benchmark. Selected checkpoints used 27,000–30,000 updates in the robustness study, so convergence is not established.

**Decision:** the candidate clears the aggregate per-task mean floor in this factorized study, but remains **NOT ACCEPTED / NOT PROMOTED** pending a larger pre-registered initialization sample and explicit stability criteria. Final-test remains untouched.

## Preregistered six-initialization-seed robustness study

Before inspecting the next run's metrics, expand the factorized study to six initialization seeds `[0, 1, 7, 42, 2026, u64::MAX]` crossed with the same three globally disjoint split seeds `[13, 77, 2027]`, for 18 total runs. Keep architecture, optimizer, training cap, validation-only checkpoint selection, and split-specific fixed minibatch order unchanged. The final-test partition remains inaccessible.

**Acceptance gates for this study (validation only):**

1. Each task's overall mean accuracy across all 18 runs must be at least 35%.
2. For each of the three data splits, each task's mean across its six initialization seeds must be at least 35%.
3. For each of the six initialization seeds, each task's mean across the three data splits must be at least 35%.

All three gates must pass for all three task families. Report the full 18-run per-task matrix and the min/max of the six initialization-seed means per task. If any gate fails, retain NOT ACCEPTED and do not access final-test. These thresholds do not establish external-domain generalization or device performance.

## Six-initialization-seed robustness study — completed (CI run #83)

Protocol: globally disjoint train/validation partitions [13, 77, 2027] × initialization seeds [0, 1, 7, 42, 2026, u64::MAX] = 18 runs. For each split, the minibatch-order stream is fixed and shared across all six initialization seeds. Model initialization varies independently. Architecture/configuration remains GRU-24 + fixed parity, 2,574 parameters, LR=0.003, WD=0.01, max 30,000 updates. Checkpoint selection uses validation only. Final-test remains unread.

### Aggregate metrics

| Metric | Result |
|---|---:|
| Mean validation CE | 0.835996 |
| Mean validation accuracy | 53.67% |
| ModularSum8 mean accuracy | 41.79% |
| AlternatingChecksum8 mean accuracy | 40.03% |
| RollingProductOffset8 mean accuracy | 79.19% |

### Split-level task means

| Split | ModularSum8 | AlternatingChecksum8 | RollingProductOffset8 |
|---|---:|---:|---:|
| 13 | 37.10% | 35.91% | 80.41% |
| 77 | 37.64% | **33.93%** | 81.54% |
| 2027 | 50.62% | 50.26% | 75.61% |

### Initialization-seed means across all three splits

| Initialization seed | ModularSum8 | AlternatingChecksum8 | RollingProductOffset8 |
|---|---:|---:|---:|
| 0 | 50.65% | 51.38% | 79.62% |
| 1 | 35.60% | 35.85% | 80.56% |
| 7 | 42.13% | 36.02% | 78.84% |
| 42 | 45.60% | 42.89% | 76.95% |
| 2026 | 41.31% | 37.65% | 81.76% |
| u64::MAX | 35.42% | 36.42% | 77.40% |

### Preregistered gate assessment

1. **Overall per-task mean ≥35%:** PASS for all three tasks.
2. **Each split's per-task mean ≥35%:** FAIL. Split 77 AlternatingChecksum8 = 33.93%.
3. **Each initialization seed's per-task mean across splits ≥35%:** PASS, but the weakest values are close to the floor (ModularSum8 35.42%, AlternatingChecksum8 35.85%).

Because all gates were required, the candidate **fails acceptance**. The aggregate mean is not enough to hide the split-specific weakness. No hyperparameter changes were made based on final-test; it remains untouched.

CI run #83 (`49170243345`) passed format, Clippy, HEART-007/HEART-008 tests, generator smoke check, six-seed training, 18-run robustness study, HEART-007 validation diagnostics, result verification, and artifact upload. Artifact `16700261555` was inspected. Cross-split train/train, validation/validation, and train/validation sequence overlap are all zero. Report records `final_test_accessed=false`. Hosted-CI robustness runtime was 414.793 seconds; this is not a local/mobile/ARM/GPU benchmark. Selected checkpoints were mostly 28,000–30,000 updates; convergence is not established.

**Decision:** HEART-008 remains **NOT ACCEPTED / NOT PROMOTED**. The remaining failure is split-specific AlternatingChecksum8 robustness; do not lower the threshold after seeing results and do not access final-test. Any next candidate must be a new validation-only experiment with a preregistered protocol.


## Next diagnostic — extended training budget

A preregistered 30k-versus-45k validation-only training-budget diagnostic is defined in [TRAINING_BUDGET_STUDY.md](TRAINING_BUDGET_STUDY.md) and implemented in `examples/training_budget_study.rs`. It keeps the GRU-24 architecture, optimizer, split seeds, initialization seeds, and batch-order protocol fixed. It does not access `final_test` and cannot promote HEART-008. The dedicated workflow is `.github/workflows/heart-008-training-budget.yml`; results remain pending until its run and artifact are inspected.
