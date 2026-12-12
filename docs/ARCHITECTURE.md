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

## Core error contract

Core errors use stable machine-readable identifiers through `code()`. Their public `Display` representation is the stable code, not an arbitrary diagnostic string. This keeps logs and integrations predictable and avoids accidentally exposing filesystem paths, user content, prompts, tool output, or secrets through generic error formatting.

All public Core error types at this revision implement `std::fmt::Display` and `std::error::Error`, and expose a stable machine-readable `code()`: `ToolError`, `ConfigError`, `TaskError`, `EventStoreError`, `DatasetError`, `DatasetStoreError`, `DatasetImportError`, `DatasetQualityError`, `LearningError`, `PublishedTrajectoryError`, `ProvenanceResolutionError`, `AuthorityStoreError`, `ReviewerAuthError`, `ProvenanceRegistryError`, `SourceAuthorityError`, `TrustedPublicationError`, `SchedulerError`, `WorkerRegistryError`, and `WorkerFailure`.

The public `Display` representation is the stable code, not an arbitrary diagnostic string. This keeps generic logs and integrations predictable and avoids accidentally exposing filesystem paths, user content, prompts, tool output, or secrets through generic error formatting. Wrapper errors expose retained typed causes through `Error::source()`: `SchedulerError`, `AuthorityStoreError`, `DatasetImportError`, `DatasetQualityError`, and `TrustedPublicationError`. An error must not claim a source cause that it has discarded. In particular, `EventStoreError` keeps its existing diagnostic accessor but its public display remains the stable code; it does not pretend to retain the original I/O error.

No custom error trait or dependency was added. Error codes are compatibility identifiers and must not be changed casually.


## Structured telemetry and redaction boundary

The Core structured telemetry contract is backend-neutral and dependency-free. `StructuredLogRecord` contains a stable static event code and static field keys with scalar-only values (unsigned integer, signed integer, or boolean). It intentionally has no arbitrary string field, so prompts, user content, tool inputs/outputs, secrets, and free-form diagnostics cannot be copied into this telemetry record through the typed API. The configured `LogLevel` is applied before a record reaches a sink. The in-memory sink is for tests and local diagnostics; production exporters remain host adapters and must preserve the same allowlist.

This telemetry stream is distinct from `RuntimeEvent` and `FileEventStore`. Runtime events currently retain task identifiers and a free-form detail string for lifecycle/audit compatibility; they are not automatically sanitized and must not be treated as safe diagnostic logs or training data. A host must not forward those payload-bearing events to general-purpose logs without an explicit reviewed redaction/allowlist adapter. No tracing/logging dependency or external exporter is introduced in this milestone.


## Persisted event-log format compatibility

New `FileEventStore` appends use a per-record schema prefix: `1|sequence|kind|hex(task_id UTF-8)|hex(detail UTF-8)`. The prior four-field versionless record is treated as legacy version 0 and remains readable. A legacy log may contain legacy records followed by version-1 records after a new append; readers accept this mixed sequence while preserving the existing contiguous event-sequence invariant. Unknown explicit versions fail closed with `event_store.unsupported_version`; malformed records continue to fail closed. No in-place rewrite or automatic migration of existing event files occurs.


## Payload-bound redaction review receipt

The trusted publication path now accepts a separate `RedactionReviewEvidence` resolved by the host-provided `RedactionReviewResolver`. A receipt binds its opaque reference, reviewer, trajectory, task, source, isolation group, redaction policy ID/version, approval decision, and SHA-256 digest of the post-redaction input/target payload. `TrustedPublicationService` recomputes the digest from the exact payload supplied for publication and checks every binding before provenance registration. Missing resolver/receipt, denied review, or any mismatch fails closed.

This is an API-level trust boundary, not a built-in PII detector or a cryptographic authority implementation. The resolver must return canonical durable evidence from a host-controlled store. The current integration fixtures use in-memory resolvers only; authenticated receipt recording, append-only persistence, revocation, and schema migration are still pending. Production ingestion remains disabled.

**Remaining bypass:** the legacy public `TrainingExample::from_published` API still accepts arbitrary caller-provided strings after checking only the candidate lifecycle status. It is not equivalent to the trusted publication path. L0-C cannot exit until dataset construction is changed to consume provenance-resolved, digest-bound published payloads (or the legacy bypass is made inaccessible).
