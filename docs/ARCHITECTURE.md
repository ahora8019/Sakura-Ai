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
- Workers still execute in the host process with no sandbox or isolation. Do not register untrusted worker implementations until process isolation and permission enforcement are added.
- Process isolation, child-process lifecycle management, enforced wall-clock timeouts, and cancellation-aware termination remain outstanding.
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
