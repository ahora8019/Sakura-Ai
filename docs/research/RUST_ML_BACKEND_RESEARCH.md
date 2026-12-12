# SAKURA-RESEARCH-001 — Rust ML Backend Feasibility

- **Status:** Partial research complete; hardware-specific validation is blocked pending a confirmed target device.
- **Research date:** 2026-12-12
- **Scope:** Rust-native training/inference frameworks, portable CPU/GPU backends, first from-scratch experiment, and dataset provenance.

## Executive summary

**Provisional direction: evaluate Burn first for the initial training prototype; keep Candle as the principal alternative and possible inference/model-ecosystem companion. Do not lock the production backend yet.**

Burn currently exposes a broad backend set (Flex CPU, CubeCL CPU, WGPU, Vulkan, WebGPU, Metal, CUDA and ROCm), autodiff, optimizers, data utilities, training support, and model storage. Its Flex backend is documented as pure Rust and supports CPU/no_std/WASM targets. This makes it a strong fit for a Rust-first, CPU-baseline experiment, subject to actual compile and benchmark results.

Candle is a minimalist Rust ML framework with an optimized CPU backend, optional MKL/Accelerate support, CUDA, and WASM. It has a useful language-model ecosystem and model implementations. Its documented GPU options are not as broad as Burn's current backend matrix, so it is a strong alternative when model/inference ergonomics or its existing LLM ecosystem matter more than backend breadth.

tch-rs provides Rust bindings to the PyTorch C++ API. It offers access to the PyTorch ecosystem, but requires a matching LibTorch installation or download and a native C++ toolchain. That dependency and deployment footprint make it a weaker default for Sakura's portable Rust-first foundation.

This is a research-based shortlist, **not a performance verdict**. No benchmark or build was run as part of this documentation task.

## 1. Framework comparison

| Criterion | Burn | Candle | tch-rs |
|---|---|---|---|
| Main design | Rust deep-learning framework | Minimalist Rust ML framework | Rust bindings to LibTorch |
| Training primitives | Modules, autodiff, optimizers, training APIs | Model training supported; minimalist style | PyTorch training API surface through LibTorch |
| CPU | Flex pure-Rust CPU; CubeCL CPU | Optimized CPU; optional MKL/Accelerate | LibTorch CPU |
| GPU/platform options documented | CUDA, ROCm, WGPU, Vulkan, WebGPU, Metal | CUDA; WASM; CPU acceleration options | Depends on LibTorch build; CUDA documented |
| Portability strategy | Backend abstraction; same model code across backends | Backend/features chosen for target | Native LibTorch distribution and ABI/runtime requirements |
| Main risk | Backend maturity and operator/performance variance; compile-time feature selection | Less breadth in documented native GPU backends; validate required ops | Heavy native dependency, version coupling, packaging |
| Sakura fit | **Best first candidate to validate** | Strong alternative, especially for LLM/inference work | Specialist fallback if PyTorch interoperability becomes essential |

### Burn

Official documentation for Burn 0.22.x describes tensor operations, automatic differentiation, neural-network modules, optimizers, training, and model storage. Its backend matrix includes CUDA, ROCm, WGPU, Vulkan, WebGPU, Metal, CubeCL CPU and Flex. Flex is described as a pure-Rust CPU backend, including std/no_std/WASM use. Backend selection is feature-based; the crate does not enable an execution backend by default. Current docs mark older NdArray and LibTorch backends as deprecated; Sakura should not begin on those paths.

**Assessment:** Best initial candidate for a small model trained from random initialization in a Rust-only prototype. Start with Flex CPU for the portable baseline. Add WGPU/Vulkan/CUDA/Metal only after a target-device build proves it works. Do not assume all operators or devices have equal performance.

### Candle

Hugging Face's official documentation describes Candle as a minimalist Rust ML framework. It documents an optimized CPU backend, optional MKL for x86 and Accelerate for macOS, CUDA, and WASM. Its docs include model training support and implementations for multiple language-model families.

