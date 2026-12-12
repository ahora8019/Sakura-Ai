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
