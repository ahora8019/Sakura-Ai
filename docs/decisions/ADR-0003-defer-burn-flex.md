# ADR-0003: Defer Burn Flex as the production training backend

- **Status:** Proposed decision for HEART-003; production adoption is not approved.
- **Date:** 2026-12-13
- **Scope:** Isolated HEART-003 CPU backend qualification only.

## Context

HEART-003 compares the current hand-written pure-Rust linear forward/backward calculation with Burn 0.22.1 using the Flex CPU backend and autodiff. The fixed workload is a 4×4 linear operation with MSE and a weight gradient. Correctness is checked against an independent f64 reference.

## Evidence collected

GitHub Actions run #16 (ID `49030897734`), commit `4f9e88ba14e709f8b6b163f213c0db1c2b23299b`, ran on Ubuntu 26.04, x86_64, AMD EPYC 7763, Rust 1.100.1.

- Format, Clippy, and numerical correctness tests passed.
- The correctness suite verified loss and every gradient element against the reference.
- Release benchmark: 5 warm-up steps; 5 samples × 100 steps.
- Pure-Rust reference: 11 ns per step.
- Burn Flex: 12,775 ns per step.
- Burn Flex device initialization: 6,052 ns.
- Burn benchmark executable: 5,469,744 bytes.
- Whole-process peak RSS: 5,096 KiB.
- Dependency tree: 171 unique normal-dependency lines.
- The build-footprint step failed because it looked under the repository-root `target/` directory, while Cargo placed outputs under `experiments/heart-003/target/`. This is a workflow path defect, not a benchmark or correctness failure. The workflow path has been corrected; final HEART-003 acceptance remains pending a fresh successful branch-head run and artifact.

## Decision

**Defer Burn Flex for production and retain the current pure-Rust implementation for the next tiny-model milestone, provisionally.**

The observed Burn overhead is approximately 1,161× on this tiny 4×4 operation. This is strong evidence against adding Burn for this workload, but it is not evidence that Burn is slower for larger matrix/tensor workloads. The measured workload is too small to represent the future character-level model.

Do not add Burn to the production workspace based on this experiment. HEART-004 may proceed with a pure-Rust implementation only after HEART-003's corrected workflow records the full build footprint and passes all gates. Reconsider a tensor backend only if a representative, reproducible workload demonstrates a material end-to-end benefit that justifies its compile-time, binary-size, dependency, and runtime costs.

## Limitations

- One hosted Linux x86_64 CPU environment only.
- No ARM, Android, Redmi 13C, iOS, GPU, or SSD-as-VRAM measurements.
- The 4×4 operation is a correctness/overhead probe, not full training throughput.
- No inference, optimizer, batch-size scaling, or large-model performance claim is made.
