# Sakura AI — System Architecture (Draft)

## Architectural style

A modular Rust workspace with explicit interfaces. Start as a small, testable core; split into processes or services only when isolation, deployment, or resource constraints justify it. Avoid creating empty crates for every future idea.

## Logical components

| Component | Responsibility | Initial boundary |
|---|---|---|
| Core | Request lifecycle, policy, routing | Rust library |
| Policy engine | Owner-defined profiles, constraints, reason codes, audit decisions | Rust library |
| Agent runtime | Task state, cancellation, budgets, handoffs | Rust library |
| Tool system | Typed tool contracts and permission checks | Rust library |
| Memory | Working and durable memory interfaces | Rust library |
| Resource orchestration | Hardware inventory and scheduling policy | Rust library |
| Neural backend | Model/backend abstraction | Rust library |
| Tokenizer | Encode/decode contract | Rust library |
| Training | Dataset, optimizer loop, checkpoints | Separate crate when validated |
| Media adapters | Image/audio/video/animation generation and editor interfaces | Separate adapters after feasibility review |
| Specialists | Domain workflows, tools, evaluation | Independently versioned modules |

## Request lifecycle

1. Receive a user goal and explicit constraints.
2. Parse intent and modality; define completion criteria.
3. Resolve the active Product-Owner-approved policy profile.
4. Evaluate applicable legal, consent, privacy, security, and rights constraints.
5. Check specialist/tool availability, licenses, permissions, age/access requirements where relevant, and resource budgets.
6. Build a bounded plan and request confirmation only where required.
7. Execute the permitted task through the appropriate specialist/tool adapter.
8. Validate the actual result against acceptance criteria and record provenance.
9. Return a concise report with evidence, failures, and remaining work.

## Policy decision contract

The policy engine should return a structured decision: `allow`, `allow_with_constraints`, `needs_confirmation`, or `deny`. Each result includes a stable reason code, policy version, and optional constraints. Product preferences are configurable by the Product Owner; applicable legal, consent, privacy, security, and rights constraints are not overridden by a creative profile.

A refusal must identify its actual reason. The system must distinguish policy denial from missing capability, unavailable resources, missing authorization, and technical/provider failure. Core policy evaluation must not be delegated to a third-party model provider. When a request is allowed and feasible, the runtime should execute it rather than return instructions in place of the requested result.

## Module contracts

- Prefer typed Rust interfaces and explicit error types.
- Avoid circular dependencies between specialist modules and core.
- Core owns policy and authorization; specialists cannot grant themselves permissions.
- Tool adapters declare required permissions and side effects.
- Long-running work must support cancellation and bounded retries.
- The initial task state machine supports created, queued, running, awaiting-confirmation, completed, failed, and cancelled states. Every accepted transition appends an ordered in-memory audit event with a reason.
- Each task has a step budget; only running tasks can consume steps, and an exhausted budget rejects further work without increasing usage.
- Runtime configuration must be validated before runtime services are initialized. Initial configuration covers concurrency, per-task step budget, memory budget, and log verbosity.
- The in-process scheduler admits tasks into a bounded FIFO queue, issues no more than the configured number of active execution leases, and returns a rejected task intact when queue capacity is exhausted. Duplicate task IDs are rejected for the lifetime of the scheduler instance.
- The scheduler owns task records and lifecycle transitions, including step accounting, completion/failure, cancellation, and confirmation pause/resume.
- A capability-based worker registry selects an exact-match worker deterministically by worker ID. The first executor is synchronous and sequential, even when the scheduler leases a batch of tasks; it does not claim parallel execution.
- Worker execution returns an output or a typed failure. A structured event-sink interface receives sequenced worker/task lifecycle events; the provided in-memory sink is not durable persistence.
- The in-process Worker contract remains available for trusted implementations. ProcessWorker launches one child process per request without invoking a shell, clears inherited environment variables, and passes only explicitly configured environment entries.
- The subprocess protocol is line-oriented SAKURA/1: request fields are UTF-8 hex encoded on stdin; the child returns one SAKURA/1 OK <hex-payload> or SAKURA/1 ERR <hex-code> <hex-message> record on stdout. Stdout is bounded and drained; stderr is drained with a fixed retained diagnostic cap. Wall-clock timeout kills and waits for the direct child.
- Process separation is not a security sandbox. Descendant processes may outlive the direct child; filesystem/network access, OS identity, syscall restrictions, CPU/RAM limits, and process-tree termination are not enforced. Do not register untrusted workers until those controls are designed and tested.
- The current WorkerExecutor remains synchronous and sequential. Scheduler-driven cancellation is not yet propagated into an in-flight child process.
- Persisted task state must be versioned.
- Every external model/tool adapter declares provider, model/version, license, data handling, and failure behavior.
- Media-generation adapters must return the generated artifact or a precise failure, not only a prompt or textual description.

