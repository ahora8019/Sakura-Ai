# Sakura AI — Next Three Heart Milestones

**Planning branch:** `planning/heart-next-three`  
**Base:** `milestones/heart-001` at `4a7ea831e156e4e584fda6436cd2315e77dfd560`  
**Status:** Product Owner approved all three milestones as one roadmap on 2026-12-13. Implementation remains sequential: HEART-002 → HEART-003 → HEART-004; each gate must pass before the next starts.

## Product objective

Move from the Heart-001 linear training proof toward a genuinely useful, locally executable language-model prototype, while preserving deterministic tests, bounded resource use, reproducible checkpoints, and honest evaluation. “Larger model” means a model with a more capable architecture and measurable resource requirements; it does not imply training a production-scale LLM from scratch.

## HEART-002 — Linear model checkpoint persistence

**Goal:** Save and reload the exact Heart-001 linear model state.

**Scope**
- Persist only the existing model's weights, bias, and the minimal version/shape metadata required to validate them.
- Define a versioned, deterministic checkpoint format with explicit validation and bounded file-size handling.
- Reject truncated, malformed, incompatible-version, wrong-shape, non-finite, or otherwise invalid checkpoint data without partially mutating a live model.
- Prove save → load → predict parity, and continue-training parity against an uninterrupted reference run.
- Keep the fixed seed and existing Heart-001 behavior reproducible.

**Acceptance gates**
1. Round-trip preserves every parameter exactly (or with a documented exact encoding).
2. Loaded model returns identical prediction and loss for the same fixed input.
3. Resumed training matches the uninterrupted reference result for the same subsequent steps.
4. Corrupt and incompatible files fail closed with stable error codes.
5. Tests cover filesystem errors and atomic-write behavior; no partial checkpoint is presented as valid.
6. Full format, Clippy, and workspace tests pass; CI evidence is appended to `AGENT_WORKLOG.md`.

**Out of scope:** neural-network expansion, external datasets, tokenizer, Burn/Candle, L0 changes, production ingestion, PR/merge, or main changes.

## HEART-003 — Neural compute backend qualification

**Goal:** Determine whether a supported tensor backend materially improves Sakura's local CPU execution before adopting it.

**Scope**
- Build a small, isolated benchmark/prototype comparing the current pure-Rust baseline with the research candidate Burn 0.22.x + Flex CPU.
- Verify compilation and execution on the supported Linux CI/host environment first; record platform/toolchain details.
- Measure, rather than assume: initialization cost, forward/backward step latency, peak resident memory where measurable, model size, and numerical stability.
- Use the same fixed synthetic workload and seed for each candidate; include warm-up and repeated measurements.
- Record dependency/build-size impact, portability concerns, unsupported operations, and reproducibility.
- Keep Candle as a contingency only if Burn has a concrete blocker or Candle demonstrates a measured advantage.

**Acceptance gates**
1. Both baseline and candidate execute the same specified workload correctly.
2. Benchmark procedure and raw results are reproducible and committed.
3. Correctness is checked against a simple reference calculation within explicit numeric tolerances.
4. Resource results include the actual test environment; no mobile performance claim is made from Linux CI.
5. An ADR records adopt / defer / reject with evidence. No backend becomes the production default merely because it compiled.
6. CI and all workspace tests pass.

**Out of scope:** production backend commitment without evidence, GPU claims without a tested GPU path, SSD-as-VRAM claims, external corpora, and full model training.

## HEART-004 — First tiny character-level next-token model

**Goal:** Train and evaluate a small neural language-model prototype from random initialization, using only a Sakura-generated toy corpus.

**Prerequisite:** HEART-002 is complete; HEART-003 has an evidence-backed backend decision (including an explicit decision to retain pure Rust if no backend is justified).

**Scope**
- Define a compact, documented character vocabulary and a fixed, generated training corpus; do not import L0 or external datasets.
- Implement a small next-token model with explicit architecture, parameter count, context length, and resource limits. Prefer the smallest architecture that proves the end-to-end learning path; do not jump directly to a large Transformer.
- Split training and held-out evaluation data before training.
- Compare against a simple frequency/unigram baseline and report held-out cross-entropy/perplexity where mathematically applicable.
- Use deterministic seeds, bounded training steps, checkpoint save/load, and inference from the reloaded checkpoint.
- Report actual parameter count, checkpoint size, training time, inference latency, and peak memory where measurable.

**Acceptance gates**
1. Training loss decreases on the training split.
2. Held-out metric is reported against the baseline; no success claim if it does not beat the baseline or generalize.
3. Fixed seed and configuration reproduce the same evaluation within documented deterministic/numeric guarantees.
4. Save/load preserves inference behavior.
5. Resource limits are enforced and measured on the named environment.
6. Full CI passes and the worklog records exact metrics, test evidence, and limitations.

**Out of scope:** production-grade LLM, large-scale pretraining, fine-tuning on user/private data, external dataset ingestion, BPE, agent autonomy claims, and mobile deployment claims without device testing.

## Cross-milestone rules

- Implement one milestone at a time; do not start the next until the current acceptance gates pass.
- Use test-first development and record genuine RED/GREEN evidence only when observed.
- Keep changes on isolated milestone branches. Do not merge, open a PR, or change `main` without explicit Product Owner approval.
- Do not change L0 governance, authority, publication, eligibility, or ingestion controls as part of these Heart milestones.
- Production dataset ingestion/training remains disabled until its separate governance and deployment review is approved.
- No mobile compatibility or performance claims until tested on the actual device and environment.
- Update `AGENT_WORKLOG.md` with scope, files, tests, CI run IDs, metrics, blockers, and next action at every handoff.
