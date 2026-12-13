# HEART-007 — Compact recurrent GRU experiment

## Hypothesis
The modulo-6 task corpus is an ordered three-symbol sequence problem. A recurrent model may capture position-sensitive interactions more naturally than the flattened HEART-006 MLP.

## Architecture
- Process exactly three symbols in their original order.
- At each time step, input is a 9D concatenation: 3-way pattern one-hot + 6-way current-symbol one-hot.
- Single-layer GRU, hidden width 12.
- Standard update/reset/candidate gates; sigmoid gates and tanh candidate.
- Six-class linear output head from the final hidden state, stable softmax.
- Parameter count: 3 * (9*12 + 12*12 + 12) + (12*6 + 6) = 870.
- Deterministic seeded Xavier initialization; Adam optimizer; no external ML dependencies.

## Fair comparison protocol
- Reuse HEART-006's exact deterministic dataset generator and seed-42 390/96/162 split.
- Reuse six seeds [0, 1, 7, 42, 2026, u64::MAX].
- Validation-only early stopping: every 1,000 updates, patience 5, min_delta 1e-4.
- Report train/validation curves, mean validation CE/accuracy, per-pattern validation metrics, selected step and runtime.
- Compare against HEART-006's recorded train-only smoothed validation CE 1.82633664 and its 1,062-parameter MLP.
- Keep the held-out partition untouched during architecture and hyperparameter selection. Evaluate once for the predeclared representative seed 42 only after validation selection.

## Acceptance
- Unit tests cover parameter budget, deterministic initialization/training, normalized finite probabilities, invalid optimizer configs, and training-step accounting.
- Format, Clippy, tests, and six-seed evaluation must pass on hosted CI.
- Model quality is a separate gate: validation CE must beat the train-only baseline and held-out results must show credible generalization. CI green alone does not accept the model.

## Boundaries
This is an isolated experiment branch. Do not edit main, merge, open a PR, promote to production, change HEART-006/005, modify L0 restricted components, or claim mobile/GPU performance.