## Resource model

Track CPU availability, system RAM, accelerator type, accelerator memory, and backend capabilities. Scheduling decisions must consider transfer cost and latency, not memory capacity alone. The first implementation should observe and report resources before attempting dynamic placement.

## Trust boundaries

- User input, repository content, downloaded files, tool output, and model output are untrusted.
- Tool execution is isolated where feasible.
- Secrets are injected at runtime and never committed.
- Destructive operations and external publication require approval.
- Security testing requires a declared target scope and authorization.
- Generated media records should retain model/tool provenance and relevant rights metadata.
- Adult-oriented creative profiles, if released, require effective age assurance and must not be available to minors.

## Initial repository layout

Keep the initial layout small:

```text
Sakura-Ai/
├── docs/
│   ├── MASTER_SPEC.md
│   ├── ARCHITECTURE.md
│   ├── ROADMAP.md
│   ├── decisions/
│   └── research/
├── research/
├── src/                 # added when the first executable core is specified
├── tests/               # added with executable behavior
├── AGENTS.md
├── AGENT_WORKLOG.md
├── Cargo.toml           # added with the first Rust workspace milestone
└── README.md
```

Do not create placeholder crates or modules before their interfaces and first tests are defined.


## Learning and training data architecture

Learning is a separate, offline-governed pipeline; runtime telemetry is not training data by default. The system separates (1) runtime telemetry/audit, (2) candidate trajectory preparation and governance, and (3) offline training/evaluation. Candidate trajectories must pass provenance, authorization/consent, license/rights, privacy/redaction, quality, deduplication, and split-leakage checks before publication. Unknown eligibility remains quarantined; redaction does not establish training rights. Only immutable, versioned published datasets may be consumed by training jobs. Online weight updates are explicitly out of scope. See [Learning Architecture](LEARNING_ARCHITECTURE.md) and [ADR-0003](decisions/ADR-0003-learning-data-governance.md). The initial fail-closed trajectory eligibility state machine and deterministic JSONL dataset builder are implemented in sakura-core. The builder returns in-memory Train/Validation/Test partitions and a manifest with SHA-256 checksums; it requires published-candidate examples, removes exact duplicates, and keeps groups within a single split. It trusts callers to supply content already reviewed and redacted; it does not persist datasets, ingest raw event-store records, or train a model. Latest code still requires verified CI.

## Tokenizer-model compatibility contract

The tokenizer adapter exposes a versioned identity, vocabulary size, vocabulary fingerprint, input/output byte limits, and token-count limit. A model advertises a `ModelTokenContract`; tokenizer initialization fails closed unless vocabulary size, tokenizer identity/version/fingerprint, and context limits are compatible. Runtime encode/decode calls validate input size, output size, token count, and token IDs. The interface does not select a tokenizer algorithm or implement a production vocabulary. Unicode normalization, pre-tokenization, special-token policy, unknown-token behavior, and training-corpus vocabulary construction must be specified by a concrete tokenizer implementation and versioned with its fingerprint.

## Byte-fallback BPE tokenizer

The sakura-core crate includes a deterministic byte-fallback BPE prototype. Token IDs 0–255 represent raw UTF-8 bytes; learned merge IDs are assigned in deterministic merge order. The fixed byte fallback preserves round-trip coverage for Persian, English, unseen scripts, and emoji without an unknown-token path. Pair-frequency ties use a stable lexical ordering, and the resulting merge table is SHA-256-bound into the tokenizer/model contract.

