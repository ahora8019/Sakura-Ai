# Sakura AI — Five-Stage Delivery Execution Plan

**Date:** 2026-12-15  
**Working branch:** `integration/runtime-step-output-binding`  
**Integration baseline:** `integration/int-003-current-base-v2` at `04af4dcfa2522670610ccf711fb4cca7b4531f60`  
**Authority:** The Product Owner retains final approval for merges, releases, model promotion, and security-sensitive scope.

This document records the concrete progress from the five-stage delivery plan. Statuses distinguish implementation from verification and product acceptance.

## Executive status

| Stage | Status | Evidence / remaining gate |
|---|---|---|
| 1. Stabilize integration | In progress | PR #7 is the current integration candidate; it is 37 commits ahead and 0 behind the inspected HEART-007 base. It remains Draft pending review. |
| 2. Harden Core contracts | Implemented on this branch; CI pending | Added request-size enforcement for subprocess workers and portable checkpoint path validation, with regression tests committed before implementation. |
| 3. Prepare controlled main migration | Migration strategy defined; execution gated | Direct comparison reports 1,252 commits ahead and 3 behind relative to `main`; a direct PR from the research-derived branch would import an unsuitable history. |
| 4. Advance model development | Research gates clarified; model acceptance blocked | HEART-011 is an untrained research prototype. Mini-batch training, full composed gradient parity, representative corpus evaluation, and target-device measurements remain open. |
| 5. Advance Runtime | Cooperative direct-child cancellation, bounded text step-output binding, and explicit role-aware prompt formatting implemented; CI pending on PR #13 | Step outputs are opt-in, dependency-bound, and capped at 32 KiB each / 1 MiB retained total. Prompt templates explicitly encode all four roles and a generation prefix within the model token budget. Process-tree termination, OS sandboxing, durable memory, hardware admission, and end-to-end execution remain open. |

## Stage 1 — Stabilize integration

