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
| Media adapters | Image/audio/video/animation model and editor interfaces | Separate adapters after feasibility review |
| Specialists | Domain workflows, tools, evaluation | Independently versioned modules |

## Request lifecycle

1. Receive a user goal and explicit constraints.
2. Parse intent and modality; define completion criteria.
3. Resolve the active Product-Owner-approved policy profile.
4. Evaluate legal, consent, privacy, security, rights, and permission constraints.
5. Check specialist/tool availability, licenses, and resource budgets.
6. Build a bounded plan and request confirmation where required.
7. Execute approved tools and collect outputs.
8. Validate results against acceptance criteria and record provenance.
9. Return a concise report with evidence, failures, and remaining work.

## Policy decision contract

The policy engine should return a structured decision: allow, allow_with_constraints, needs_confirmation, or deny. Each result includes a stable reason code, policy version, and optional constraints. Product preferences are configurable; legal, consent, privacy, security, and rights constraints are not overridden by a creative profile. Core policy evaluation must not be delegated to a third-party model provider.

## Module contracts

- Prefer typed Rust interfaces and explicit error types.
- Avoid circular dependencies between specialist modules and core.
- Core owns policy and authorization; specialists cannot grant themselves permissions.
- Tool adapters declare required permissions and side effects.
- Long-running work must support cancellation and bounded retries.
- Persisted task state must be versioned.
- Every external model/tool adapter declares provider, model/version, license, data handling, and failure behavior.

## Resource model

Track CPU availability, system RAM, accelerator type, accelerator memory, and backend capabilities. Scheduling decisions must consider transfer cost and latency, not memory capacity alone. The first implementation should observe and report resources before attempting dynamic placement.

## Trust boundaries

- User input, repository content, downloaded files, tool output, and model output are untrusted.
- Tool execution is isolated where feasible.
- Secrets are injected at runtime and never committed.
- Destructive operations and external publication require approval.
- Security testing requires a declared target scope and authorization.
- Generated media records should retain model/tool provenance and relevant rights metadata.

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
