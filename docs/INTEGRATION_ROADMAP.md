# Sakura AI — Brain–Embodiment Integration Roadmap

**Owner:** Integration & Runtime Architecture  
**Status:** INT-001 through INT-004 are implementation-verified; INT-005 has a bounded volatile session-context foundation. All current integration code passes full-workspace CI on `integration/int-003-current-base-v2`  
**Implementation base:** latest inspected `experiments/heart-007-gru` snapshot at branch creation; integration work is isolated on `integration/int-003-current-base-v2` and is not merged  
**Scope:** Connect the model, tokenizer, runtime, memory, specialist/tool system, and an external embodiment through explicit, testable contracts.

This roadmap is milestone-based. A component is integrated only when it is exercised through the real boundary with typed success/failure results and tests. A trait, mock, demo, or documentation entry alone does not count as a production integration.

## 1. Audit findings

| Area | What exists in the reviewed repository | Integration status |
|---|---|---|
| Core policy and runtime | Exact-capability policy evaluation, task lifecycle, FIFO scheduler, bounded plans/dependency graph, worker executor, permissioned Tool contract, event sink and append-only file event store | Partial foundation; execution is synchronous and sequential |
| Model boundary | Core `ModelBackend`, `ModelDescriptor`, `ModelRunner`; HEART-011 adapter returns the final-position 256-way logits and validates numeric conversion | Concrete adapter and integration tests exist on the isolated integration branch; no trained or accepted production backend |
| Heart/model research | HEART-001/002 tiny linear model and checkpoint proof; HEART-007/008 isolated algorithmic sequence experiments | Research artifacts only; HEART-008 is not accepted/promoted and is not a language model |
| Tokenizer | HEART-009 byte-level BPE plus a Core artifact-bound runner and a dedicated adapter crate; byte-only artifact is pinned by exact SHA-256 | Adapter and root-workspace coverage exist on the isolated integration branch; merged BPE remains incompatible with HEART-011's 256-token head |
| Vocabulary compatibility | Core checks exact tokenizer artifact digest, vocabulary, preprocessing profile and context; model-package verifier binds tokenizer and checkpoint digests | Implemented and tested on the isolated integration branch; artifact acceptance/freeze remains open |
| Memory | Durable runtime event log and governed learning-data pipeline | No user/session working-memory or retrieval service. Audit events and training datasets are not conversational memory |
| Embodiment | No embodiment module or observation/action contract is exported by `sakura-core` | Not implemented |
| Specialist/tool routing | Agent descriptors, bounded AgentPlan/AgentPlanGraph, dependency-aware scheduling, typed tools and subprocess worker adapter | Partial; no typed inter-step output binding, parallel worker pool, complete cancellation propagation, or OS sandbox |
| Resource management | Validated runtime limits and step budgets | No hardware discovery, measured placement, or enforced CPU/RAM/GPU resource orchestration |

### Important branch and evidence notes

- `main` currently does not contain the root Cargo workspace at the paths checked; its README is not an authoritative description of the latest executable implementation.
- `experiments/heart-007-gru` remains the active research baseline. The integration branch was created from its then-current HEAD; because the research branch may continue advancing, compare SHAs before opening or updating a PR. Do not silently rebase or overwrite newer research work.
- HEART-009's documented 17-test CI result applies to commit `7cabe67b929eff170f7e2ae69e7ef2e33904e8a4`. A later training-scaling benchmark change is recorded as pending fresh CI verification.
- HEART-008 failed its preregistered validation robustness gate and remains **NOT ACCEPTED / NOT PROMOTED**. It must not be used as Sakura's production brain.
- The HEART-011 adapter tests exercise deterministic fixed-seed logits and checkpoint persistence. They validate wiring and numeric contracts, not trained-model quality or natural-language capability.
- The remote repository was inspected through GitHub file/branch access. A local checkout, `git status`, and local Rust commands were not available during this audit.

## 2. Target integration flow

```text
User / Environment Input
        |
        v
Request Gateway -----> Policy & Permission Gate
        |                         |
        v                         v
Context Builder <---------- Memory Interfaces
        |
        v
Tokenizer + Model Package Validation
        |
        v
ModelRunner <------------- ModelBackend
        |
        v
Generation / Structured Output Decoder
        |
        v
Planner / AgentPlan
        |
        v
Policy-Gated Capability Router
        |
        +------> Tool Adapters
        |
        +------> Embodiment Adapter
                     |
                     v
              Observation / Action Result
                     |
                     v
          Event Store + Context Update
```

