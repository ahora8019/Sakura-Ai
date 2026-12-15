# HEART-005 Temperature Scaling and Calibration Experiment

## Question
Can a single positive scalar temperature, fitted only on a dedicated calibration partition, improve probabilistic calibration of the early-stopped synthetic model without changing its class predictions?

## Isolation and data protocol
- Branch: `experiments/heart-005-calibration`, based on `experiments/heart-005-early-stopping`.
- Preserve the prior branches and `main`.
- Keep the existing 390 training / 96 validation / 162 final-test split.
- Deterministically divide validation by pattern into 48 early-stopping-selection examples (16 per pattern) and 48 calibration examples (16 per pattern).
- Early stopping may read only the selection partition. Temperature fitting may read only the calibration partition.
- Final held-out test is evaluated once for the predeclared seed 42, after fitting temperature. Never use test for checkpoint or temperature selection.

## Fixed model/training protocol
- Same 21→48→6 Tanh MLP, Adam, learning rate 0.01, weight decay 1e-3, batch size 16.
- Seeds: 0, 1, 7, 42, 2026, u64::MAX.
- Evaluate selection validation every 1,000 steps; max 100,000; patience 5; min_delta 1e-4.
- Report all six selected validation checkpoints. Fit temperature for each selected model on calibration rows; seed 42 is the only one receiving final test evaluation.

## Temperature scaling and diagnostics
- Fit one scalar T in [0.05, 20.0] by deterministic golden-section minimization of calibration negative log-likelihood over log(T).
- Apply softmax(logits/T), preserving argmax for positive T.
- Report pre/post calibration NLL, multiclass Brier score, 10-bin expected calibration error (ECE), and accuracy.
- Accuracy must be identical before and after scaling. Do not claim calibration improved merely because NLL falls; inspect Brier/ECE too.

## Acceptance
- Partition sizes and per-pattern stratification exact; selection/calibration/test sets pairwise disjoint.
- Temperature finite and bounded; deterministic repeated fit.
- Post-fit calibration NLL no worse than pre-fit within numerical tolerance.
- Positive temperature preserves predictions and accuracy.
- Numerical stability for softmax and NLL.
- Full format, Clippy, tests, release sweep, and artifact inspection.

## Boundaries
No production promotion, main edits, PR, merge, external data, GPU/mobile qualification, or L0 changes.