### Current evidence
- Active candidate: [PR #7](https://github.com/ahora8019/Sakura-Ai/pull/7), head `integration/int-003-current-base-v2`.
- Inspected base: `experiments/heart-007-gru` at `5a833227ceb9aa2d628bf2ba90f61a93399c2961`.
- At the inspected snapshot, the candidate was 37 commits ahead and 0 behind that base.
- GitHub Actions run `49412384410` passed on the pre-hardening PR #7 head `04af4dcfa2522670610ccf711fb4cca7b4531f60`.
- PR #6 points at the older `integration/int-004-merge-ready` snapshot and overlaps the same integration scope. It is not a second independent release candidate.

### Decisions
- Use PR #7 as the canonical integration review target.
- Do not merge both PR #6 and PR #7.
- Keep research experiments isolated from production Core dependencies through adapter crates.
- Recheck the upstream HEART-007 head immediately before any integration merge; do not silently rebase or force-push.

### Exit criteria
- Code review of integration contracts and adapters completed.
- The latest candidate is 0 commits behind its chosen research base, or has an explicitly reviewed reconciliation.
- Full workspace CI passes on the exact candidate SHA.
- Product Owner approves the merge.

## Stage 2 — Harden Core contracts

### Changes made on this branch
1. `ProcessWorker` now has a configurable combined request-byte limit. The default is 1 MiB. It checks capability plus input UTF-8 byte lengths before hex encoding and process creation, returning `worker_process.input_too_large` on overflow or excess.
2. Model-package checkpoint paths now reject portable-path hazards across host platforms: drive/stream colons, Windows-invalid characters, control characters, trailing dots/spaces, traversal components, and reserved Windows device names.
3. SessionContext now rejects session IDs longer than the 128-byte cross-component identity limit. Regression tests cover oversized session IDs, over-limit process requests, and platform-specific unsafe checkpoint paths.

### TDD sequence
- Regression tests were committed before the implementation.
- Implementation commits followed the test commits.
- CI on this branch is the required verification; no local Cargo run is claimed.

### Exit criteria
- New regression tests pass in CI.
- Existing workspace formatting, Clippy with warnings denied, and all tests pass on the same SHA.
- The Core review confirms no behavior regression for existing worker protocol or valid package paths.

## Stage 3 — Prepare a controlled migration to main

### Current problem
The inspected comparison from `main` to this research-derived delivery line reports:
- 1,252 commits ahead from the integration side.
- 3 commits behind relative to `main`.
- A large source-tree delta, including Core, experiments, workflows, data fixtures, tests, and documentation.

A direct PR from the research-derived branch to `main` would therefore carry a noisy and misleading history. This does not mean the code tree must be discarded; it means the branch ancestry is not a suitable release mechanism.

### Recommended migration method
1. Complete review and integration of PR #7 against the chosen HEART-007 research base.
2. Freeze the exact reviewed source tree and record its SHA.
3. Create a release-candidate branch whose parent is the then-current `main` commit.
4. Reuse the reviewed source tree in one clearly described snapshot commit, while reconciling the current public README and preserving `main`-only documentation changes where appropriate.
5. Open a Draft PR from that clean release-candidate branch to `main`; run all checks there.
6. Merge only after Product Owner approval.

This preserves the research history on its research branches and avoids importing more than a thousand commits into the public default branch. No main-branch ref has been changed by this task.

### Exit criteria
- Reviewed source tree is frozen.
- Candidate commit has `main` as its parent and a transparent message explaining the snapshot.
- README, visibility badges, roadmap, and release status agree with the actual code.
- Full CI passes on the release candidate.
- Product Owner approves the PR.

## Stage 4 — Advance the model

### Current HEART-011 status
HEART-011 is a one-block decoder-only Transformer research implementation with a 256-byte vocabulary and 70,080 trainable scalar parameters at its default configuration. It has a dependency-free training path and checkpoint serialization, but it is not a trained or useful natural-language model.

### Completed in this delivery batch
- Added `DecoderTrainer::train_batch` with true gradient accumulation: every sequence is evaluated at the same pre-update parameters, gradients are normalized over the total predicted-token count, and exactly one transactional AdamW update is applied per batch.
- Kept `train_step` as a compatibility wrapper around a one-sequence batch.
- Added regression coverage for token-weighted batch loss, one-update semantics, duplicate-sequence parity, empty batches, and rollback when a later sequence fails.
- Batch processing is sequential and does not pad or concatenate independent sequences, so attention and positional indices remain isolated per sequence.
- Added a composed finite-difference test spanning token/position embedding lookup, both FFN layers, layer normalization, and the output head. It checks every parameter in the embedding tables, FFN weights/biases, and output weights/biases against numerical gradients.
- Added a versioned training checkpoint that stores model weights, optimizer configuration, all first/second AdamW moments across 12 parameter groups, and the shared trainer/optimizer step. Restore validates format, exact group lengths, finite values, consistent steps, truncation, and trailing data.
- Added round-trip/resume coverage: after restoring, the next batch produces the same loss, model weights, trainer step, and serialized optimizer state as uninterrupted training. Corrupted moments and malformed containers are rejected.
- Added a full decoder finite-difference test covering token/position embeddings → initial LayerNorm → causal multi-head attention (Q/K/V/O) → residual → FFN → final LayerNorm/output head. It compares all 12 trainable parameter groups against numerical gradients.
- GitHub Actions run 49444661936 passed formatting, Clippy, and full workspace tests on code commit 33711ed0cf0d43f291cc8dbed65e5ce326f70c75; the HEART-011 decoder contract suite passed 43/43 tests.
- PR #16 additionally checks selected Q/K/V/O gradients from the shared `decoder_sequence_gradients` function used by `DecoderTrainer::train_batch`, against the complete decoder loss. This complements the independent all-parameter test and verifies the trainer's actual gradient helper.

### Remaining research gates
- Approve and document a representative, rights-cleared Persian/English corpus; synthetic fixtures cannot establish language quality.
- Persist corpus identity/license, split hashes, shuffle seed, and data-loader position as a run manifest so interrupted runs can restore the same data order.
- Run reproducible held-out next-token evaluations with seeds, data splits, and baselines.
- Compare HEART-011 and GRU-24 with an identical workload and hardware protocol.
- Measure RAM, latency, throughput, and thermal/resource behavior on the declared target device before device claims.

### Promotion rule
Do not promote HEART-008 (its preregistered robustness gate failed) or HEART-011 (untrained research prototype) as Sakura's production brain. A successful adapter/checkpoint test proves interface and persistence integrity, not language competence.

## Stage 5 — Advance Runtime

### Existing foundation
- Typed Core/model/tokenizer contracts.
- Bounded generation loop.
- Per-session volatile context with turn and byte bounds.
- Dependency-aware task plans and policy preflight.
- Append-only runtime event storage.
- Subprocess worker protocol with stdout/stderr retention limits and a direct-child timeout.

### Completed in this delivery batch

- Added a thread-safe CancellationToken and WorkerExecutor::execute_ready_with_cancellation.
- Added a cancellation-aware Worker extension point while preserving the existing execution API.
- ProcessWorker polls cancellation while waiting for its child, kills and waits for the direct child, detaches its I/O thread handles on cancellation/timeout so inherited pipes cannot block the caller, and returns the stable executor.cancelled code.
- Executor transitions cancelled work to TaskStatus::Cancelled and emits RuntimeEventKind::TaskCancelled.
- The implementation is cooperative: custom workers must override the cancellation-aware method to stop an operation already in progress. Process-tree termination and OS sandboxing are not implemented by this change.

### Completed in this delivery batch

- Added `StepOutput` and explicit `StepOutputBinding` contracts. Existing agents remain unchanged by default; each agent must opt in and name both producer and consumer task IDs.
- The consumer must already depend on the producer. Invalid references and bindings without the matching dependency edge reject the complete plan before scheduler mutation.
- A bound output is UTF-8 text, replaces the consumer's full `WorkerRequest.input`, and is visible to policy preflight before dispatch.
- Each retained output is limited by the binding's configured byte cap (at most 32 KiB); total retained output storage is capped at 1 MiB.
- Output storage is reference-counted across consumers and released when each consumer consumes the binding or reaches a failed/cancelled terminal state. An oversized output fails its producer, so dependent work remains blocked.
- Regression tests cover successful dataflow, output-limit failure and downstream blocking, and rejection of a binding without a dependency edge.
- **Scope:** this bounds retained inter-step UTF-8 text, not the memory a custom worker may allocate before returning. It does not provide generic JSON/binary/streamed output contracts.

### Completed Runtime contracts in this delivery line
- Cooperative cancellation is propagated to active workers; ProcessWorker terminates and waits for its direct child. Process-tree termination remains open.
- Agent steps may explicitly bind predecessor UTF-8 output to the consumer's full input. Bindings require a dependency edge, cap each output at 32 KiB, cap retained output at 1 MiB, and release data when consumers dispatch or terminate.
- PromptTemplate explicitly defines role markers for system, user, assistant, and tool, a turn separator, and an assistant generation prefix. It assembles token IDs with the same verified tokenizer and enforces the final model context budget. It does not infer a model-specific template or claim any particular model uses these markers.

### Remaining Runtime gates
1. Terminate process trees, not only direct child processes.
2. Add OS-level sandboxing and enforceable filesystem, network, identity, and resource boundaries before untrusted workers are enabled.
3. Design durable, user-controlled memory with retention, deletion, provenance, and isolation rules; volatile session context is not durable memory.
4. Add hardware discovery and measured resource admission before dynamic placement or offloading.
5. Add end-to-end tests from request envelope through policy, tokenizer, model, memory, and a permissioned tool.

### Exit criteria
A bounded end-to-end task completes through the real Runtime boundary with policy and permissions enforced, cancellation and failure surfaced, resource limits enforced, audit evidence persisted, and no unsupported model-capability claims.

## Evidence and limitations

- Repository state was inspected through GitHub APIs and file contents.
- The working changes are on `delivery/five-stage-readiness`; `main` was not modified.
- The pre-existing PR #7 CI result is not evidence that the new hardening changes pass.
- Local `cargo fmt`, Clippy, and test commands were not run in this environment. Only GitHub Actions on the new PR can verify the changed source.


### SAKURA-RUNTIME-CANCEL-001 — Cooperative active-worker cancellation — 2026-12-15

- Added a thread-safe CancellationToken and a cancellation-aware Executor entry point without removing the existing execute_ready API.
- Extended the Worker contract so cooperative workers can observe cancellation; ProcessWorker checks the token during its wait loop, terminates and waits for its direct child, detaches I/O thread handles where descendants may retain inherited pipes, and returns executor.cancelled.
- Executor records cancelled tasks as TaskStatus::Cancelled and persists a distinct TaskCancelled runtime event rather than misclassifying cancellation as a generic failure.
- Regression tests cover cancellation of a running ProcessWorker and cancellation before a dispatched task begins.
- Latest-head CI: GitHub Actions push run 49438202217 and pull_request run 49438210772 passed formatting, Clippy with warnings denied, and full workspace tests on `93271486228565972c868ef9ecc1773696059215`.
- I/O behavior: after killing/waiting for the direct child, the worker detaches the writer/reader handles on cancel, timeout, and output-overflow exits. This avoids waiting indefinitely for EOF if a descendant inherited a pipe; the detached threads may remain until their pipe handles close.
- Limits: this does not terminate grandchildren/process trees, enforce an OS sandbox, or forcibly interrupt custom workers that do not implement cooperative cancellation.
- Verification: GitHub Actions on this branch is required before this change is considered verified; no local Cargo run is claimed.


### SAKURA-RUNTIME-OUTPUT-001 — Bounded text outputs between agent steps — 2026-12-15

- Working branch: integration/runtime-step-output-binding, based on the verified cooperative-cancellation branch.
- Added the StepOutput and StepOutputBinding contracts. Agents opt in via output_bindings; dependency ordering alone never copies data.
- The consumer's complete WorkerRequest.input is replaced with the exact producer text output. The resolved input is evaluated by policy before dispatch.
- Bindings must reference two tasks in the same atomically submitted plan, and the producer must be an explicit prerequisite of the consumer. Invalid bindings reject the plan without partial queue mutation.
- Per-output bound: 32 KiB. Aggregate retained-output bound: 1 MiB.
- Output references are released when consumed or when a dependent task fails/cancels. Over-limit output fails the producer, leaving dependent work blocked.
- Regression tests cover successful producer-to-consumer flow, over-limit failure with downstream blocking, and invalid-binding rejection.
- Verification pending: root CI format, Clippy, and full workspace tests on this branch's exact head. No local Cargo run is claimed.
- Scope: only UTF-8 text outputs are supported; no generic JSON/binary/streamed output types or limits on memory allocated inside arbitrary custom workers.


### SAKURA-RUNTIME-PROMPT-001 — Explicit role-aware prompt formatting — 2026-12-15

- Added RoleMarkers and PromptTemplate. Every template must provide non-empty markers for system, user, assistant, and tool roles, plus a non-empty assistant generation prefix.
- Prompt formatting operates on TokenizedSessionContext. Role markers, turn separators, and generation prefix are encoded using the same verified TokenizerRunner; turn body token IDs remain separate from role markers until assembly.
- FormattedPrompt retains the session ID and source turn sequence numbers for auditability.
- The final assembled prompt is checked against the requested token budget and tokenizer context limit. Caller-supplied token IDs are checked against the tokenizer vocabulary before use.
- Tests cover all four roles and ordering, generation-prefix placement, invalid templates, final prompt overflow, and zero/over-context budgets.
- Verification pending on exact PR #13 head; no local Cargo run is claimed.
- Scope: this is a generic explicit template contract, not a hard-coded format for HEART-011 or any other model. The selected model integration must provide its reviewed template.
