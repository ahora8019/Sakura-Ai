# HEART-005 Adam + Tanh experiment

- **Status:** Experimental implementation on an isolated branch; validation pending.
- **Branch:** `experiments/heart-005-adam-tanh`.
- **Baseline branch:** `milestones/heart-005` remains unchanged.
- **Approval:** Product Owner approved this comparison experiment on 2026-12-13.

## Hypothesis

The current 21→48→6 ReLU MLP trained with mini-batch SGD does not reliably beat the train-only baseline for all three synthetic rule families. This branch tests whether a smoother hidden activation and adaptive optimizer improve optimization without changing the model's representational capacity.

## Fixed architecture and data

- 21 one-hot input features: 3 pattern-ID features and 3 groups of 6 symbol features.
- 48 hidden units; 6 output classes; 1,350 trainable parameters.
- Same three rule families, generated 648 examples, deterministic stratified 75/25 split, train-only per-pattern baseline, and six fixed seeds.
- Held-out examples remain excluded from optimizer updates.

## Experimental configuration

- Hidden activation: Tanh; derivative (1-h^2).
- Optimizer: Adam, `beta1=0.9`, `beta2=0.999`, `epsilon=1e-8`.
- Learning rate: `0.01`.
- Weight decay: `0.0`.
- Batch size: 16.
- Hard optimizer-step cap: 100,000 per run.
- Adam first and second moments are persisted in checkpoint schema v2 so resumed training is equivalent to uninterrupted training.

## Acceptance and interpretation

- Keep the strict per-pattern baseline assertion for every fixed seed.
- Preserve exact-match accuracy, per-pattern and aggregate cross-entropy, confusion matrix, and incorrect examples.
- Verify deterministic 21-feature one-hot encoding, deterministic training, checkpoint round-trip, resumed-training parity, and pre-mutation step-budget enforcement.
- Report all failures. A 90% accuracy target is an experimental aspiration, not a reason to weaken evaluation or tune against held-out data.
- Tanh is smooth but not periodic; this experiment tests an optimization hypothesis, not a claim that Tanh intrinsically solves modular arithmetic.
- No changes to the production runtime, original HEART-005 branch, `main`, L0, external data ingestion, or mobile qualification.

## Validation status

Implementation has been pushed, but no GitHub Actions run has yet been returned for this experiment branch. Do not describe the code as tested or the experiment as successful until CI and benchmark artifacts are available.


## Validation results — 2026-12-13

- **Dedicated CI:** Run #52 (ID `49043577532`) passed Format and Clippy. The acceptance suite ran 12 tests: 10 passed and 2 failed. The failures were the aggregate held-out baseline test and six-seed per-pattern baseline test. The diagnostic release benchmark and artifact upload both succeeded despite acceptance failure.
- **Test failure, seed 42:** Aggregate held-out CE 2.26483065 vs baseline 1.78627113. Per-pattern held-out CE: ModularSum 2.93572637 (baseline 1.80433742), ModularProductOffset 2.82645536 (baseline 1.82703170), FoldedXor 1.03231022 (baseline 1.72744426). Exact-match accuracies: 75.93%, 72.22%, and 83.33%, respectively.
- **Six-seed benchmark:** Every seed drove training CE to the displayed 0.00000000, but held-out CE ranged from 1.57677257 to 3.69033617 and exact-match accuracy ranged from 62.35% to 79.01%. No seed beat every per-pattern baseline. ModularProductOffset failed its per-pattern baseline for all six seeds; ModularSum failed for five of six; FoldedXor passed for four of six.
- **Interpretation:** Adam + Tanh + zero weight decay + 100,000 steps overfits the 486 training examples. The result does not support a Grokking claim or reliable generalization. The experiment is **not qualified** and must not replace the original SGD/ReLU baseline.
- **Benchmark environment:** Ubuntu 26.04, AMD EPYC 7763, 2 vCPUs, Rust/Cargo 1.100.1.
- **Performance:** Each 100,000-step training run took approximately 2.59–2.67 seconds in release mode. Six-seed benchmark wall time was 15.74 seconds; inference averaged 980 ns/call; checkpoint size 87,408 bytes; peak RSS 2,924 KiB. Hosted Linux x86_64 only; no mobile claims.
- **Artifact:** #16646107218 (`heart-005-run-49043577532`) contains Cargo.lock, benchmark output, and resource report.
- **Next decision:** Do not silently tune against held-out metrics or increase the cap. A new approved experiment should introduce a separate validation split and test regularization/optimizer schedules (or a stronger inductive bias) while preserving the untouched final held-out set.
