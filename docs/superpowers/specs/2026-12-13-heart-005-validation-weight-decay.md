# HEART-005 validation and weight-decay experiment

- **Status:** Implemented on an isolated follow-up branch; CI and runtime results pending.
- **Branch:** experiments/heart-005-validation-wd.
- **Parent:** experiments/heart-005-adam-tanh.
- **Approval:** Product Owner explicitly approved a separate validation/regularization experiment on 2026-12-13.
- **Baseline branches:** milestones/heart-005 and experiments/heart-005-adam-tanh are not modified by this branch.

## Data protocol

- Generate the same 648 deterministic synthetic examples and stratify independently by the three rule families.
- Preserve the original 25% final test partition: 54 examples per pattern, 162 total.
- Split only the remaining 75% training partition into approximately 80% train / 20% validation: 130 train and 32 validation examples per pattern (390 / 96 total; 80.25% / 19.75% due to integer stratification).
- Train batches read only train; validation metrics read only train and validation; the final test partition is evaluated only once, after selecting weight decay.
- The train-only smoothed baseline is scored on validation, never on final test. Acceptance tests explicitly mutate final-test targets and verify baseline metrics do not change.

## Training protocol

- Preserve the existing 21→48→6 Tanh MLP, Adam beta1=0.9, beta2=0.999, epsilon=1e-8, learning rate 0.01, batch size 16, and 100,000-step cap.
- Sweep decoupled weight decay values: 0.0, 1e-5, 1e-4, 1e-3.
- Apply decay to input/output weight matrices only, not biases.
- Run all six fixed initialization seeds (0, 1, 7, 42, 2026, u64::MAX) for every candidate. Select the candidate with the lowest mean final validation cross-entropy across the six seeds; mean validation accuracy is reported as a secondary metric.
- Retain the seed-42 model for the selected candidate as the representative final model. Evaluate its untouched test partition once after candidate selection.
- Emit train/validation cross-entropy and validation accuracy every 5,000 optimizer steps for every candidate/seed.

## Checkpoint contract

- Checkpoint schema v3 persists the configured weight decay alongside training cursor, model parameters, and Adam first/second moments.
- Loading validates weight decay is finite and non-negative.
- A resumed run cannot silently change its weight-decay configuration.
- Tests verify checkpoint reload and resumed-training parity with nonzero weight decay.

## Acceptance and caveats

- Verify deterministic 80/20 split, per-pattern stratification, pairwise disjointness, completeness, and no validation/test leakage into training batches.
- Verify validation metrics use only the validation partition and train-only baseline scoring uses validation labels only.
- Verify invalid weight decay is rejected before mutation, the hard step budget remains enforced, and Adam state survives checkpoint/resume.
- This is a hyperparameter-selection experiment, not evidence of Grokking or natural-language capability.
- The final test result is reported for the selected weight decay and representative seed only. It must not be used to revise the candidate ranking.
- No production integration, main-branch edits, PR, merge, external data, GPU/mobile claims, or changes to L0.