The model must never issue an unvalidated direct side effect. It proposes text, a structured plan, or a typed action intent; Core validates it, checks permissions and resource budgets, then delegates to the relevant adapter. The embodiment is a replaceable host boundary (for example, an avatar, desktop/UI agent, simulated actor, or later robotic platform), not a hard-coded assumption about one device.

## 3. Milestones

### INT-000 — Repository and integration audit
**Status: Complete**

Deliverables:
- Identify the actual development branch and distinguish research-only artifacts from Core code.
- Map existing policy, task, worker, model, tokenizer, event, and learning boundaries.
- Record missing runtime memory and embodiment interfaces.
- Document known branch and verification caveats.

Exit criteria: findings are traceable to repository files and do not overstate implementation status.

### INT-001 — Canonical cross-component contracts
**Status: Implemented and full-workspace CI-verified on the isolated integration branch.**
**Priority: First implementation milestone**

Define a small shared set of versioned contracts before adding adapters:
- `RequestEnvelope` / `ResponseEnvelope`: request ID, session ID, trace/correlation ID, schema version, payload and bounded metadata.
- Stable component/capability IDs and component descriptors.
- Typed, machine-readable errors that distinguish invalid input, policy denial, missing capability, resource exhaustion, timeout, cancellation, and adapter failure.
- Explicit budgets: input bytes, context tokens, output tokens, action count, wall-clock deadline and memory allowance.
- Cancellation and confirmation semantics propagated through every boundary.
- Provenance fields on model outputs, tool results and embodiment actions.

Use in-process Rust traits first. Do not introduce a message broker, async framework, plugin loader, or generic event bus until a measured requirement exists.

**Acceptance:** contract tests cover serialization/version rejection, malformed messages, unknown capabilities, cancellation, timeouts and budget exhaustion. Existing Core contracts remain backward-compatible or have a documented migration.

### INT-002 — Tokenizer packaging and vocabulary bridge
**Status: In progress — Core contract, HEART-009 adapter, and deterministic byte-only manifest implemented; artifact freeze/evaluation review pending.**
**Depends on:** INT-001

- Freeze and identify an accepted HEART-009 tokenizer artifact revision after its latest scaling-probe CI is verified.
- Define a reusable crate/package boundary without coupling the experiment harness to Core.
- Core exposes an artifact-bound `TokenizerBackend` / `TokenizerRunner` contract with SHA-256 verification, explicit preprocessing profile, vocabulary/context limits, and model-descriptor compatibility checks.
- Added `sakura-tokenizer-adapter`, a separate crate that wraps HEART-009 without making Core depend on the experiment. HEART-009 is now a member of the root workspace so its own tests run in workspace CI.
- Added `artifacts/tokenizers/heart009-byte-only-v1.json`, pinning the deterministic zero-merge 256-byte artifact, exact bytes, SHA-256, preprocessing profile, and initial HEART-011 limits.
- HEART-011 currently accepts only token IDs 0..=255; a HEART-009 BPE artifact with merges can emit IDs above 255. Initial Transformer wiring must therefore use a 256-entry byte-only artifact or wait until the Transformer vocabulary/output head is expanded and trained. Never silently truncate or remap token IDs.
- Add a model-package manifest containing tokenizer format version, exact serialized-artifact SHA-256, vocabulary size, preprocessing profile and model context limit.
- Implement a loader that rejects digest, format, profile and vocabulary mismatches before model weights are loaded.
- Preserve exact Persian/English UTF-8 round-trip; do not silently normalize Persian characters or treat byte token ID 0 as padding/BOS/EOS.
- Keep tokenization, special-token policy, prompt formatting and generation controls as separate versioned concerns.

**Acceptance:** the same tokenizer artifact produces identical IDs after save/load; a same-size but different tokenizer is rejected; all limits are enforced; Core integration tests use the exact artifact hash; the selected tokenizer vocabulary and context are compatible with the selected model descriptor. The deterministic byte-only adapter and its manifest now have CI coverage; review/freeze of the artifact remains pending.

### INT-003 — Model package and backend adapter
**Status: Implemented and full-workspace CI-verified on integration/int-003-current-base-v2; formal model acceptance remains open.**
**Depends on:** INT-001 and INT-002

