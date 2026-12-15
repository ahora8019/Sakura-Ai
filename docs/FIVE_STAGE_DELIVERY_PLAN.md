# Sakura AI — Five-Stage Delivery Execution Plan

**Date:** 2026-12-15  
**Hardening branch:** `integration/hardening-five-stage-readiness`  
**Release snapshot branch:** `release/main-snapshot-candidate-2026-12-15`  
**Integration baseline:** `integration/int-003-current-base-v2` at `04af4dcfa2522670610ccf711fb4cca7b4531f60`  
**Authority:** The Product Owner retains final approval for merges, releases, model promotion, and security-sensitive scope.

This document records the concrete progress from the five-stage delivery plan. Statuses distinguish implementation from verification and product acceptance.

## Executive status

| Stage | Status | Evidence / remaining gate |
|---|---|---|
| 1. Stabilize integration | In progress | PR #7 is the current integration candidate; it is 37 commits ahead and 0 behind the inspected HEART-007 base. It remains Draft pending review. |
| 2. Harden Core contracts | Implemented and CI-verified on Linux | Added request-size enforcement, portable checkpoint paths, and bounded session identifiers; PR #9 passed format, Clippy, and workspace tests. |
| 3. Prepare controlled main migration | Migration strategy defined; execution gated | Direct comparison reports 1,252 commits ahead and 3 behind relative to `main`; a direct PR from the research-derived branch would import an unsuitable history. |
| 4. Advance model development | Mini-batch training implemented and CI-verified; model acceptance blocked | HEART-011 now has token-weighted mini-batch gradient accumulation in `integration/heart011-minibatch-training`. Exact-head CI passed on `f7dee74b2c7767aed63b508c99ac5af4d5baa177` (root workspace plus HEART-011 oracle, format, Clippy, tests, and benchmark). Full composed gradient parity, rights-cleared corpus evaluation, reproducible held-out prediction, same-workload GRU comparison, trainer-state persistence, and target-device measurements remain open. |
| 5. Advance Runtime | Cooperative direct-child cancellation implemented and CI-verified; major security/runtime gates open | PR #11 exact head `93271486228565972c868ef9ecc1773696059215` passed push and pull-request CI. Process-tree termination, OS sandboxing, typed bounded inter-step outputs, explicit model prompt formatting, durable user-controlled memory, hardware discovery, and end-to-end execution remain open. |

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

A direct PR from the research-derived branch to `main` would carry a noisy and misleading history. A clean snapshot branch was therefore created from the current `main` parent, using the reviewed source tree and a corrected public-facing README.

### Prepared migration candidate
- Snapshot branch: `release/main-snapshot-candidate-2026-12-15`.
- Snapshot commit: `f28763272f913cb404bcc1035c3e8d8b716a08cc`.
- Parent: `main` at `d11e1dae577dfaa3c54c054316654069244c96da`.
- Comparison: 1 commit ahead / 0 behind; 158 changed files.
- README was refreshed to remove stale private-repository labels and distinguish research prototypes from an accepted production model.

### Branch governance blocker
GitHub currently reports `main.protected = false`, and the repository rulesets endpoint returns no active rulesets. This task did not change repository protection settings. Before merging the snapshot, configure an owner-approved protection/ruleset policy requiring pull-request review and successful CI status checks, or explicitly record the Product Owner's decision to accept the risk.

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
- `main` has an approved protection/ruleset policy requiring review and CI, or the Product Owner has explicitly accepted the unprotected-branch risk.
- Product Owner approves the PR.

## Stage 4 — Advance the model

### Current HEART-011 status
HEART-011 is a one-block decoder-only Transformer research implementation with a 256-byte vocabulary and 70,080 trainable scalar parameters at its default configuration. It has a dependency-free training path and checkpoint serialization, but it is not a trained or useful natural-language model.

### Completed in this delivery batch

- Added `DecoderTrainer::train_batch`, which sums each sequence's raw next-byte gradients, normalizes once by the total number of targets across the batch, and applies one transactional AdamW update.
- Variable-length sequences are weighted by their target-token count rather than receiving equal per-sequence weight.
- Added regression tests for duplicate-sequence batch equivalence, one optimizer step per batch, empty-batch rejection, and invalid-batch state preservation.
- **Verification:** exact head `f7dee74b2c7767aed63b508c99ac5af4d5baa177` passed root workspace run `49438310342` and HEART-011 push/pull_request runs `49438310277` and `49438317561`, including both NumPy oracles, formatting, Clippy, contract tests, and release benchmark.

### Remaining research gates
- Complete independent gradient parity through the composed FFN, output head, and embedding path; existing independent parity is partial.
- Approve and document a representative, rights-cleared Persian/English corpus; synthetic fixtures cannot establish language quality.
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

### Remaining Runtime gates
1. Propagate cooperative cancellation into active worker execution.
2. Terminate process trees, not only direct child processes.
3. Add OS-level sandboxing and enforceable filesystem, network, identity, and resource boundaries before untrusted workers are enabled.
4. Add typed, size-bounded outputs between dependent plan steps.
5. Define an explicit role/prompt formatting contract before flattening session turns into model input.
6. Design durable, user-controlled memory with retention, deletion, provenance, and isolation rules; volatile session context is not durable memory.
7. Add hardware discovery and measured resource admission before dynamic placement or offloading.
8. Add end-to-end tests from request envelope through policy, tokenizer, model, memory, and a permissioned tool.

### Exit criteria
A bounded end-to-end task completes through the real Runtime boundary with policy and permissions enforced, cancellation and failure surfaced, resource limits enforced, audit evidence persisted, and no unsupported model-capability claims.

## Evidence and limitations

- Repository state was inspected through GitHub APIs and file contents.
- Hardening changes are on `integration/hardening-five-stage-readiness`; the main snapshot is on `release/main-snapshot-candidate-2026-12-15`. `main` itself was not modified.
- PR #9 head `e5c9c2ff3f5d2979148a4419f509cecc6c48763c` passed GitHub Actions run `49436437188` (push) and `49436446570` (pull_request): formatting, Clippy with warnings denied, and full workspace tests.
- Snapshot PR #10 final reviewed head `e03298535ef0d6d0b532bc36cfb6d7710b21cc20` passed GitHub Actions run `49436919519` (pull_request): formatting, Clippy with warnings denied, and full workspace tests. The release branch is 5 commits ahead and 0 behind `main`; the PR remains Draft and unmerged.
- Earlier CI runs correctly caught formatting and Clippy issues; those were corrected before the successful run.
- Local `cargo fmt`, Clippy, and test commands were not run in this environment.
