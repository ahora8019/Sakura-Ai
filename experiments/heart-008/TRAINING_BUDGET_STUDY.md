# HEART-008 — Extended Training-Budget Diagnostic (preregistered)

**Status:** Protocol frozen before execution. Diagnostic only; it cannot promote HEART-008 or authorize final-test access.

## Motivation

The accepted 18-run validation study used a 30,000-update cap. Most selected checkpoints were near 28,000–30,000 updates, and convergence was not established. The remaining acceptance failure is split-specific: split 77's AlternatingChecksum8 mean is 33.93%, below the predeclared 35% floor. Before changing architecture or optimizer settings, test whether the current candidate is simply under-trained.

## Frozen protocol

- Benchmark/generator: unchanged `heart008-v1`; use `generate_disjoint_partitions([13, 77, 2027])`.
- Model: unchanged GRU-24 + fixed timestep-parity feature (2,574 parameters).
- Initialization seeds: `[0, 1, 7, 42, 2026, u64::MAX]`.
- Data split seeds: `[13, 77, 2027]`; train/validation sequences remain globally disjoint.
- Batch-order stream: one fixed stream per split, shared by all six initialization seeds, using the existing split-derived seed rule.
- Optimizer: Adam, learning rate `0.003`, decoupled weight decay `0.01`, global gradient clipping as currently implemented.
- Maximum updates: `45,000`; validation evaluation every `500` updates.
- No architecture, feature, optimizer, data, or threshold tuning during this diagnostic.
- Train each of the 18 split/initialization combinations once to the full 45,000-update cap. Do not early-stop this diagnostic; otherwise the extended budget would not be tested consistently.
- Preserve the best validation-CE checkpoint at or before update 30,000 and the best checkpoint over the full 45,000 updates. Report both checkpoints' CE and accuracy, selected update count, and per-task/per-length metrics.
- Report per-split and per-initialization task means for both checkpoint selections; the executable emits these as `split_task_summary` and `init_task_summary` records.
- The `final_test` field must never be read. Every report line must explicitly state `final_test_accessed=false`.

## Interpretation and decision rules

This is a training-budget diagnostic, not a new acceptance gate and not independent-domain generalization evidence.

1. If the extended checkpoint improves validation CE but not the failing split/task accuracy, conclude that longer training alone does not resolve the acceptance failure.
2. If the split/task accuracy improves, retain the result as validation evidence only; do not promote the candidate based on this study.
3. If any existing 35% split/task or initialization/task gate still fails, HEART-008 remains **NOT ACCEPTED / NOT PROMOTED**.
4. Do not lower or redefine the existing acceptance thresholds after observing results.
5. Keep the final-test partition untouched. A separate preregistration and owner decision are required before any final-test evaluation.

## Expected execution

Run as a dedicated example from `experiments/heart-008` and retain the full machine-readable run matrix as a CI artifact. Hosted-CI timing is not a mobile, ARM, GPU, or local-device benchmark.