**Assessment:** Keep it as a serious alternative. It may be preferable if the first deliverable shifts toward running existing model architectures or if its API makes the intended custom training loop materially simpler. Verify exact operators, optimizer support, target architecture, and memory behavior before choosing it.

### tch-rs

tch-rs wraps the PyTorch C++ API. Its documented setup requires a compatible LibTorch installation, either system-wide, manually configured, downloaded, or exposed through a Python PyTorch installation. The build and runtime therefore depend on native libraries and version compatibility.

**Assessment:** Useful if Sakura later needs PyTorch interoperability or a mature operator not available elsewhere. Not the default foundation for a portable, low-dependency Rust-first project.

## 2. Recommended decision process

1. Prototype the same tiny model and training task in Burn; evaluate Candle if Burn encounters a concrete blocker.
2. Start with Burn Flex CPU; prove deterministic training and checkpoint round-trip.
3. Record compile time, binary size, peak RAM, examples/second, step time, loss curve, and reproducibility.
4. Add one accelerator backend only after the exact target hardware and driver/API are known.
5. Keep the neural-backend interface narrow and avoid exposing framework-specific types across Sakura Core.

Do not build a generic multi-backend abstraction before a real second backend exists. The first experiment should use the framework directly behind a small internal adapter, with measured reasons for any abstraction.

## 3. First from-scratch experiment

**Experiment ID:** SAKURA-NN-001

**Purpose:** Verify that Sakura can initialize, train, evaluate, save, and reload its own small neural network from random weights. This is not yet a useful assistant or an LLM.

Proposed first task:
- Character-level next-token prediction on a small, generated toy corpus.
- A tiny decoder-style sequence model or, if the framework/API makes that too costly for the first proof, a smaller recurrent/MLP baseline with a documented reason.
- Random initialization; no pretrained weights.
- Fixed seed and deterministic data split.
- Train/validation separation; report training and validation loss.
- Save checkpoint, reload it, and verify inference consistency within a defined numeric tolerance.
- Include a negative/control baseline (e.g. untrained model or shuffled targets) so the test demonstrates learning rather than merely successful execution.

Initial success criteria:
- Builds and runs on the confirmed baseline machine.
- Loss decreases on training data and improves over the untrained/control baseline on held-out data.
- Checkpoint round-trip works.
- Peak memory, runtime, configuration, seed, compiler/framework versions, and hardware are recorded.
- Results can be reproduced using a documented command.

**Important:** A toy corpus proves the training pipeline only. It does not establish language competence, general reasoning, or readiness for a production LLM.

## 4. Dataset and licensing findings

For the first pipeline test, prefer a tiny corpus generated by Sakura's own deterministic test-data generator. This avoids importing third-party text licensing into a test whose purpose is to validate the training loop.

### TinyStories — hold pending license review

The canonical Hugging Face dataset card declares CDLA-Sharing-1.0. A third-party catalog describes different terms, so the metadata is not sufficiently consistent to treat this as cleared for Sakura use. Do not download it into a production training corpus until the canonical license text, attribution/share-alike obligations, and intended use are reviewed and recorded.

### FineWeb-Edu — not suitable for the first local experiment

The dataset card declares ODC-By and describes a corpus at trillion-token scale derived from web pages. Its use is also subject to Common Crawl terms. It is a large-scale research candidate, not a practical first dataset for constrained hardware. Any subset would need provenance, source/license handling, filtering, and deduplication.

### Common Pile — possible research candidate, not a first-run dependency

The Common Pile paper describes a large curated corpus of public-domain and openly licensed sources and discusses residual curation/licensing caveats. Its scale is far beyond the initial experiment. If considered later, use a small traceable subset and preserve per-source provenance and license metadata.

