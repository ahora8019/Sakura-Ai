# HEART-005 early-stopping experiment

- **Status:** Implemented on an isolated branch; CI execution and benchmark evidence pending.
- **Branch:** `experiments/heart-005-early-stopping`.
- **Parent:** `experiments/heart-005-validation-wd`.
- **Approval:** Product Owner approved proceeding with early stopping and calibration work on 2026-12-13.
- **Isolation:** Prior HEART-005 milestone, Adam/Tanh, validation/weight-decay branches, and main are unchanged.

## Experimental question

Does retaining the best validation checkpoint and stopping after validation loss plateaus improve held-out performance compared with continuing to 100,000 optimizer steps?

## Fixed protocol

- Reuse the same deterministic 648-example synthetic dataset and exact train/validation/held-out partition from the validation/weight-decay experiment: 390 train, 96 validation, 162 final test, stratified by pattern.
- Preserve the 21→48→6 Tanh MLP, Adam configuration, learning rate, and batch size.
- Fix weight decay at `1e-3`, selected by the prior six-seed validation sweep. Do not repeat the weight-decay sweep.
- Use seeds `0, 1, 7, 42, 2026, u64::MAX`.
- Evaluate validation every 1,000 optimizer steps; maximum remains 100,000.
- Early-stopping policy: patience 5 validation evaluations; minimum meaningful CE improvement (`min_delta`) 0.0001.
- Snapshot the model whenever validation CE improves by more than `min_delta`. Stop after five consecutive non-improving evaluations and retain the best snapshot, not the last model.
- Report best step, actual stopping step, best validation CE/accuracy for every seed and aggregate mean metrics.
- Seed 42 is the predeclared representative model. Evaluate the untouched final test partition once, after all early-stopping decisions, for seed 42 only.

## Implementation and tests

- Added generic `EarlyStopping<T: Clone>` state tracker. It validates policy configuration, finite validation loss, positive strictly increasing steps, and retains the best cloned snapshot.
- Tests cover best-snapshot retention, patience behavior, min-delta semantics, invalid configuration/metrics, and non-monotonic steps.
- New release example: `experiments/heart-005/examples/early_stopping.rs`.
- The experiment workflow runs the existing regression suite, the prior validation/WD sweep, and this new early-stopping sweep; it archives both result logs.

## Calibration boundary

This phase does not fit temperature scaling or tune a calibration parameter against the final test. Once the selected checkpoint is established, calibration diagnostics and temperature scaling should be a separate follow-up using a dedicated calibration partition carved from validation. This avoids reusing the same validation examples both to choose the stopping point and fit the calibration temperature. The existing final test remains untouched for one final unbiased evaluation.

## Non-goals

No Transformer/RNN architecture change, width sweep, external/private data, production integration, `main` edits, PR, merge, GPU/mobile qualification, or L0 changes. This synthetic task remains a small compositional learning probe, not natural-language reasoning evidence.
