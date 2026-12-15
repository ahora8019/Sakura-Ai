# HEART-011 — Repeatable Performance Benchmark

## Objective

Measure the current decoder's inference and training cost over multiple sequence lengths and mini-batch sizes. This is a within-model performance baseline, not a model-quality evaluation.

## Inference protocol

- Model: default HEART-011 one-block decoder, 70,080 parameters.
- Seed: fixed at 0x53414B555241.
- Context lengths: 16, 32, and 64 byte tokens.
- Warm-up: 8 forward passes per length.
- Trials: 7 timed trials per length.
- Work per trial: 64 forward requests.
- Metrics: median/minimum/maximum trial duration, requests/second, and input byte tokens/second.
- A checksum is emitted to keep outputs observable and make accidental workload changes easier to detect.

## Training protocol

- Same model configuration and fixed seed for every trial.
- Sequence lengths: 16, 32, and 64 byte tokens.
- Mini-batch sizes: 1 and 8 sequences.
- Warm-up: one update before each timed trial.
- Trials: 5 independent trials per length/batch-size pair.
- Work per trial: 4 token-weighted AdamW updates.
- Model/trainer construction and warm-up are excluded from the timed interval.
- Metrics: median/minimum/maximum trial duration, updates/second, examples/second, and predicted target bytes/second.

Every training trial starts from the same seeded model and uses the same batch contents for its configuration. The measurements capture steady-state update cost after one warm-up update; they do not measure cold-start initialization or long-run thermal behavior.

## Report and CI

The HEART-011 workflow runs the release benchmark on model-branch pushes and pull requests as well as the existing HEART-007 experiment branch. It uploads heart011-benchmark.txt as a build artifact.

The report includes OS and architecture identifiers, but hosted runners do not establish a stable physical CPU model or target-device thermal behavior. Compare only runs with the same runner image, toolchain, benchmark revision, and configuration. Use repeated runs across multiple runner allocations before treating small differences as meaningful.

## Comparison boundary

HEART-011 predicts one of 256 byte tokens at each sequence position. HEART-010/GRU-24 currently classifies algorithmic task examples into 8 classes. Their loss functions, output dimensions, and task definitions differ. Raw speed or accuracy ratios between those workloads would not be an apples-to-apples model comparison.

A future GRU comparison requires both systems to implement the same task, target vocabulary, sequence inputs, data splits, and evaluation contract. Until then, this benchmark establishes a HEART-011-only performance baseline.
