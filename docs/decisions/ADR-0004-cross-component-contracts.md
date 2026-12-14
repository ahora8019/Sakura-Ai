# ADR-0004: Versioned Cross-Component Contracts

- **Status:** Proposed for review
- **Date:** 2026-12-14
- **Decision owners:** Product Owner and Integration & Runtime Architecture
- **Related:** `docs/INTEGRATION_ROADMAP.md`, `docs/ARCHITECTURE.md`, `docs/MASTER_SPEC.md`

## Context

Sakura Core already exposes separate contracts for workers, tools, agents, and model inference. The tokenizer remains an isolated experiment, and no common request/response boundary connects model inference, runtime context, tools, or an embodiment adapter. Adding adapters before agreeing on identity, versioning, failure, resource, cancellation, and provenance semantics would create incompatible interfaces and make end-to-end behavior difficult to audit.

The first integration step must therefore establish a small in-process contract. It must not assume a network protocol, message broker, asynchronous runtime, dynamic plugin loader, or a particular embodiment.

## Decision

### 1. Envelope and identity

Every cross-component operation uses a typed request and response envelope. The Rust representation may be generic over the domain payload; serialization is an adapter concern.

A request envelope carries:

- `contract_version`: explicit major and minor integers.
- `request_id`: stable unique identifier for this operation.
- `session_id`: stable identifier for the owning interaction/session.
- `trace_id`: correlation identifier shared by all derived operations.
- `source_component` and `target_component`: stable component IDs.
- `capability_id`: exact capability requested; never inferred from display text.
- `deadline_unix_ms`: optional absolute deadline for serialized handoffs. In-process code should convert it to a monotonic deadline before execution.
- `budget`: explicit resource and action limits.
- `payload`: typed domain input.

A response envelope carries the same contract version and correlation identifiers, the responding component identity, a typed success payload or a structured error, and provenance for the result. A response must never claim success before the underlying operation has completed and its result has been validated.

A child operation receives a new `request_id`, while retaining the parent `trace_id` and recording its parent request ID in bounded provenance metadata. IDs are opaque strings at the boundary; their generation strategy is not part of this ADR.

### 2. Version compatibility

- Unknown major versions are rejected before payload execution.
- A component may accept a documented range of minor versions within the same major version.
- Additive optional fields may be introduced in a minor version only when older readers can safely ignore them.
- Removing, renaming, or changing the meaning of a field requires a major version change.
- Missing required fields, malformed payloads, and unsupported versions fail closed.
- Each adapter declares the contract versions it supports; compatibility must not be guessed from component names or package versions.

### 3. Typed failures

Boundary errors use stable machine-readable codes and a structured category. The initial categories are:

- `invalid_input`
- `unsupported_version`
- `policy_denied`
- `confirmation_required`
- `missing_capability`
- `resource_exhausted`
- `deadline_exceeded`
- `cancelled`
- `adapter_failure`
- `integrity_failure`

An error may include a bounded, non-secret diagnostic message and a retryability classification. Human-readable messages are diagnostic only; callers branch on stable codes. Policy denial, missing capability, resource exhaustion, and adapter failure must remain distinguishable. Errors must not include credentials, private payloads, or unbounded backend output.

### 4. Budgets

A request carries explicit upper bounds for:

- input bytes;
- context tokens;
- output tokens;
- action count;
- wall-clock duration;
- memory bytes.

A component may reduce a received budget for a child operation, but may not increase it. Missing limits are not interpreted as unlimited: each entry point must apply documented safe defaults or reject the request. Budget exhaustion returns `resource_exhausted`; deadline expiry returns `deadline_exceeded`.

The first implementation is accounting and admission control at the in-process boundary. This ADR does not claim operating-system enforcement of memory or CPU limits.

### 5. Cancellation and confirmation

Cancellation is cooperative and correlated to the originating request. Every long-running adapter must check cancellation at documented safe points and return `cancelled` when it stops. Cancellation does not imply rollback of an already-completed external side effect.

A request requiring confirmation is paused before the side effect. Confirmation must be bound to the exact request/action identity and relevant parameters; it cannot authorize a different or subsequently modified action. Destructive or externally visible actions remain subject to the existing policy and permission gates.

### 6. Provenance

A successful model, tool, or embodiment result carries bounded provenance fields sufficient to identify:

- producing component ID and version;
- operation/request and trace IDs;
- model ID/version and checkpoint digest, when a model was used;
- tokenizer artifact digest and format version, when tokenization was used;
- policy version and capability ID for an authorized action;
- source artifact/result digest when integrity verification applies.

Unavailable fields are omitted, not fabricated. Provenance is evidence about the execution path; it does not by itself establish that a model is accepted or that an action was authorized.

### 7. Implementation boundary

Implement the first version as Rust types and traits inside the existing workspace, reusing current dependencies where possible. Keep domain payloads strongly typed. Do not introduce IPC, a broker, a new async runtime, a generic plugin framework, or a new dependency for this milestone.

Existing `WorkerRequest`, `ModelBackend`, `ModelRunner`, and policy contracts remain in place. INT-001 adds a common outer boundary; it does not rewrite model training, governance stores, publication, dataset quality, or dataset import.

## Consequences

- Tokenizer, model, memory, tool, and embodiment adapters will share identity, correlation, failure, budget, cancellation, and provenance semantics.
- The first implementation can be tested without a running model or physical embodiment.
- Callers must explicitly handle typed failures and version negotiation.
- Resource limits are only as strong as each adapter's enforcement; OS-level enforcement remains a separate hardening task.
- Cancellation is cooperative and cannot reverse completed external side effects.
- A contract type or mock alone does not count as end-to-end integration.

## Acceptance criteria for INT-001

1. Valid current-version envelopes serialize and deserialize deterministically.
2. Unknown major versions and malformed required fields are rejected before payload execution.
3. Correlation IDs survive request/response and parent/child handoffs.
4. Every initial error category has a stable code and is distinguishable by callers.
5. Child budgets never exceed parent budgets; exhausted budgets fail with the correct typed error.
6. Deadline and cancellation behavior is testable with deterministic in-process adapters.
7. Provenance fields are preserved when present and omitted when unavailable.
8. Existing workspace tests remain green; no governance or model-promotion status changes.

## Rejected alternatives

- **Merge all branches directly into `main`:** rejected because the active research line and the foundation line have substantial divergent histories and need a reviewable integration path.
- **Start with a network protocol or message broker:** rejected because no measured multi-process requirement exists yet.
- **Let each adapter invent its own envelope and error format:** rejected because it would preserve the current integration fragmentation.
- **Treat the EventStore as conversational memory:** rejected because audit persistence and semantic/session memory have different semantics and retention requirements.
