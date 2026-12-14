# Tokenizer benchmark protocol

Status: protocol defined; target-device measurements are pending.

## What is measured

Measure tokenizer training and inference separately. Do not combine them into one headline number.

- **Training:** wall-clock time to train the vocabulary from the frozen training split; peak resident memory; artifact size; vocabulary size.
- **Encoding:** UTF-8 input bytes/s, samples/s, and output tokens/s on the frozen held-out split.
- **Decoding:** input tokens/s and decoded UTF-8 bytes/s on the same held-out split.
- **Correctness:** exact round-trip count, errors, and deterministic artifact/vocabulary fingerprint.
- **Quality proxy:** token count and reduction against the byte-fallback baseline, reported by language/domain. This is not a semantic-quality metric.

## Reproducible run procedure

1. Use a release build and record the exact Git commit, Rust version, target triple, build flags, dependency lockfile checksum, tokenizer configuration, corpus manifest version, and train/held-out SHA-256 values.
2. Record device model/revision, CPU architecture and core count, OS/kernel, available RAM, storage type/free space, power mode, battery/charging state, and thermal state where available. Do not compare results across unlike environments as if controlled.
3. Run each operation in a fresh process to prevent previous high-water memory from contaminating the next measurement.
4. Perform one unreported warm-up, then at least seven measured process runs per operation. Report every run, median, minimum, and maximum; include p95 only when sample count makes it meaningful.
5. Use the same frozen input order and configuration for every run. Do not tune against the held-out test split.
6. Measure peak RSS from the process high-water mark (for Linux/Android, capture `VmHWM` from `/proc/self/status` before exit, or use a verified equivalent). Record whether the figure includes runtime/library overhead. Also report artifact and input sizes.
7. Preserve raw machine-readable output, command line, environment metadata, and checksums beside the summarized results.

## Target matrix

- **Linux baseline:** one declared x86_64 machine, release mode.
- **Android candidate:** the actual target handset and exact SoC/ABI/Android version, using the intended Termux or app runtime. A device family name alone is insufficient.
- **Windows secondary:** add only after a Windows build target and equivalent measurement method are available.

Do not substitute GitHub-hosted CI timing for target-device performance. CI remains useful for correctness and build regression checks.

## Acceptance and interpretation

A benchmark is repeatable only when the exact corpus, artifact/configuration, binary revision, and device metadata are retained and the run procedure is followed. Report variability; do not cherry-pick the fastest run.

No universal throughput or memory threshold is set until the Product Owner confirms the target hardware and workload. The first run establishes a baseline, not a pass/fail performance claim.

Tokenizer compression does not establish better language understanding, model quality, or end-to-end agent speed. The current synthetic fixture is suitable only for harness smoke tests.
