# Sakura AI — Brain–Embodiment Integration Roadmap

**Owner:** Integration & Runtime Architecture  
**Status:** INT-001–INT-004 integration paths implemented; INT-005 ephemeral session working-memory foundation added and CI-verified on `integration/int-004-merge-ready`  
**Implementation base:** current `experiments/heart-007-gru`; integration work is isolated on `integration/int-004-merge-ready`  
**Scope:** Connect the model, tokenizer, runtime, memory, specialist/tool system, and an external embodiment through explicit, testable contracts.

This roadmap is milestone-based. A component is integrated only when it is exercised through the real boundary with typed success/failure results and tests. A trait, mock, demo, or documentation entry alone does not count as a production integration.

## 1. Audit findings

| Area | What exists in the reviewed repository | Integration status |
|---|---|---|
| Core policy and runtime | Exact-capability policy evaluation, task lifecycle, FIFO scheduler, bounded plans/dependency graph, worker executor, permissioned Tool contract, event sink and append-only file event store | Partial foundation; execution is synchronous and sequential |
| Model boundary | Core `ModelBackend`/`ModelRunner`, HEART-011 diagnostic adapter, versioned checkpoint import/export, and model-package integrity verification | Real forward-pass and bounded generation paths are tested; no trained/accepted production backend exists |
| Heart/model research | HEART-001/002 tiny linear model and checkpoint proof; HEART-007/008 isolated algorithmic sequence experiments | Research artifacts only; HEART-008 is not accepted/promoted and is not a language model |
| Tokenizer | HEART-009 package, Core `TokenizerRunner`, separate HEART-009 adapter, and pinned 256-byte artifact | Workspace-integrated; exact artifact SHA-256 and model vocabulary/context compatibility are enforced |
| Vocabulary compatibility | Core tokenizer and model package contracts bind exact artifact digest, vocabulary, context, and model identity | Enforced before checkpoint deserialization; merged BPE remains incompatible with the current 256-token HEART-011 head |
| Memory | Durable runtime event log and governed learning-data pipeline | No user/session working-memory or retrieval service. Audit events and training datasets are not conversational memory |
| Embodiment | No embodiment module or observation/action contract is exported by `sakura-core` | Not implemented |
| Specialist/tool routing | Agent descriptors, bounded AgentPlan/AgentPlanGraph, dependency-aware scheduling, typed tools and subprocess worker adapter | Partial; no typed inter-step output binding, parallel worker pool, complete cancellation propagation, or OS sandbox |
| Resource management | Validated runtime limits and step budgets | No hardware discovery, measured placement, or enforced CPU/RAM/GPU resource orchestration |

### Important branch and evidence notes

- `main` currently does not contain the root Cargo workspace at the paths checked; its README is not an authoritative description of the latest executable implementation.
- `experiments/heart-007-gru` contains the newer Core contracts and the HEART-009 experiment. `milestones/heart-005` contains an earlier Core snapshot and should not be treated as the latest integration base.
- HEART-009's documented 17-test CI result applies to commit `7cabe67b929eff170f7e2ae69e7ef2e33904e8a4`. A later training-scaling benchmark change is recorded as pending fresh CI verification.
- HEART-008 failed its preregistered validation robustness gate and remains **NOT ACCEPTED / NOT PROMOTED**. It must not be used as Sakura's production brain.
- The model backend tests currently exercise a fixed test backend. They validate the Core boundary, not a trained model.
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
**Status: Implemented; CI-verified on the synchronized integration branch.**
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
**Status: In progress — package integrity checks, checkpoint persistence, and the concrete HEART-011 Core adapter are implemented; CI is being repaired after bringing the research crate into the root workspace. Formal model acceptance remains open.**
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
**Status: Initial bounded greedy pipeline implemented and covered by adapter-level integration tests. Prompt templates, EOS/stop tokens, sampling, streaming, and trained-model evaluation remain open.**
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
**Status: Initial ephemeral session-memory foundation implemented and CI-verified; prompt assembly, retrieval, durable memory, and retention controls remain open.**
**Depends on:** INT-001 and INT-004

- Added Core `SessionMemory` as a bounded, ephemeral per-session working-memory container.
- Each turn carries a monotonic sequence, explicit role, UTF-8 content, and component/model provenance.
- Enforces maximum turn count, total content bytes, and per-turn bytes. When capacity is reached, it evicts oldest whole turns; oversized turns are rejected without mutating state.
- Session snapshots preserve order and account for content bytes. Clearing a session removes its content but does not reset sequence numbers.
- Added tests for deterministic ordering, provenance preservation, count/byte eviction, oversized-turn atomic rejection, sequence continuity after clear, and session isolation.
- This is not durable storage, semantic retrieval, a cross-session profile, or a prompt template. It deliberately does not persist user content or build model prompts yet.

**Remaining:** define explicit consent/retention/deletion rules for durable memory, bounded retrieval interfaces, and a versioned prompt-template/context-assembly contract before connecting history to model input.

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

**Next: INT-005 context assembly + INT-006 embodiment contract.** Define a versioned prompt/context format, retrieval budgets, and consent/retention controls without silently persisting user content. In parallel, specify typed observation/action contracts and cancellation/confirmation boundaries for an external embodiment. Keep HEART-011 diagnostic-only until training provenance and model acceptance are reviewed.

## 6. Out of scope for this role

- Training or promoting a model, changing HEART-008 acceptance, or accessing reserved final-test data.
- Rewriting the Brain owner's research experiments.
- Replacing the learning-data governance pipeline or modifying its authority/publication internals as a shortcut.
- Assuming a specific physical robot, avatar, operating system or device before its target interface is defined.
- Introducing dependencies, async runtimes, IPC or dynamic plugin loading without a measured need and an ADR.
