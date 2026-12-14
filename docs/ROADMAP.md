# Sakura AI — Roadmap

This roadmap is milestone-based, not calendar-based. A phase is complete only when its deliverables and acceptance criteria are met.

## F0 — Repository foundation
- [x] Confirm private GitHub repository and default branch.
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
- [ ] Add near-duplicate contamination detection and runtime-event-store ingestion.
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
- [ ] Specify corpus and data governance.
- [ ] Implement preprocessing and training pipeline.
- [ ] Save/load checkpoints and resume training.
- [ ] Establish held-out evaluation and baseline metrics.

**Exit criteria:** a small model trained from scratch with reproducible evaluation.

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
- [ ] Integrate scheduler cancellation with in-flight subprocess termination.
- [ ] Add parallel worker execution with cancellation-aware coordination.
- [x] Define typed tool contracts and permission scopes.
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

## Tokenizer/Core contract status

- [x] Define a backend-neutral tokenizer encode/decode interface.
- [x] Define a versioned tokenizer identity and vocabulary fingerprint handshake with model vocabulary/context requirements.
- [x] Enforce bounded input/output bytes, token counts, and token ID ranges at the Core boundary.
- [x] Implement a deterministic byte-fallback BPE prototype with explicit Persian/English text policy; production corpus evaluation remains open.
- [x] Freeze a reproducible versioned vocabulary artifact and add serialization/round-trip compatibility tests.

This completes an interface contract only; F3 tokenizer prototype remains open.

## F3 — Tokenizer prototype progress

- [x] Select a deterministic byte-fallback BPE baseline with a 256-byte fallback alphabet.
- [x] Implement deterministic vocabulary learning, encode/decode, and SHA-256 vocabulary binding.
- [x] Add Persian/English and unseen-Unicode round-trip tests, deterministic-training tests, merge-compression tests, and bounded-corpus tests.
- [ ] Define Unicode normalization, pre-tokenization, special-token/reserved-token behavior, and compatibility/versioning policy.
- [ ] Persist and reload a versioned vocabulary artifact with integrity checks.
- [ ] Train/evaluate on a governed multilingual corpus and report token compression, memory, and throughput.

F3 remains open until artifact persistence and the documented language-policy/evaluation requirements are complete. The current implementation is a bounded research prototype, not an accepted production tokenizer.

## F3 — Tokenizer artifact persistence progress

- [x] Deterministic byte-fallback BPE prototype and multilingual round-trip tests.
- [x] Versioned JSON artifact serialization and reload.
- [x] SHA-256 payload-integrity check and schema-version validation.
- [x] Reject malformed, oversized, unknown-field, invalid-merge, and over-expansion artifacts.
- [x] Define explicit Unicode normalization (none), whole-input pre-tokenization, disabled special tokens, and byte-fallback unknown-token behavior.
- [x] Bind text policy into vocabulary fingerprint and version tokenizer/artifact as 0.2.0/schema v2.
- [ ] Train/evaluate on a governed multilingual corpus; report compression, memory, and throughput.

F3 remains open pending representative governed-corpus evaluation and measured resource/performance results.
