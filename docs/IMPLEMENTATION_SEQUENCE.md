# Sakura AI — Implementation Sequence After Foundation

- **Status:** Proposed execution plan; no implementation claims are made by this document.
- **Owner:** Product Owner
- **Working branch:** `research/f1-feasibility`
- **Main branch:** Do not modify.
- **Purpose:** Complete architecture-independent foundation work before the first Redmi 13C 4G validation, while avoiding expensive ML implementation before the Android target is proven.

## Sequencing decision

Do not begin with a phone benchmark, and do not postpone all hardware validation until after a complete training stack has been written. First finish the portable contracts and data interfaces, then run one short mobile compatibility gate before committing to a framework-specific neural implementation.

The first phone session is a compatibility check, not a training session. It should establish ABI/toolchain viability and compile/run a tiny CPU-only smoke test. A Burn/Candle tensor or autodiff test comes only after the basic Rust target is proven.

## Milestones and exit gates

### SAKURA-F2-C — Close the Rust foundation

**Existing implementation:** policy decisions, typed Tool/Agent contracts, runtime configuration, task lifecycle, bounded FIFO scheduling, synchronous worker execution, process worker adapter, structured events, event store, and much of the dataset infrastructure.

**Remaining work:**
1. Define shared error conventions across Core modules.
2. Define structured logging/tracing conventions without leaking secrets or sensitive payloads.
3. Define schema/API compatibility and versioning conventions for persisted task/event/dataset artifacts.
4. **Resolved by ADR-0002:** F2's verified CI baseline is Linux (`ubuntu-latest`); Windows/macOS remain unvalidated, not declared unsupported. Add dedicated CI and process/filesystem coverage before claiming those targets.
5. **Reviewed and documented:** direct-child timeout is not process-tree termination; process separation is not a sandbox; scheduler cancellation is not yet propagated into an in-flight child. These remain F7 hardening requirements.

**Exit criteria:** Linux CI passes on this branch; formatting, Clippy with warnings denied, unit/integration/doc tests pass; Core conventions are documented; platform support claims are explicit; no untrusted worker is treated as sandboxed.

### SAKURA-L0-C — Close the learning-data boundary

**Existing implementation:** fail-closed trajectory eligibility, deterministic JSONL dataset construction/import, group-aware splits, manifests/checksums, persistent atomic publication, provenance registry, SQLite authority store, reviewer HMAC proofs, replay protection, revocation, and quality decisions.

**Remaining work:**
1. **Partially implemented:** Core trusted publication now requires a payload-bound redaction-review receipt resolved by a host authority interface. Still required: authenticated durable receipt recording/resolution/revocation, and removal of the direct `TrainingExample::from_published` bypass so dataset builders consume only digest-bound published content.
2. Define the host trust boundary for reviewer key provisioning, trusted time, durable resolver implementations, and authority database access.
3. Keep production ingestion disabled until host identity/key management and independent security review are complete.
4. Add an end-to-end regression that demonstrates a candidate cannot be published when required provenance/governance evidence is unknown, revoked, mismatched, or unreviewed.
5. Ensure dataset schema and manifest compatibility/version policy is explicit.

**Exit criteria:** synthetic end-to-end publication and verification are reproducible; fail-closed cases are tested; host-only responsibilities and production blockers are documented. This does not authorize real-user data ingestion.

### SAKURA-F3 — Tokenizer specification and portable prototype

**Work:**
1. Compare byte-level BPE, unigram/subword, and character-level baselines for multilingual Persian/English/Japanese coverage.
2. Choose a first baseline based on implementation complexity, Unicode correctness, vocabulary size, and training-data requirements.
3. Define a stable tokenizer interface and versioned vocabulary/serialization format.
4. Implement deterministic encode/decode and round-trip tests.
5. Cover Persian/Arabic code points, ZWNJ, combining marks, Japanese kana/kanji, Latin text, whitespace, empty strings, unknown tokens, and malformed serialized vocabularies.

**Exit criteria:** tokenizer is deterministic, versioned, round-trippable, and tested on all target scripts. No model training is required.

