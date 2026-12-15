# Sakura AI — Roadmap

This roadmap is milestone-based, not calendar-based. A phase is complete only when its deliverables and acceptance criteria are met.

## F0 — Repository foundation
- [x] Confirm public GitHub repository and default branch.
- [x] Establish architecture and project conventions.
- [ ] Review this draft with the Product Owner.
- [x] Record unresolved decisions as Architecture Decision Records (ADRs).

**Exit criteria:** approved scope, documented boundaries, and a repeatable contribution workflow.

## F1 — Feasibility research
- [ ] Inventory actual development and training hardware.
- [x] Compare Rust neural frameworks and CPU/GPU backend support (documentation research; no benchmark).
- [ ] Estimate compute, memory, and storage for tiny-model experiments on the confirmed device.
- [ ] Identify lawful, suitable training/evaluation datasets and licenses.
- [ ] Define initial model and tokenizer experiment.

**Current provisional direction:** Burn 0.22.x + Flex CPU for the first training-pipeline experiment; Candle remains the principal alternative. See `docs/research/RUST_ML_BACKEND_RESEARCH.md` and `docs/decisions/ADR-0001-rust-ml-backend-evaluation.md`.

**Exit criteria:** a documented, evidence-backed technical choice and a small experiment that fits available resources.

## F2 — Rust foundation
- [x] Create the minimal Cargo workspace with one real `sakura-core` crate.
- [x] Add GitHub Actions checks for formatting, Clippy, and tests (verified green on Linux CI).
- [x] Define the initial policy-decision contract and table-driven unit tests.
- [x] Implement a deterministic exact-capability policy evaluator with explicit allow, confirmation, deny, and default-deny behavior.
- [x] Define validated runtime configuration and stable configuration error codes.
- [ ] Define shared core error, logging, and versioning conventions.
- [x] Implement bounded FIFO task scheduling, active-task limits, backpressure, and lifecycle controls (worker execution remains host-owned).
- [x] Add the typed Tool interface and permission gate with tests.
- [x] Add the typed Agent interface and exact task-capability matching tests.
- [x] Verify formatting, Clippy, and tests on Linux CI.
- [ ] Explicitly scope or test Windows compatibility.

**Exit criteria:** CI passes on Linux; the Core/Agent/Tool boundaries are documented and tested. Do not mark F2 complete until the workflow is green.

## Learning foundation — L0 (implementation in progress)
- [x] Define separate runtime telemetry, learning-data preparation, and offline training planes.
- [x] Define a versioned trajectory envelope and explicit eligibility lifecycle.
- [x] Record governance gates for provenance, consent/authorization, licensing, privacy, quality, deduplication, and leakage prevention.
- [x] Implement the initial dependency-light trajectory metadata contract and fail-closed eligibility state machine.
- [x] Implement deterministic JSONL export and dataset manifests with per-split SHA-256 checksums, preprocessing revision, and explicit algorithm identifiers.
- [ ] Connect the eligibility lifecycle to a provenance-aware redaction/review interface; the current builder trusts already-reviewed content supplied by its caller.
- [x] Implement deterministic exact-content deduplication and group-aware train/validation/test splitting.
- [x] Add atomic persistent publication for completed in-memory dataset artifacts, including manifest/checksum verification.
- [x] Add persisted-artifact verification and reject symlinked manifests/partitions.
- [x] Stream persisted JSONL verification with incremental checksums/counts and a configurable per-record size cap.
- [x] Add provenance-aware streaming JSONL import with disk-backed exact deduplication, bounded input/output records, and atomic publication.
- [x] Add an append-only SQLite provenance registry implementing the persistent published-trajectory resolver.
- [x] Add a trusted publication adapter that checks reviewed status, event-range continuity/task ownership, and recomputed payload digest before registry insertion.
- [x] Require host-authoritative source resolution and exact event-store/group binding before publication.
- [x] Require governance evidence resolution and exact trajectory/task/source/group binding before publication.
- [x] Implement a versioned append-only SQLite source/governance authority store (SAKURA-LEARNING-015; identity authentication and revocation remain separate).
- [x] Implement authenticated reviewer decision recording, nonce replay protection, and append-only evidence revocation (SAKURA-LEARNING-016; host key provisioning remains external).
- [x] Add deterministic cross-split normalized-equality quality reports and append-only Accepted/Quarantined/Rejected sidecar decisions.
- [x] Verify persisted quality report bytes, report digest, row metadata, and current verified manifest before returning a stored decision.
- [x] Prove end-to-end publication and post-publication verification using synthetic published trajectories and resolver fixtures.

**Exit criteria:** a reproducible, persisted dataset version can be built from synthetic published trajectories, with unresolved or mismatched provenance rejected, group leakage prevented, checksums and payload bindings verified, and transformations recorded. The original DatasetBuilder remains in-memory; DatasetImporter supplies a separate streaming path. No model training is required to complete L0.

## F3 — Tokenizer prototype
- [ ] Select a tokenizer approach based on language coverage and implementation constraints.
- [ ] Implement deterministic encode/decode behavior.
- [ ] Test Unicode, whitespace, empty input, unknown input, and serialization.

**Exit criteria:** repeatable tests and documented vocabulary/training format.

## F4 — Neural prototype
- [ ] Implement or integrate a tiny neural-network experiment in Rust.
- [ ] Train from random initialization on a small, documented dataset.
- [ ] Record loss curves, configuration, seeds, hardware, and limitations.

