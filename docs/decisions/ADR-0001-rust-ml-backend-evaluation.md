# ADR-0001: Initial Rust ML backend evaluation strategy

- **Status:** Proposed (awaiting Product Owner approval and hardware validation)
- **Date:** 2026-12-12
- **Task:** SAKURA-RESEARCH-001

## Context

Sakura AI requires a Rust-first path to train project-owned neural weights from random initialization, with a CPU baseline and optional acceleration across hardware. The first prototype must be small, reproducible, and runnable on a confirmed target device. Framework selection must account for training APIs, backend coverage, native dependencies, portability, and measured behavior.

## Decision (provisional)

1. Evaluate **Burn 0.22.x + Flex CPU** first for the initial training prototype.
2. Keep **Candle 0.11.x** as the principal alternative, especially if its language-model ecosystem or API proves more suitable.
3. Treat **tch-rs** as a conditional interoperability option, not the default foundation, because it requires LibTorch and native dependency management.
4. Use a Sakura-generated toy corpus for the first pipeline proof; defer external training corpora until their licenses and provenance are reviewed.
5. Do not add MoE, dynamic neural routing, or runtime weight offloading to the first neural experiment.

## Rationale

Burn documents training, autodiff, optimizers, model storage, and multiple CPU/GPU backends, including a pure-Rust Flex CPU backend. Candle documents optimized CPU execution, CUDA, WASM, training support, and a broad LLM model ecosystem. tch-rs exposes PyTorch through LibTorch but adds native runtime/build dependencies. These facts justify the shortlist but do not prove performance on Sakura's target hardware.

## Consequences

- The first prototype can be designed around a CPU-only baseline.
- The final backend remains undecided until compile tests and measurements on the actual target device.
- Framework-specific types should remain behind a small internal boundary.
- Benchmark evidence must include peak RAM, throughput, latency, build/runtime details, and learning metrics.
- External dataset use requires a separate provenance and license record.

## Revisit triggers

- Burn fails to compile or execute required operations on the target OS/architecture.
- Candle provides materially better measured results or simpler correct training for the same experiment.
- A required operator or interoperability need makes LibTorch worth its deployment cost.
- Hardware inventory changes the backend constraints.

## References

- https://burn.dev/docs/burn/
- https://docs.rs/burn/latest/burn/
- https://huggingface.co/candle/
- https://docs.rs/tch/latest/tch/