### SAKURA-F3.5 — Model and training contracts (design only)

**Work:**
1. Specify the smallest from-scratch language-model experiment, beginning with a tiny character/token next-token baseline.
2. Define model config, tensor shapes, initialization seed, loss, optimizer settings, batch/sequence bounds, and evaluation split.
3. Define a backend-neutral internal boundary; do not leak Burn/Candle tensor types into Sakura Core.
4. Define checkpoint metadata and compatibility requirements before implementing checkpoint storage.
5. Define resource telemetry: peak resident memory where measurable, wall time, tokens/second, artifact size, temperature observation, and reproducibility metadata.
6. Keep MoE, online learning, dynamic offloading, and accelerator-specific work out of the first experiment.

**Exit criteria:** a reviewable experiment specification and acceptance tests exist; framework-specific code has not yet become a dependency of Core.

### SAKURA-HW-GATE-001 — First mobile compatibility validation

Run only after F2-C, L0-C, F3, and F3.5 have stable contracts.

**Scope:**
1. Read-only device/OS/ABI/RAM/storage inventory.
2. Install or verify a Rust toolchain only after checking available storage and Android compatibility.
3. Build and run a minimal Rust program.
4. Build a tiny CPU-only tensor/autodiff smoke test using the selected candidate framework.
5. Record compiler/framework versions, build time, runtime, peak memory if measurable, artifact size, battery/temperature observations, and failures.

**Restrictions:** no external training corpus; no large model; no long-running training; no GPU assumptions; stop on thermal or memory pressure. This gate validates portability and feasibility only.

**Exit criteria:** reproducible commands and measurements; explicit pass/fail/blocker decision for the Android target. Do not infer training capacity from installed RAM.

### SAKURA-F4 — Neural prototype

Only after the mobile gate validates the chosen baseline.

**Work:** implement the tiny model from random initialization, train on a deterministic Sakura-generated toy corpus, compare against an untrained/shuffled control, evaluate held-out loss, and verify checkpoint save/load equivalence.

**Exit criteria:** reproducible learning signal, control baseline, checkpoint round-trip, and resource report. A toy corpus is not evidence of useful assistant capability.

### SAKURA-F5 — Small-model training pipeline

Add governed dataset consumption, reproducible training jobs, checkpoint resume, evaluation suites, artifact manifests, and promotion gates. External corpora remain blocked until item-level rights/provenance review is complete.

**Exit criteria:** a small project-owned model can be trained from scratch and evaluated reproducibly.

### SAKURA-F6 — Inference and resource runtime

Add deterministic inference APIs, decoding, context limits, cancellation, memory accounting, hardware capability discovery, and CPU fallback. Consider offloading only after measurements justify it.

**Exit criteria:** inference works on the declared baseline with measured latency/memory and graceful resource failure.

### SAKURA-F7 — Agent/runtime integration hardening

Finish cancellation propagation, bounded concurrency, process-tree cleanup, OS-level sandbox/resource restrictions, and evidence-based tool task evaluation. Do not equate a child process with a sandbox.

**Exit criteria:** a bounded agent completes safe deterministic tasks with auditable evidence and tested failure recovery.

## Current blockers and explicit non-goals

- No tokenizer, neural model, optimizer/training loop, checkpoint system, or inference engine is implemented yet.
- The Android runtime has not been inspected or compiled on-device.
- Burn Flex is a provisional candidate, not an approved production backend.
- No training dataset has been cleared for general model training; the first experiment uses generated synthetic text.
- Production trajectory ingestion is not authorized.
- No claim is made that Redmi 13C 4G can train a useful LLM.
- No main-branch changes, merges, PRs, paid infrastructure, or external model-weight adoption are part of this sequence.

## Working rule

Complete one milestone at a time. Each behavior change follows test-first development. Every task records its ID, branch, files, checks actually run, blockers, and handoff in `AGENT_WORKLOG.md`. A milestone is not complete because files exist; its exit criteria and evidence must be satisfied.
