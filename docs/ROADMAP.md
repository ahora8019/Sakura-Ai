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

- [x] Select a deterministic byte-fallback BPE baseline with a 256-byte fallback alphabet.
- [x] Implement deterministic vocabulary learning, encode/decode, and SHA-256 vocabulary binding.
- [x] Define explicit Unicode policy: no normalization, whole-input segmentation, and disabled special tokens.
- [x] Persist and reload a bounded versioned tokenizer artifact with integrity checks.
- [x] Add deterministic evaluation metrics and a train/held-out smoke harness.
- [ ] Review and approve a representative, rights-cleared Persian/English corpus (see `docs/TOKENIZER_CORPUS_GOVERNANCE.md`; no external corpus is approved yet).
- [ ] Evaluate vocabulary quality and compression on a representative corpus with exact/near-duplicate review and group-aware split isolation.
- [ ] Measure peak RSS and repeatable train/encode/decode throughput on declared target hardware (see `docs/TOKENIZER_BENCHMARK_PROTOCOL.md`).

**Exit criteria:** reproducible tokenizer artifacts and held-out evaluation on a governed representative corpus, with resource measurements and documented limitations. The current synthetic fixture validates only the harness; it does not complete F3 or establish production tokenizer quality.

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

## F3 — Evaluation protocol and current evidence

The tokenizer evaluation harness is implemented in `crates/sakura-core/src/tokenizer_eval.rs` and `crates/sakura-core/examples/tokenizer_eval.rs`. It reports UTF-8 byte-baseline token counts, BPE token counts, signed token-count reduction in basis points, exact round-trip counts, and per-language aggregates. It validates sample IDs and metadata and fails on tokenizer errors or non-exact round trips.

The checked-in `data/tokenizer_eval/v0.1/` fixture contains 14 synthetic train samples and 8 held-out samples across Persian, English, and mixed text. Only the train split is used to learn the vocabulary. The held-out split is evaluated separately. Its provenance and restrictive internal-fixture status are documented alongside the data.

The harness emits SHA-256 values for both split files and a short encode-throughput smoke measurement. The timing is environment-dependent; peak memory is not measured. The initial CI smoke result is recorded in [RESULTS.md](../data/tokenizer_eval/v0.1/RESULTS.md): 244 BPE tokens versus a 425-byte baseline (42.58% reduction) with 8/8 exact round trips. The fixture is deliberately too small and synthetic to support claims about real-world language coverage, linguistic segmentation, or language understanding.

F3 remains open until a representative, rights-cleared corpus is approved and evaluated, with contamination checks and resource measurements on declared target hardware.


## SAKURA-CORE-TOKENIZER-006 — Governance and benchmark groundwork

The corpus admission gates and reproducible benchmark procedure are documented in `docs/TOKENIZER_CORPUS_GOVERNANCE.md` and `docs/TOKENIZER_BENCHMARK_PROTOCOL.md`. These documents do not approve any external dataset and do not claim target-device performance. The next implementation step is a machine-readable manifest validator and an exact/near-duplicate split audit, followed by a benchmark runner that records peak RSS and repeated measurements on a confirmed target device.


## SAKURA-CORE-TOKENIZER-007 — Strict corpus manifest admission
- [x] Define a versioned, strict machine-readable corpus manifest contract.
- [x] Reject missing/unknown fields, unapproved status, incomplete source-rights metadata, invalid checksums, unsafe/duplicate partition paths, empty partitions, incomplete language/dedup/split metadata, failed privacy screening, and incomplete Product Owner approval.
- [x] Verify train/validation/test files against declared SHA-256 checksums using bounded-memory streaming; reject missing, non-regular, and symlinked partition path components.
- [x] Add regression coverage for accepted manifests, fail-closed admission, legacy fixture rejection, checksum mismatch, missing files, symlinks, and timestamp shape.
- [x] Verify record counts and language distributions against actual partition contents.
- [x] Implement exact-content duplicate and group-leakage checks as an executable content audit.
- [ ] Implement near-duplicate detection with a documented similarity policy and false-positive review.
- [ ] Add signature/authenticity verification for approvals if the governance process adopts a trusted signing mechanism.

**Evidence:** Rust CI run #960 passed Format, Clippy, workspace tests, and tokenizer evaluation smoke harness. The new `corpus_manifest_validation` suite passed 13/13 tests. This is structural and integrity validation, not legal verification or a near-duplicate audit.


## SAKURA-CORE-TOKENIZER-008 — Content-derived corpus audit

**Status:** Implemented and CI-verified. GitHub Actions run [#1171](https://github.com/ahora8019/Sakura-Ai/actions/runs/49403420598) passed Format, Clippy, workspace tests, and tokenizer evaluation smoke harness on branch head `7ea68289af1479711a9fcf1479817de650653277`.

- [x] Stream strict JSONL records with configurable per-record byte limits.
- [x] Derive per-partition record counts and per-language record/UTF-8 byte totals from actual content.
- [x] Verify manifest and partition checksums before content inspection.
- [x] Reject duplicate record IDs and exact duplicate text across all partitions.
- [x] Reject group IDs that cross train/validation/test boundaries.
- [x] Bound audit index growth with an explicit maximum-record cap.
- [x] Add near-duplicate detection with a documented similarity policy and false-positive review (implemented in TOKENIZER-009; representative calibration remains open).
- [ ] Move large-corpus exact/group indexes to a disk-backed implementation if the configured in-memory cap is insufficient.
- [ ] Verify on a representative, approved corpus; current synthetic test records are fixtures only.

**Limitations:** Exact-text SHA-256 deduplication is not semantic or near-duplicate detection. Group isolation depends on trustworthy group IDs being supplied by an authoritative preprocessing/provenance process. The in-memory audit is bounded by the configured entry and record-size limits; exceeding the cap fails closed.


## SAKURA-CORE-TOKENIZER-009 — Near-duplicate audit

- [x] Draft and approve the deterministic, conservative near-duplicate policy and intended review-only use.
- [x] Implement comparison-only NFC/lowercase/whitespace normalization and character 5-gram shingling.
- [x] Implement deterministic 64-component MinHash and 16x4 LSH candidate generation.
- [x] Implement exact Jaccard verification at the approved provisional 0.90 threshold.
- [x] Add bounded record, shingle, candidate-pair, and index-entry limits with fail-closed errors.
- [x] Add report metadata, deterministic pair ordering, and explicit unresolved/confirmed-related/distinct review outcomes.
- [x] Pass the initial labeled Persian/English precision/recall and false-positive-rate smoke fixture in CI (10/10 tests; precision 1.00, recall 1.00, FPR 0.00 on the tiny synthetic fixture only).
- [x] Add fail-closed corpus-admission integration: every detected pair requires a corpus-bound human review; confirmed-related pairs require a preassigned shared group ID; changed partition content invalidates the ledger; aggregate input and ledger limits fail closed.
- [ ] Verify on a representative, approved rights-cleared corpus.

**Implementation:** [TOKENIZER_NEAR_DUPLICATE_POLICY.md](TOKENIZER_NEAR_DUPLICATE_POLICY.md). Evaluation gates: [NEAR_DUPLICATE_EVALUATION.md](NEAR_DUPLICATE_EVALUATION.md). The detector remains a review-only prototype. Synthetic fixtures are not a representative corpus, and no dataset is approved by detector output. Rust CI #1368 passed Format, Clippy, full workspace tests, and tokenizer evaluation smoke; the admission integration suite passed 8/8. This does not establish representative-corpus quality.