**Exit criteria:** experiment is reproducible and demonstrates a learning signal.

## F5 — Small language model

**Current experiment: HEART-011 (research prototype; not accepted or promoted).**

- [x] Implement a one-block, decoder-only Transformer trained from random initialization (70,080 parameters at the default context length; 256-way byte prediction).
- [x] Add token-weighted mini-batch training and finite-difference checks across all 12 trainable parameter groups, with independent NumPy attention/forward oracles.
- [x] Persist model weights, AdamW state, and a versioned run manifest together; verify deterministic next-update resume.
- [x] Build deterministic whole-document train/validation/test splits, checksummed bounded local-file ingestion, source-manifest fingerprints, and tokenizer identity binding.
- [x] Add a synthetic file-backed smoke run with validation and held-out test loss reporting, plus a repeatable inference/training benchmark.
- [x] Add an opt-in bounded lexical near-duplicate/overlap audit that returns stable curator-review candidates.
- [x] Keep curator-approved `KeepBoth` connected components inside one train/validation/test split and reject reviewed corpora with fewer than three independent split groups.
- [x] Add a strict, checksummed curator review record requiring one explicit decision per candidate; reject stale source data, incomplete decisions, and quarantine edits made after review.
- [x] Add a reviewed file-backed dataset loader that verifies source checksums, reapplies the audit, applies quarantine decisions before splitting, and binds source-manifest and review hashes into version-5 run manifests/checkpoints.
- [ ] Select and independently review a rights-cleared Persian/English corpus. The new decision artifact records curation outcomes, but reviewer identity authentication and legal rights verification remain external; declared source URIs and license strings are not legal verification.
- [ ] Train on the reviewed corpus and publish held-out next-byte metrics, data-quality decisions, and reproducible run artifacts.
- [ ] Establish suitable baselines and compare only models that implement the same task and output contract.
- [ ] Measure RAM, latency, throughput, and thermal behavior on the declared target hardware.

**Acceptance boundary:** synthetic smoke loss reduction and correct training/checkpoint mechanics do not establish natural-language ability, useful generalization, or production readiness.

**Exit criteria:** a small model trained from scratch with reproducible evaluation on a reviewed corpus.

## F6 — Runtime and memory
- [ ] Implement inference interface and deterministic smoke tests.
- [ ] Add hardware capability discovery.
- [ ] Measure RAM/VRAM use, latency, and throughput.
- [ ] Prototype offloading only if measurements justify it.

**Exit criteria:** runtime works on the declared baseline hardware and degrades gracefully.

## F7 — Agent and tools
- [x] Implement deterministic task lifecycle, per-task step budgets, cancellation, confirmation pauses, and in-memory audit events.
- [x] Implement bounded in-process scheduling with FIFO dispatch, queue backpressure, and active-task leases.
- [x] Integrate a capability-based synchronous worker executor and structured event-sink abstraction.
- [x] Add a durable append-only local event store with recovery and corruption detection.
- [x] Add a subprocess worker adapter with bounded output and direct-child wall-clock timeout.
- [x] Integrate scheduler cancellation with in-flight subprocess termination for the direct child; descendant process-tree termination remains open.
- [ ] Add parallel worker execution with cancellation-aware coordination.
- [x] Define typed tool contracts and permission scopes.
- [x] Add bounded AgentPlan production and atomic FIFO submission of multi-request plans; each submitted request remains independently policy-gated.
- [x] Validate AgentPlan dependency DAGs and gate scheduler dispatch on successful prerequisite completion; propagate prerequisite failures without blocking independent steps.
- [x] Add explicit typed, size-bounded text output bindings from completed prerequisite steps into dependent WorkerRequests (32 KiB per output; 1 MiB aggregate retained output).
- [x] Add role-aware prompt formatting with explicit system/user/assistant/tool markers and a bounded assistant-generation prefix.
- [ ] Add dependency-aware durable plan persistence/replay and retry/idempotency contracts before introducing recovery or parallel execution.
- [ ] Add OS-level sandboxing, process-tree termination, and resource/permission restrictions for untrusted workloads.

**Exit criteria:** a bounded agent completes a safe, deterministic tool task with evidence.

## F8 — Specialist framework
- [ ] Define specialist manifest and interface.
- [ ] Add independent evaluation suites.
- [ ] Prototype software engineering and project management first.
- [ ] Add cybersecurity, digital art, animation, Blender, video editing, and game intelligence as separate modules after tool and safety reviews.

**Exit criteria:** specialists can be added without changing core policy or creating circular dependencies.

## Release discipline

- Work on short-lived feature branches.
- Require tests and review before merging.
- Do not mark a milestone complete based on code presence alone.
- Record deviations and decisions in `docs/decisions/`.

## F6 — Runtime and memory: current implementation note

- [x] Define a backend-neutral `ModelBackend` inference contract with descriptor, token/context validation, logits validation, and deterministic argmax output.
- [ ] Adapt an accepted trained model to `ModelBackend`; do not use unaccepted HEART experiments as a production backend.
- [ ] Connect model invocation to a runtime worker/agent path with policy gating and event provenance.
- [ ] Measure RAM, latency, throughput, and device placement on declared hardware.

The contract is an integration boundary only; it is not evidence that Sakura currently has a usable language model.
