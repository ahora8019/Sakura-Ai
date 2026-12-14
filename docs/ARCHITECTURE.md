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

A refusal must identify its actual reason. The system must distinguish policy denial from missing capability, unavailable resources, missing authorization, and technical/provider failure. Core policy evaluation must not be delegated to a third-party model provider. When a request is allowed and feasible, the runtime should execute it rather than return instructions in place of the requested result. The initial `CapabilityPolicy` implementation uses exact, disjoint allow/confirmation/deny capability lists and defaults unknown capabilities to deny. It is intentionally only a capability-level gate; it does not replace content-aware legal/consent/security evaluation or Tool permission scopes.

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

- The Agent contract includes deterministic plan production. An `AgentPlan` carries the producing agent ID/version and up to 32 bounded `AgentStep` entries; each step contains a unique task ID, a nonzero step budget, and one `WorkerRequest`. `AgentPlanGraph` adds explicit prerequisite edges. `AgentExecutor` validates all step IDs and dependency edges, rejecting missing references, self-edges, duplicate edges, and cycles before atomically submitting the complete plan. Scheduler dispatches only steps whose prerequisites are Completed; queued dependents of Failed/Cancelled steps are failed transitively, while independent ready steps continue. The executor policy-preflights only dependency-ready steps, so blocked steps do not consume execution slots or reach workers before their prerequisites succeed.
- Dependency-aware plans still use synchronous, sequential WorkerExecutor execution. Inter-step output binding is not implemented: later requests retain their declared inputs and cannot consume typed outputs from prior steps. Conditional branches, retries/recovery, durable plan persistence/replay, and a parallel worker pool also remain outstanding.
- Worker execution returns an output or a typed failure. A structured event-sink interface receives sequenced worker/task lifecycle events; the provided in-memory sink is not durable persistence.
- `EventSink` is fallible and owns sequence allocation. Both the in-memory sink and `FileEventStore` implement it; the file store resumes sequence numbers after reopen. Policy-evaluation and worker-start events must persist before a worker can run. If terminal audit persistence fails after worker execution, the task remains in its actual terminal state and the executor returns an explicit no-auto-retry error, avoiding duplicate side effects.
- Worker dispatch requires an explicit `PolicyEvaluator`; there is no policy-free executor entry point. The executor preflights queued requests in FIFO order before Scheduler dispatch or execution-slot leasing, persisting each `PolicyEvaluated` event first. Denied, malformed, missing-request, missing-worker, and unsupported-constrained requests fail while still queued; confirmation-required requests transition directly from Queued to AwaitingConfirmation. Only requests that pass policy and exact worker-capability matching consume available dispatch slots. The executor scans only until those slots are filled, preserving FIFO order without transiently marking blocked tasks Running. Invalid decisions fail closed. Non-empty `allow_with_constraints` decisions are rejected until the runtime can carry and enforce those constraints; they are never silently treated as unrestricted allow.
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

## Backend-neutral model inference boundary

`ModelBackend` is the version-neutral boundary between Sakura Core and any learned model. A backend advertises a stable model ID/version, vocabulary size, and maximum context length, then accepts token IDs and returns next-token logits. `ModelRunner` validates descriptors, non-empty inputs, context bounds, vocabulary bounds, logit width, and finite values before exposing the predicted token ID. Tokenization, sampling/decoding, training, checkpoint persistence, and device placement intentionally remain separate concerns. This contract does not certify any current model as capable or production-ready. In particular, the existing `HeartTrainer` is a tiny deterministic training worker, not an implementation of this inference interface; HEART-008 remains an isolated, unaccepted research candidate.
