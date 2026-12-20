# Sakura AI — Consolidation Roadmap

This document tracks the staged consolidation of existing work into `main`.
It is a sequence of reviewable milestones, not a feature-completion claim or calendar commitment.
Each milestone is delivered by one focused pull request and is reviewed before the next begins.

## M1 — Repository foundation
- [ ] Add the complete Apache-2.0 license text.
- [ ] Correct repository visibility statements and document the verified current state.
- [ ] Establish this consolidation roadmap.
- [ ] Propose branch protection requirements.
- **Acceptance:** one documentation/legal-only draft PR; no code, CI, or worklog changes.

## M2 — Tokenizer consolidation
- [ ] Select the canonical tokenizer implementation and dependencies.
- [ ] Consolidate tokenizer contract, implementation, fixtures, and documentation.
- [ ] Preserve deterministic behavior, bounded inputs/artifacts, and serialization integrity.
- [ ] Verify tests and independent parity/evaluation evidence.
- **Acceptance:** reviewed tokenizer PR with reproducible CI evidence; representative-corpus quality remains separate.

## M3 — Core and runtime consolidation
- [ ] Select the canonical Core/runtime implementation.
- [ ] Consolidate policy, task lifecycle, scheduler, worker/tool boundaries, and event store.
- [ ] Preserve permission gates, bounded execution, cancellation semantics, and auditability.
- [ ] Verify the consolidated workspace and integration contracts.
- **Acceptance:** reviewed Core PR with required CI checks green and no competing duplicate implementations in `main`.

## M4 — Transformer consolidation
- [ ] Select the canonical small Transformer implementation and checkpoint format.
- [ ] Consolidate model, optimizer, training/inference interfaces, and tests.
- [ ] Complete independent Python/NumPy forward and gradient parity for the accepted scope.
- [ ] Verify deterministic checkpoint save/load and generation contracts.
- **Acceptance:** reviewed Transformer PR with published parity/correctness evidence; toy fixtures do not establish corpus learning.

## M5 — Integrated system and HEART-012 gate
- [ ] Integrate accepted Tokenizer, Core, and Transformer through stable interfaces.
- [ ] Demonstrate train → evaluate → save → load → generate.
- [ ] Record reproducible configurations, seeds, data provenance, checksums, and resource measurements.
- [ ] Run HEART-012 acceptance review before promoting any model milestone.
- **Acceptance:** reproducible end-to-end evidence; HEART-012 is accepted only if every gate below passes.

### M5d — HEART-012 Training and Acceptance

- [x] M5d-c — Reproducible training workflow and Gate C evaluation.
- [x] M5d-d — Documentation, artifact archival, and Gate C acceptance declaration (PR #47).
- [ ] M5d-e — Deterministic generation from the archived checkpoint and author review of Gate E samples.

**M5d-c result:** Gate C PASSED — Transformer test PPL 5.710313 vs Bigram baseline test PPL 14.430682.

**M5d-d status:** COMPLETE — evidence archived and Gate C-only acceptance documented in PR #47 (merge `16923d677ccae1144e383be3254d875f1cd95c65`).

**M5d-e status:** PENDING — Gate E has not yet been run or reviewed. No sample-quality verdict is implied. Full HEART-012 acceptance remains pending.

## HEART-012 acceptance gates
- [ ] **Data governance:** rights-cleared, provenance-recorded, versioned, checksummed, approved data; synthetic fixtures are not represented as a real corpus.
- [ ] **Split integrity:** deterministic, group-isolated train/validation/test partitions with exact and near-duplicate leakage audits.
- [ ] **No test leakage:** model selection uses train/validation only; test remains untouched until final predeclared evaluation.
- [ ] **Independent parity:** Rust outputs and gradients match independent Python/NumPy oracles within predeclared tolerances.
- [ ] **Learning signal:** training beats the declared train-only/control baseline on validation; repeated toy-data loss reduction alone is insufficient.
- [ ] **Robustness:** predeclared multi-split and multi-initialization protocol passes, with per-run results and no selective reporting.
- [ ] **Checkpoint integrity:** save/load round-trip, metadata/version checks, corruption rejection, and post-load generation pass.
- [ ] **Reproducibility:** code revision, data manifest, configuration, seeds, environment, metrics, and artifacts are recorded.
- [ ] **Resource evidence:** runtime, peak memory, and throughput are measured on declared hardware; hosted-runner results are not presented as mobile performance.
- [ ] **Review:** evidence is independently checked and the Product Owner explicitly accepts the milestone.

A failed or unmeasured gate keeps HEART-012 **NOT ACCEPTED**. CI success alone is not evidence that the model learned or that the milestone passed.