- Added `crates/sakura-model-adapter`, a separate adapter crate depending on Core and the isolated HEART-011 prototype. Core remains independent of research experiments.
- `Heart011ModelAdapter` implements `ModelBackend`, reports vocabulary 256 and the configured context length, and exposes checkpoint import/export through HEART-011's versioned binary format.
- Added a HEART-011 checkpoint format with magic/version bytes, context length, fixed parameter ordering, little-endian f64 payloads, exact-length validation, and rejection of invalid context sizes, truncation, trailing bytes, and non-finite parameters.
- Added Core's `ModelPackageManifest` and `ModelPackage::verify`: validates schema version, required metadata, safe relative checkpoint path, exact checkpoint SHA-256, exact tokenizer-artifact SHA-256, model ID/version/vocabulary/context, and tokenizer ID/version/vocabulary/context.
- Added `TokenizerRunner::artifact_sha256()` so model packages bind to the exact tokenizer bytes that were already verified at runner construction.
- Integration tests cover actual checkpoint save/load equivalence, package-to-tokenizer/model binding, corrupted and truncated checkpoint rejection, unknown schema, unsafe paths, descriptor mismatch, and deterministic fixed-input logits. The package-format test fixture is pinned to the adapter's actual `SKH01101` checkpoint identifier.
- HEART-011 remains an untrained research prototype. Checkpoint integrity proves byte identity and safe structural parsing; it does not prove training quality, provenance of weights, or language capability. `ModelPackageStage` is descriptive metadata, not a promotion/authorization mechanism.
- Remaining before INT-003 closure: add provenance/training metadata and a reviewed acceptance/approval mechanism; decide whether the first checkpoint should be trained and accepted. No model is promoted by this integration role.

**Acceptance:** package metadata and exact checkpoint/tokenizer digests are validated before deserialization; model/tokenizer descriptors match; malformed or incompatible packages fail closed; checkpoint round-trip preserves fixed-input logits; no production capability is claimed from an untrained prototype.

### INT-004 — Inference and response pipeline
**Status: Initial bounded greedy pipeline implemented and full-workspace CI-verified; tokenizer-to-model adapter smoke tests and Core generation contracts pass. Prompt templates, EOS/stop tokens, sampling, streaming, and trained-model evaluation remain open.**
**Depends on:** INT-002 and INT-003

- Added Core `GenerationRunner`, composing the verified tokenizer and `ModelRunner` into a bounded next-token loop.
- The first path is deterministic greedy decoding with explicit output-token budget and context cap. It returns generated token IDs, decoded text, input token count, and a typed stop reason.
- Empty prompts, zero output budgets, model errors, tokenizer errors, and invalid generated UTF-8 bytes propagate as typed failures.
- No implicit BOS/EOS token, chat template, lossy UTF-8 replacement, sampling, or streaming behavior is assumed.
- This is a pipeline diagnostic only until a trained model is accepted.


Build the actual path around `ModelRunner`:
1. Validate request and context budgets.
2. Encode text with the bound tokenizer.
3. Invoke the selected backend.
4. Apply an explicit decoding/sampling policy.
5. Append generated token IDs until a declared stop condition or output budget.
6. Decode with the same tokenizer artifact.
7. Return typed output and inference provenance.

The current tokenizer has no special tokens, and `ModelRunner` performs one next-token step only. EOS, BOS, chat templates, turn boundaries, sampling, stop rules and streaming behavior must therefore be explicitly designed rather than assumed.

**Acceptance:** deterministic greedy smoke generation, bounded output, reproducible stop behavior, typed failure propagation, and Persian/English round-trip tests. This proves pipeline wiring, not language competence.

### INT-005 — Runtime context and memory bridge
**Status: Partial — bounded volatile session context implemented and CI-verified; durable user-approved memory and retrieval remain open.**
**Depends on:** INT-001 and INT-004

- Added Core SessionContext with a session ID, monotonic turn sequence, explicit roles, and bounded turn-count/content-byte retention. Oldest complete turns are evicted deterministically when limits are reached.
- Added session isolation and clear semantics. Clearing removes volatile turns but does not reuse sequence numbers.
- Added tokenizer-aware recent-context selection: keeps the newest complete turns that fit a caller-supplied token budget and rejects zero/oversized budgets.
- Tokenized turns remain structured. No implicit role tokens, separators, or chat template are invented; prompt formatting remains an explicit later contract.
- This is volatile working context only. It is not durable memory, semantic retrieval, user profile memory, or EventStore-backed conversation history.
- Keep the append-only EventStore as audit evidence; do not treat it as a semantic memory database.
- Durable user-approved memory still needs retention/deletion, provenance, privacy/redaction, and persistence/reload contracts.
- Keep the learning-data pipeline offline and separately governed; no automatic online weight updates.

**Verified:** 9 session-context contract tests pass, covering validation, exact text preservation, deterministic eviction, byte bounds, session isolation, sequence continuity, recent-turn token budgets, and zero/oversized budgets.

**Acceptance:** session isolation, deterministic context assembly, token-budget enforcement, persistence/reload tests for durable memory, and deletion/retention tests.

