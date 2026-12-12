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

**Confirmed baseline device (Product Owner report, 2026-12-12):** Xiaomi Redmi 13C 4G with 8 GB RAM is the intended first mobile test target. Xiaomi lists the 4G model with MediaTek Helio G85 (2× Cortex-A75 up to 2.0 GHz + 6× Cortex-A55 up to 1.8 GHz), Mali-G52 MC2 GPU, LPDDR4X RAM, and eMMC 5.1 storage. Exact Android version, Termux installation, ABI, process-available RAM, and free storage on the user's device have not yet been measured. No desktop/laptop, discrete GPU, VRAM capacity, or dedicated training server is confirmed.

Treat Redmi 13C 8 GB as the nominated test device, not yet as a validated training machine. Before building, measure its exact variant/SoC, OS, ABI, RAM available to the process, free storage, and build environment. Do not assume that Termux implies access to a particular GPU API. In particular, Apple's Metal backend is not available to a Linux/Android Termux process; Candle's own installation guide states its Metal feature is exclusive to macOS.

**Safe current baseline:** design the first experiment to be CPU-only and small enough to validate with a short run. Burn Flex is the preferred first build candidate because it is documented as a pure-Rust CPU backend. Treat the Mali-G52 as a hardware fact, not an available ML accelerator: no compatible Burn GPU path has been established for this Android/Termux target. Whether the current Termux device can compile and run the selected Burn version remains unverified. No phone-specific performance claim is made.

Required inventory before a hardware-specific decision:
- Exact device model and SoC/CPU
- OS, version, and ABI/architecture
- Runtime environment (native Linux, Android/Termux, iOS, Windows/WSL, or remote)
- RAM available to the process under normal load
- Free storage and filesystem constraints
- GPU/accelerator model, driver, and supported API (if any)
- Rust/Cargo versions and whether native build tools are available
- Battery/thermal constraints for sustained CPU workloads

## 6. First-run compute and storage envelope

These are **planning calculations, not benchmark results**. They estimate the persistent FP32 training-state floor for ordinary Adam: parameters + gradients + first moment + second moment, approximately 16 bytes per parameter. They exclude activations, temporary tensors, allocator fragmentation, framework/runtime overhead, data-loader buffers, and OS memory. Real peak RAM will be higher and must be measured.

| Parameter count | FP32 Adam state floor | FP32 weights-only checkpoint |
|---:|---:|---:|
| 100,000 | ~1.6 MB | ~0.4 MB |
| 500,000 | ~8 MB | ~2 MB |
| 1,000,000 | ~16 MB | ~4 MB |
| 5,000,000 | ~80 MB | ~20 MB |
| 10,000,000 | ~160 MB | ~40 MB |

**Recommended first-run envelope:** 100k–1M parameters, sequence length 64–128, batch size 1–4, and a small generated corpus. Begin at the bottom of the range. Record actual peak RSS, step time, examples/tokens per second, temperature/throttling where available, and checkpoint size. If the first target cannot sustain this, reduce model width/sequence length or run the experiment on a confirmed remote machine; do not silently expand the hardware requirement.

The first experiment is intended to prove the training loop, not to train a useful assistant. A successful loss curve on a tiny generated corpus does not imply general language competence. No wall-clock estimate is defensible until the exact target and measured throughput are known.

Storage planning:
- Keep the initial generated corpus small (target 1–10 MB) and version its generator/seed.
- A 1M-parameter FP32 weights-only checkpoint is approximately 4 MB before metadata; keep only a small number of named checkpoints during the first test.
- Cargo build artifacts can exceed model/checkpoint size by a wide margin; measure actual target-device disk use before repeated builds.
- Do not download a large public corpus for the first training-loop proof.

## 7. Dataset and rights gate

For SAKURA-NN-001, use a deterministic, Sakura-generated toy corpus. This makes the first training-loop test independent of third-party copyright and dataset-hosting terms. It is a pipeline fixture, not a suitable final language-model corpus.

For later language experiments, treat each source item as a separate rights record. Project Gutenberg explains that most of its works are public domain in the United States, but some entries are distributed with permission and do not automatically grant downstream redistribution rights; its terms also warn that copyright status can differ outside the United States. Therefore, only consider individually checked items whose embedded rights notice and intended use have been reviewed. Do not assume that a free download, a dataset card, or a platform-level license label clears every underlying source.

Candidate policy:
- **First experiment:** generated synthetic text only.
- **Later English corpus:** individually reviewed public-domain items or a clearly licensed small corpus, with source-level attribution and provenance.
- **Multilingual Persian/Japanese corpus:** defer selection until source-level license, language quality, and rights are checked; do not fill the gap with scraped or unlicensed web text.
- Preserve source URL, item identifier, revision/hash, retrieval date, declared license, license text or archived reference, attribution, transformations, and exclusions.

## 8. Risks and open questions

| Risk / question | Why it matters | Required evidence |
|---|---|---|
| Android/Termux runtime details are incomplete | Android version, ABI, process memory, and available storage affect compilation and runtime | Capture device diagnostics and confirm Termux/Rust toolchain |
| Burn Flex on the active Termux target | Pure Rust does not guarantee every target toolchain/build works | Compile + tensor/autodiff smoke test on exact device |
| Candle operator/training fit | API support may differ from Sakura's intended architecture | Same tiny training task in a controlled comparison |
| Sustained mobile CPU load | Thermal throttling and battery limits can dominate | Short controlled benchmark with thermal observations |
| Dataset rights | Training and redistribution terms differ by item and jurisdiction | Source-level license review and provenance record |
| Compute budget | Training feasibility depends on dimensions, sequence length, batch size, backend, and throughput | Benchmark on the target machine |
| Long-term backend lock-in | Framework-specific types can leak into Core | Narrow internal adapter and documented ADR |

## 9. Provisional recommendation

- **Primary experiment candidate:** Burn 0.22.x with Flex CPU.
- **Alternative:** Candle 0.11.x if Burn has a target-specific blocker or Candle demonstrates materially better results for the same task.
- **Conditional fallback:** tch-rs only when PyTorch interoperability justifies LibTorch's native dependency cost.
- **Initial data:** Sakura-generated toy corpus; no external training dataset is needed for SAKURA-NN-001.
- **Initial scale:** start at 100k–1M parameters with short sequences and batch 1; reduce further if the target is thermally or memory constrained.
- **Architecture:** no MoE, dynamic routing, or complex offloading in the first neural experiment. First establish a correct, measurable dense baseline.
- **Decision status:** Burn remains a provisional first candidate, not a production backend selection. Hardware validation is still a hard gate.

## Sources

1. Burn 0.22 documentation — https://burn.dev/docs/burn/
2. Burn crate documentation and backend matrix — https://docs.rs/burn/latest/burn/
3. Candle official repository — https://github.com/huggingface/candle
4. Candle installation guide (Metal is macOS-only) — https://github.com/huggingface/candle/blob/main/candle-book/src/guide/installation.md
5. Project Gutenberg terms of use — https://www.gutenberg.org/policy/terms_of_use
6. Project Gutenberg license — https://www.gutenberg.org/policy/license

---
**Verification note:** This document records documentation research and first-order memory calculations only. No code, build, benchmark, dataset download, or training run was executed.
