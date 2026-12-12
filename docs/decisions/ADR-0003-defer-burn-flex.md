# ADR-0003: Defer Burn Flex as the production training backend

- **Status:** Accepted for the HEART-004 prototype decision; Burn production adoption is not approved.
- **Date:** 2026-12-13
- **Scope:** Isolated HEART-003 CPU backend qualification only.

## Context

HEART-003 compares the current hand-written pure-Rust linear forward/backward calculation with Burn 0.22.1 using the Flex CPU backend and autodiff. The fixed workload is a 4×4 linear operation with MSE and a weight gradient. Correctness is checked against an independent f64 reference.

## Evidence collected

The final corrected GitHub Actions run #18 (ID `49032387566`), commit `3566cb920a4df9502e691d284dc893609033bf76`, ran on Linux x86_64 / Intel Xeon Platinum 8573C. It passed every HEART-003 workflow step, including the build-footprint collection and artifact upload. A separate workspace CI run #552 (ID `49032387619`) also passed format, Clippy, and all workspace tests.

- Format, Clippy, and numerical correctness tests passed.
- The correctness suite verified loss and every gradient element against the reference.
- Release benchmark: 5 warm-up steps; 5 samples × 100 steps.
- Final run #18 pure-Rust reference: 11 ns per step.
- Final run #18 Burn Flex: 11,715 ns per step.
- Burn Flex device initialization: 5,353 ns.
- Burn benchmark executable: 5,469,744 bytes.
- Whole-process peak RSS: 5,060 KiB.
- Dependency tree: 171 unique normal-dependency lines.
- Release directory footprint: 484,829,143 bytes (includes build outputs and intermediates; not equivalent to shipped binary size).
- The build-footprint step and artifact upload both passed. The artifact includes Cargo.lock, raw benchmark results, dependency tree, and non-empty build-footprint report.

Earlier runs #16 and #17 also passed numerical correctness and benchmark execution but exposed build-footprint collection path issues. Run #18 corrected and closed those issues.

## Decision

**Defer Burn Flex for production and retain the current pure-Rust implementation for the next tiny-model milestone, provisionally.**

The observed Burn overhead is approximately 1,161× on this tiny 4×4 operation. This is strong evidence against adding Burn for this workload, but it is not evidence that Burn is slower for larger matrix/tensor workloads. The measured workload is too small to represent the future character-level model.

Do not add Burn to the production workspace based on this experiment. HEART-003 is complete. HEART-004 may proceed with a pure-Rust prototype as the default experimental path; this is not a permanent backend lock-in. Reconsider a tensor backend only if a representative, reproducible workload demonstrates a material end-to-end benefit that justifies its compile-time, binary-size, dependency, and runtime costs.

## Limitations

- One hosted Linux x86_64 CPU environment only.
- No ARM, Android, Redmi 13C, iOS, GPU, or SSD-as-VRAM measurements.
- The 4×4 operation is a correctness/overhead probe, not full training throughput.
- No inference, optimizer, batch-size scaling, or large-model performance claim is made.