Dataset policy:
- Store source URL, revision/hash, retrieval date, declared license, license text, source attribution, transformations, and exclusions.
- A dataset-hosting platform's license tag is evidence, not a substitute for reviewing the underlying terms and source rights.
- Do not assume publicly accessible means free for model training or redistribution.

## 5. Hardware and feasibility gate

**User-reported candidate device (not currently available for hands-on validation): Xiaomi Redmi 13C, 8 GB RAM.** This is a planning target only. Exact variant (4G/5G), chipset, Android version, available RAM under load, free storage, and Termux/compiler environment remain unverified. Do not infer accelerator support or commit to a backend based on the marketing model name alone.

When the device is available, collect the exact system inventory before attempting a framework build. A practical first target is an ARM64 CPU-only smoke test; GPU acceleration is out of scope until the exact SoC, driver/API, and framework backend are verified.

A hardware-specific recommendation cannot be finalized until the actual machine for the first run is confirmed.

Inventory required:
- OS and version
- CPU model and architecture
- RAM available to the process
- GPU/accelerator model and available memory, if any
- Driver/API versions (CUDA, ROCm, Vulkan, Metal, or other applicable backend)
- Free disk space
- Whether the environment is native Linux, Windows, WSL, Android/Termux, or remote

Until then:
- CPU-only is the reference baseline.
- Do not promise GPU acceleration on an unspecified device.
- Do not make a training-time estimate without model dimensions, sequence length, batch size, backend, and measured throughput.
- Do not use a phone as a presumed training target; first check whether the intended Rust backend compiles and runs on the exact OS/ABI.

## 6. Risks and open questions

| Risk / question | Why it matters | Required evidence |
|---|---|---|
| Burn backend maturity on target device | Feature availability does not guarantee performant kernels | Compile + operator smoke tests on actual hardware |
| Candle operator/training fit | API support may differ from Sakura's intended architecture | Minimal training prototype |
| Android/Termux compatibility | Native dependencies and graphics APIs can block builds | Exact ABI/OS build test |
| Dataset rights | Training and redistribution terms differ | Canonical license review and provenance record |
| Compute budget | Training feasibility depends on dimensions and throughput | Benchmark on the target machine |
| Long-term backend lock-in | Framework-specific types can leak into Core | Narrow internal adapter and documented ADR |

## 7. Provisional recommendation

- **Primary experiment candidate:** Burn 0.22.x with Flex CPU.
- **Alternative:** Candle 0.11.x if Burn has a target-specific blocker or Candle demonstrates materially better results for the chosen model.
- **Conditional fallback:** tch-rs only when PyTorch interoperability justifies LibTorch's native dependency cost.
- **Initial data:** Sakura-generated toy corpus; no external training dataset required for SAKURA-NN-001.
- **Architecture:** no MoE, dynamic routing, or complex offloading in the first prototype. First establish a correct, measurable dense baseline.

## Sources

1. Burn documentation — https://burn.dev/docs/burn/
2. Burn crate documentation — https://docs.rs/burn/latest/burn/
3. Candle documentation — https://huggingface.github.io/candle/
4. Candle installation and CUDA requirements — https://huggingface.github.io/candle/guide/installation.html
5. tch-rs documentation — https://docs.rs/tch/latest/tch/
6. TinyStories canonical dataset card — https://huggingface.co/datasets/roneneldan/TinyStories
7. FineWeb-Edu dataset card — https://huggingface.co/datasets/HuggingFaceFW/fineweb-edu
8. FineWeb-Edu research-computing documentation — https://hyak.uw.edu/docs/resources/data-commons/fineweb_edu/
9. The Common Pile v0.1 paper — https://papers.neurips.cc/paper_files/paper/2025/file/52acc050138d6f40dad6f12f91a4ce22-Paper-Datasets_and_Benchmarks_Track.pdf

---
**Verification note:** This document records documentation research only. No code, build, benchmark, dataset download, or training run was executed.