### INT-006 — Embodiment observation/action port
**Depends on:** INT-001; may be designed in parallel with INT-002–INT-004

Define the body as a replaceable adapter with two directions:

**Input to Sakura**
- `EmbodimentDescriptor`: adapter ID/version, supported observation schemas and capabilities.
- `Observation`: timestamp/sequence, source, environment state and bounded payload.
- Observations are untrusted input and must be size/schema validated.

**Output from Sakura**
- `ActionIntent`: action ID, capability ID, typed parameters, preconditions, deadline and idempotency key.
- `ActionResult`: accepted/rejected/completed/failed status, observed effect and typed failure.
- `EmbodimentAdapter`: describe, observe and execute operations; actual method shape is finalized in INT-001.

Execution rules:
- Model output is only a proposal; Core performs policy, authorization, capability and budget checks before execution.
- Require confirmation for destructive, externally visible or otherwise high-impact actions.
- Enforce per-action timeout, rate/count limits, cancellation and duplicate-action protection.
- Return the actual result to Core so the next context update is grounded in observed state rather than the model's claim.

Start with a deterministic mock/simulated embodiment. Add a real avatar/UI/desktop/robot adapter only when its target and allowed action surface are specified.

**Acceptance:** unauthorized actions never reach the adapter; malformed observations/actions are rejected; duplicate actions are not repeated; failures/timeouts/cancellation are surfaced; results are correlated to the originating request.

### INT-007 — Planner, specialist and tool orchestration
**Depends on:** INT-004 and INT-006

- Connect model-produced structured plans to the existing AgentPlan/AgentPlanGraph and policy-gated WorkerExecutor.
- Add explicit, typed, size-bounded output bindings so dependent steps can consume validated results from prerequisite steps.
- Define idempotency/retry behavior before retries or parallel execution.
- Propagate cancellation and deadlines through scheduler, worker process and embodiment action.
- Keep tool and embodiment capabilities separately declared and permissioned.
- Add sandboxing and process-tree/resource controls before untrusted subprocess tools are allowed.

**Acceptance:** an end-to-end multi-step task uses real typed outputs, respects prerequisite ordering, never executes denied steps, and records each handoff/result durably.

### INT-008 — End-to-end integration and hardening
**Depends on:** INT-002 through INT-007

Test the complete loop:
- Persian/English user input → tokenizer → accepted model backend → bounded response.
- User input plus permitted memory retrieval → context assembly → inference.
- Model proposal → planner → policy gate → mock embodiment action.
- Observation/result → event audit → next request context.
- Negative cases: incompatible model/tokenizer, invalid logits, policy denial, missing permission, unknown action, oversized input/output, timeout, cancellation, adapter failure and corrupted persistence.

Measure on declared target hardware: cold/warm latency, peak RSS, tokenizer throughput, inference throughput, event-store overhead and memory growth. Hosted x86_64 CI numbers are not mobile/ARM performance evidence.

**Acceptance:** repeatable CI, documented failure behavior, no silent side effects, resource bounds demonstrated on the declared baseline, and a handoff report listing remaining limitations.

## 4. Dependency order and parallel work

```text
INT-000 Audit (complete)
        |
INT-001 Shared contracts
   |             |
INT-002 Tokenizer  INT-006 Embodiment contract design
   |
INT-003 Model package/backend
   |
INT-004 Inference/response pipeline
   |
INT-005 Memory/context bridge
   |             |
   +------ INT-007 Planner/tool/body orchestration
                    |
                INT-008 E2E hardening
```

The embodiment contract can be designed while the tokenizer/model package is being stabilized, but a real body adapter must wait for the shared action, permission and cancellation contracts. The Brain owner remains responsible for model research and acceptance; this integration role owns adapters and end-to-end wiring, not model promotion.

## 5. Immediate next task

**Next: INT-003 provenance/acceptance gate + INT-004 hardening.** Add auditable training provenance and a reviewed model-acceptance record to the package, then evaluate a real trained checkpoint. Extend the diagnostic generation path with explicit stop-token policy, request-level provenance, and controlled resource benchmarks. HEART-011 remains untrained; its checkpoint and generation tests do not imply language capability.

## 6. Out of scope for this role

- Training or promoting a model, changing HEART-008 acceptance, or accessing reserved final-test data.
- Rewriting the Brain owner's research experiments.
- Replacing the learning-data governance pipeline or modifying its authority/publication internals as a shortcut.
- Assuming a specific physical robot, avatar, operating system or device before its target interface is defined.
- Introducing dependencies, async runtimes, IPC or dynamic plugin loading without a measured need and an ADR.