The current text policy is explicit and version-bound:
- Unicode normalization: none. Input code points and byte sequences are preserved exactly; Arabic/Persian Yeh and Kaf variants, ZWNJ versus spaces, diacritics, compatibility forms, and English casing are not silently rewritten.
- Pre-tokenization: whole-input. BPE runs over the complete UTF-8 byte stream; there are no word-boundary or whitespace segmentation rules.
- Special/reserved tokens: disabled. No token IDs are reserved for control markers, and user text cannot accidentally activate a special token.
- Unknown tokens: none; all valid UTF-8 input is representable through the byte fallback.

The policy is exposed through `ByteBpeTextPolicy` and included in the vocabulary fingerprint. The tokenizer identity is version `0.2.0`; artifact schema v2 persists the policy and rejects unsupported policy values. A future normalization or segmentation change must be an explicit versioned policy change and produce a different vocabulary fingerprint. If normalization is later introduced, the system must preserve original input separately whenever exact reconstruction is required.

This remains a research baseline, not a production tokenizer. The trainer repeatedly scans in-memory sequences for merge counts and is intended only for bounded prototype corpora. The vocabulary has not been trained/evaluated on a governed representative Persian/English corpus; no production compression, memory, throughput, or downstream language-quality claim is made.

## Byte-fallback BPE artifact format

The tokenizer is serialized as a bounded JSON envelope with schema version 2. Its payload stores tokenizer identity/version, runtime limits, explicit text policy, ordered merge pairs, and the vocabulary fingerprint; the envelope carries SHA-256 over the serialized payload. Loading rejects malformed/unknown-schema data, checksum mismatch, unknown fields, oversized artifacts/vocabularies, unsupported policy values, invalid merge references, and merge expansions exceeding the configured output limit. The loaded tokenizer reconstructs its expansion table and binding, preserving token IDs and model compatibility across process restarts.

The checksum detects accidental corruption; it is not a signature and does not authenticate the artifact's publisher. Artifacts must still come from a trusted source. The format is a prototype versioned data format, not a finalized cross-language interchange standard.

## Byte-fallback BPE artifact format

The tokenizer identity is `sakura.byte-bpe` version `0.2.0`; its bounded JSON artifact uses schema version 2. The payload stores tokenizer identity/version, runtime limits, the explicit Unicode text policy, ordered merge pairs, and the vocabulary fingerprint. The envelope carries a SHA-256 checksum over the serialized payload. Loading rejects malformed or unknown-schema data, checksum mismatch, unknown fields, oversized artifacts/vocabularies, unsupported policy values, invalid merge references, and merge expansions exceeding the configured output limit. The loaded tokenizer reconstructs its expansion table and binding, preserving token IDs and model compatibility across process restarts.

The checksum detects accidental corruption; it is not a signature and does not authenticate the artifact's publisher. Artifacts must still come from a trusted source. The format remains a prototype versioned data format, not a finalized cross-language interchange standard.


## Tokenizer evaluation protocol

Tokenizer evaluation is separated from model-quality evaluation. The evaluation API checks exact encode/decode round trips, counts UTF-8 bytes as the byte-fallback baseline, records BPE token counts and signed reduction, and reports aggregate plus per-language metrics. Duplicate sample IDs, empty metadata, tokenizer errors, and round-trip mismatches fail closed.

The current checked-in v0.1 fixture is synthetic and project-authored. Its train split alone is used to train the tokenizer; a disjoint held-out split is used for evaluation. Both files are hashed in the reproducible example report. This fixture is a harness smoke test, not a representative corpus. The example reports a short encode-throughput smoke measurement, which must not be interpreted as a benchmark-grade result. Peak memory is not measured yet.

No production tokenizer acceptance or language-understanding claim may be based on byte round trips or token-count reduction alone. F3 requires a representative, rights-cleared corpus, deduplication/contamination review, target-device memory measurement, and repeatable throughput measurements.
