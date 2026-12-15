# Sakura AI — Agent Worklog

This file preserves concise, factual project continuity across agents and sessions. New entries are appended; do not erase prior history.

## Current project state

- Repository: `ahora8019/Sakura-Ai` (public GitHub repository; project remains owner-operated).
- Default branch: `main`; latest inspected HEAD: `d11e1dae577dfaa3c54c054316654069244c96da`. No changes made to `main`.
- Active HEART-011 review line: `model/heart-011-corpus-review`, currently stacked on `model/heart-011-benchmark-protocol`; latest verified implementation and documentation head before this worklog refresh: `2fc214138a66bb800c7968f76d745a1d9fac527c`.
- Open draft review chain: PR #18 (`model/heart-011-benchmark-protocol` → `model/heart-011-run-manifest`) and PR #19 (`model/heart-011-corpus-review` → `model/heart-011-benchmark-protocol`). Neither is merged; do not merge or promote without Product Owner approval.
- Exact branch head `2fc214138a66bb800c7968f76d745a1d9fac527c`: root CI run `49557319323` and dedicated HEART-011 run `49557319185` both passed. The dedicated workflow includes both NumPy oracles, formatting, Clippy, 7 corpus-review tests, all existing HEART-011 contract suites, synthetic file-backed smoke training, release benchmark, and artifact upload.
- Product direction: Rust-first, Linux primary, Windows secondary; local-first execution is the long-term goal. No mobile/GPU/SSD-as-VRAM performance qualification has been established.
- Completed foundation milestones: HEART-001 through HEART-004 are recorded as completed in their milestone history. HEART-003 deferred Burn Flex from production based on its tiny fixed-workload comparison; pure Rust remains provisional.
- Open milestone: HEART-005 remains **OPEN / NOT COMPLETE** because the stricter per-pattern held-out generalization gate failed. Its isolated experiments do not supersede that result.
- HEART-006: sinusoidal/GELU/Xavier MLP (1,062 parameters) and optimizer ablation have verified CI/results, but HEART-006 is **NOT ACCEPTED** because the validation-selected model failed to beat the train-only CE baseline and held-out accuracy was 17.2840%.
- Active model experiment: HEART-011 is a 70,080-parameter, one-block decoder-only Transformer with 256-way byte prediction. Its mini-batch trainer, gradient contracts, deterministic corpus/split pipeline, versioned model/optimizer/run checkpoint, synthetic smoke training, and repeatable benchmark pass CI. It remains **UNTRAINED ON A REAL CORPUS / NOT ACCEPTED / NOT PROMOTED**; no rights-cleared Persian/English corpus or real-corpus language-quality evaluation is recorded.
- Earlier model baseline: HEART-007 compact GRU (870 parameters); its historical validation and held-out limitations remain as recorded below. BPTT finite-difference gradient checks pass; four-config × six-seed validation-only sweep completed in hosted CI run #16. Best validation config LR=3e-3 / WD=1e-2 achieved mean validation CE 1.38366630 / accuracy 43.7500%, beating the train-only CE baseline 1.82633664. Held-out was deliberately not accessed in the sweep; the earlier seed-42/default-config held-out result remains the only HEART-007 held-out measurement (29.6296% accuracy). HEART-007 remains **NOT ACCEPTED / NOT PROMOTED** pending stronger seed robustness and a separately designed final generalization evaluation.
- HEART-008: GRU-24 + fixed timestep parity (2,574 parameters) achieved six-seed validation CE 0.894555 / accuracy 50.94% on one fixed partition; remains **NOT ACCEPTED / NOT PROMOTED**. A 3-split × 3-init validation-only robustness study is implemented. It reports per-split/run/task metrics plus pairwise `(task, sequence)` overlap across split seeds; unit tests cover same/different sample IDs and disjoint sequences. CI runs #71 (code commit) and #72 (README commit) have passed Format, Clippy, HEART-007 tests, HEART-008 Clippy/tests, and generator smoke check; both were still in the six-seed training step at last inspection. Numeric robustness results and artifact upload remain pending. Split seeds resample the same finite synthetic space, so this is partition/initialization sensitivity analysis, not independent-domain generalization. `final_test` is not read.
- L0 remains incomplete. Do not modify `authority_store`, `publication`, `dataset_quality`, or `dataset_import` without explicit authorization.
- Boundaries: keep experiments isolated; no PR, merge, production promotion, or `main` edits without explicit Product Owner approval.

## Task log

### SAKURA-BOOTSTRAP-001 — Initial repository foundation
- **Status:** Completed (documentation baseline)
- **Goal:** Establish the initial architecture, roadmap, and agent continuity rules.
- **Branch:** `foundation/architecture-v0.1`
- **Files added/updated:** `README.md`, `docs/MASTER_SPEC.md`, `docs/ARCHITECTURE.md`, `docs/ROADMAP.md`, `AGENTS.md`, `AGENT_WORKLOG.md`.
- **Verification:** All six files were fetched back successfully from the target branch after writes. This verifies GitHub file persistence, not executable behavior or a build.
- **Checks not applicable:** No executable source code was introduced, so no test suite or build command exists yet.

### SAKURA-RESEARCH-001 — Rust ML backend and training feasibility
- **Status:** Research report and proposed ADR committed; hardware-specific validation pending.
- **Branch:** `foundation/architecture-v0.1`
- **Files added:** `docs/research/RUST_ML_BACKEND_RESEARCH.md`, `docs/decisions/ADR-0001-rust-ml-backend-evaluation.md`.
- **Files updated:** `docs/ROADMAP.md`, `AGENT_WORKLOG.md`.
- **Research outcome:** Burn 0.22.x + Flex CPU is the provisional first experiment candidate; Candle is the principal alternative; tch-rs is conditional due to LibTorch/native dependency requirements.
- **Data outcome:** Use a Sakura-generated toy corpus for the first training-pipeline proof. TinyStories is on hold pending canonical license review; FineWeb-Edu is too large for the first local experiment and has ODC-By/Common Crawl conditions.
- **Experiment proposal:** SAKURA-NN-001 — train a tiny character-level next-token model from random initialization, with held-out evaluation, a control baseline, checkpoint round-trip, and resource measurements.
- **Verification:** New research and ADR files were created through GitHub. No code, build, benchmark, dataset download, or training run was executed.
- **Hardware lead:** Product Owner reports a potential Xiaomi Redmi 13C with 8 GB RAM as the candidate test device; it is not currently available for hands-on validation. Exact 4G/5G variant, SoC, Android version, free RAM/storage, and Termux environment remain unverified.
- **Blocker:** Device-specific compatibility and training-time estimates remain unconfirmed; no build or benchmark has been run on this phone.
- **Next action:** Confirm the machine that will run the first experiment, then validate Burn Flex CPU compilation/runtime on that exact environment. Compare Candle only if a concrete blocker or measurable benefit appears.

### SAKURA-POLICY-001 — Product autonomy and policy architecture
- **Status:** Initial documentation draft superseded by SAKURA-AUTONOMY-002.
- **Goal:** Define independence from third-party provider policy decisions without confusing product autonomy with exemption from law or other people's rights.
- **Files added:** `docs/POLICY_AND_AUTONOMY.md`.
- **Files updated:** `docs/MASTER_SPEC.md`, `docs/ARCHITECTURE.md`, `AGENT_WORKLOG.md`.
- **Initial design:** Owner-governed/versioned policy profiles; explicit legal, consent, privacy, security, and rights layers; structured policy outcomes; provider adapters are optional and cannot silently act as policy authority.
- **Initial media note:** The first draft stated that no adult-oriented generation feature was approved. That statement is superseded by the updated owner-requested future capability direction recorded below.
- **Verification at the time:** Documentation writes completed; fetch-back was pending. No executable code, tests, model training, or media generation was performed.

### SAKURA-AUTONOMY-002 — Owner-directed execution and creative policy
- **Status:** Documentation committed; fetch-back verification pending.
- **Goal:** Record the Product Owner's requirement that Sakura execute requests when permitted, authorized, technically capable, and adequately resourced, without inheriting a third-party provider's discretionary policy as a hidden veto.
- **Branch:** `foundation/architecture-v0.1`
- **Files updated:** `docs/POLICY_AND_AUTONOMY.md`, `docs/MASTER_SPEC.md`, `docs/ARCHITECTURE.md`.
- **File added:** `docs/decisions/ADR-0002-owner-governed-creative-policy.md`.
- **Design:** Owner-governed creative preferences; execution rather than empty refusal; transparent distinction between policy blocks, missing capability, insufficient resources, missing authorization, and technical/provider failure.
- **Adult-oriented creative direction:** A future adult-only profile for fictional creative works is a requested capability. It is not implemented or releasable without effective age assurance, clearly adult fictional subjects, real-person consent/rights protections, and applicable-law/distribution review. It must not be available to minors.
- **Media capability:** Image/audio/video/animation must be actual modality-specific generation/editing tools that return artifacts, not prompt-only responses.
- **Verification:** GitHub accepted the documentation writes. Fetch back all four changed/added files and verify the resulting branch state. No executable code, tests, model training, or media generation was performed.
- **Next:** Verify persistence; then design the minimal Rust policy-decision contract and table-driven tests before implementing behavior.


### SAKURA-CORE-001 — Minimal Rust workspace and policy contract
- **Status:** Implemented and CI-verified on the foundation branch.
- **Goal:** Begin the executable Rust foundation without starting model training or selecting a neural backend.
- **Branch:** `foundation/architecture-v0.1`
- **Files added:** `Cargo.toml`, `crates/sakura-core/Cargo.toml`, `crates/sakura-core/src/lib.rs`, `.github/workflows/ci.yml`.
- **Files updated:** `README.md`, `docs/ROADMAP.md`, `AGENT_WORKLOG.md`.
- **Implementation:** Created a dependency-free Cargo workspace with one substantive core crate. Added typed policy outcomes, stable reason identifiers, an auditable decision structure, and execution-gating behavior. Added unit tests for the outcome gate, decision behavior, and stable reason codes.
- **CI:** Added GitHub Actions for `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, and `cargo test --workspace`.
- **Verification:** First CI run (ID `48925748909`) failed at formatting only. Formatting was corrected in commit `6500f3857d0876dc7005b6d1fa3a5fd76fcab70d`. Follow-up CI run (ID `48925884670`) passed formatting, Clippy, and all workspace tests. All files were fetched back from GitHub. Local Rust toolchain is unavailable, so verification was performed by GitHub Actions.
- **Scope note:** This is a policy contract, not a policy evaluator or full agent runtime. Tool-level authorization remains mandatory. No model, tokenizer, training code, or external dependencies were added.
- **Next action:** Define error/configuration/logging conventions and add a minimal task lifecycle only after its state transitions and cancellation semantics are specified.


### SAKURA-TOOLS-001 — Typed permission-gated tool contract
- **Status:** Implemented and CI-verified on the foundation branch.
- **Goal:** Establish a statically typed tool boundary and enforce declared permission scopes before tool execution.
- **Branch:** `foundation/architecture-v0.1`
- **File updated:** `crates/sakura-core/src/lib.rs`.
- **Contract:** Added `Tool` with associated input/output types, `ToolDescriptor`, `PermissionScope`, `SideEffect`, `ToolContext`, and `ToolError`. Added `execute_tool`, which checks every declared permission before invoking the tool and returns the first missing permission without executing it.
- **TDD evidence:** Added tests first. The first compile attempt failed because the contract types were not yet implemented (expected RED result). Implemented the contract and corrected formatting based on CI feedback.
- **Verification:** GitHub Actions run `48926235718` passed formatting, Clippy with warnings denied, and all 6 unit tests (6 passed, 0 failed). Source was fetched back from GitHub.
- **Limitations:** This is a permission gate for reviewed/registered tool metadata, not a sandbox. It does not yet provide process isolation, dynamic plugin loading, async execution, or an Agent router.
- **Next action:** Define Agent metadata and task-capability matching as a separate, testable contract; do not add a runtime or external dependencies prematurely.


### SAKURA-AGENT-001 — Specialist Agent capability contract
- **Status:** Implemented and CI-verified on the foundation branch.
- **Goal:** Add a small specialist-agent manifest and deterministic capability matcher without prematurely creating a planner or runtime.
- **Branch:** `foundation/architecture-v0.1`
- **File updated:** `crates/sakura-core/src/lib.rs`.
- **Contract:** Added `AgentDescriptor` (stable ID, version, declared capabilities), `AgentTask` (requested capability), and the `Agent` trait. Its default `can_handle` implementation requires an exact capability identifier match; it does not infer parent capabilities or use fuzzy matching.
- **TDD evidence:** Added capability-matching tests before the implementation. CI first reported the expected unresolved Agent contract types. The implementation was added, formatting corrected, and the final workflow passed.
- **Verification:** GitHub Actions run `48926480169` passed formatting, Clippy with warnings denied, and all 8 unit tests (8 passed, 0 failed). 
- **Limitations:** This contract describes and matches capabilities only. It does not execute tasks, select among multiple agents, plan workflows, or provide async orchestration.
- **Next action:** Specify error/configuration/logging conventions before adding task lifecycle state or cancellation behavior.


### SAKURA-RUNTIME-001 — Runtime configuration and bounded task lifecycle
- **Status:** Implemented and CI-verified on the foundation branch.
- **Goal:** Establish a meaningful runtime foundation: validated resource limits, explicit task state transitions, cancellation, confirmation pauses, step budgets, and an ordered audit trail.
- **Branch:** `foundation/architecture-v0.1`
- **Files added:** `crates/sakura-core/src/config.rs`, `crates/sakura-core/src/task.rs`, `crates/sakura-core/tests/config_validation.rs`, `crates/sakura-core/tests/task_lifecycle.rs`.
- **Files updated:** `crates/sakura-core/src/lib.rs`, `docs/ARCHITECTURE.md`, `docs/ROADMAP.md`, `README.md`, `AGENT_WORKLOG.md`.
- **Runtime configuration:** Added defaults and validation for maximum concurrent tasks, per-task step budget, minimum memory budget, and log level. Invalid zero limits and insufficient memory are rejected with stable error codes.
- **Task lifecycle:** Added Created, Queued, Running, AwaitingConfirmation, Completed, Failed, and Cancelled states. Only explicitly allowed transitions succeed. Cancellation is supported before and during execution; terminal tasks cannot restart. Confirmation pauses can resume only to Running.
- **Execution budget:** A task can consume steps only while Running. Exceeding its configured step budget returns a stable error and does not increment usage.
- **Audit trail:** Each accepted state transition appends a monotonically sequenced in-memory event containing source state, destination state, and reason.
- **TDD evidence:** Added integration tests for configuration validation and task behavior before implementing the modules. Initial CI runs exposed formatting-only failures; those were corrected based on rustfmt output.
- **Verification:** GitHub Actions run `48929470774` passed `cargo fmt --all -- --check`, Clippy with warnings denied, and all tests. The task lifecycle integration suite reports 8 passed, 0 failed; configuration validation has 5 tests. Existing core/agent/tool tests remain included in the workspace run.
- **Limitations:** Configuration is currently constructed in code; environment/file loading is not implemented. Audit events are in-memory only and are not crash-durable. The step budget counts explicit runtime steps, not wall-clock time, token usage, or actual memory consumption. No scheduler, worker pool, process sandbox, persistence, or cancellation token for async work exists yet.
- **Next action:** Implement a central structured CoreError contract and an event-sink/logging abstraction, then build a bounded in-process scheduler that consumes RuntimeConfig and TaskRecord rather than introducing a distributed runtime.


### SAKURA-RUNTIME-002 — Bounded in-process scheduler
- **Status:** Implemented and CI-verified on the foundation branch.
- **Goal:** Coordinate task admission, FIFO dispatch, bounded active leases, backpressure, cancellation, confirmation pauses, and terminal outcomes using the existing runtime configuration and task state machine.
- **Branch:** `foundation/architecture-v0.1`
- **Files added:** `crates/sakura-core/src/scheduler.rs`, `crates/sakura-core/tests/scheduler.rs`.
- **Files updated:** `crates/sakura-core/src/lib.rs`, `docs/ARCHITECTURE.md`, `docs/ROADMAP.md`, `README.md`, `AGENT_WORKLOG.md`.
- **Implementation:** Added a FIFO pending queue, a configured maximum active-task count, a bounded pending-queue capacity, duplicate-ID protection, retained task records, step consumption, completion/failure/cancellation, and confirmation pause/resume. Queue overflow returns the original rejected task to the caller. Scheduler errors expose stable codes.
- **TDD evidence:** The scheduler integration test file was committed before the scheduler implementation. The initial RED result was not independently captured by GitHub Actions before implementation; do not treat it as verified. Ten integration scenarios now cover concurrency limits, FIFO dispatch, backpressure and task recovery, duplicate IDs, cancellation, confirmation/capacity, step-budget failure, invalid configuration, retained audit records, and typed errors.
- **Verification:** Source and tests were fetched back from GitHub. Workflow run `48932180106` (run #44) and run #52 exposed formatting-only failures; these were corrected. GitHub Actions run `48932295810` (run #54), on commit `22cf871f2d1dc56d6754165b0ae95ef7939bb771`, passed formatting, Clippy with warnings denied, and the full workspace test suite: 31 passed, 0 failed. The scheduler integration suite contributed 10 passing tests.
- **Important boundary:** This is an in-process scheduler/control plane, not a worker pool. `dispatch_ready` issues active task IDs as execution leases; a host executor must perform the actual work and report outcomes. No threads, async runtime, process sandbox, persistence, or true parallel worker execution have been added. Active leases are bounded; actual resource consumption is not yet enforced.
- **Next action:** Add cancellation-aware isolated worker execution and durable event storage; keep the current in-process scheduler as the control plane.


### SAKURA-RUNTIME-003 — Capability-based worker execution and event sinks
- **Status:** Implemented and CI-verified on the foundation branch.
- **Goal:** Connect scheduled work to an actual in-process worker implementation, return its output, report typed failures, and expose structured lifecycle events.
- **Branch:** `foundation/architecture-v0.1`
- **Files added:** `crates/sakura-core/src/executor.rs`, `crates/sakura-core/tests/worker_executor.rs`.
- **Files updated:** `crates/sakura-core/src/scheduler.rs`, `crates/sakura-core/src/lib.rs`, `README.md`, `docs/ARCHITECTURE.md`, `docs/ROADMAP.md`, `AGENT_WORKLOG.md`.
- **Worker contract:** Added `Worker`, `WorkerDescriptor`, and `WorkerRequest`. Workers declare stable IDs and exact capability identifiers; registry selection is deterministic by worker ID. Duplicate IDs, empty IDs, and invalid capability lists are rejected.
- **Execution flow:** Added `Scheduler::submit_work` to bind task input and capability. `WorkerExecutor::execute_ready` obtains scheduler leases, selects a matching worker, accounts for one execution step, invokes the worker, and transitions the task to Completed or Failed. Actual worker output is returned in `WorkerExecution`.
- **Backpressure correction:** Queue overflow now preserves both the rejected task and its optional worker request. `SchedulerError::into_parts` recovers both, preventing silent loss of worker input.
- **Events:** Added `RuntimeEvent`, `RuntimeEventKind`, `EventSink`, and `InMemoryEventSink`. Executor emits sequenced worker-started, task-completed, and task-failed events. The sequence is local to one executor instance.
- **TDD evidence:** The worker-executor integration test file was committed before the implementation. The first CI attempt stopped at formatting before compilation, so no RED compile result is claimed. Nine integration cases now cover successful output, event ordering, missing capability, worker failure, missing work request, duplicate registration, scheduler capacity, sink behavior, and preservation of work input under queue backpressure.
- **Verification:** Formatting-only CI failures were corrected from rustfmt output. GitHub Actions run `48937010520` (run #77), on commit `2e026d8008e819cb416da40dae9de2d6434ebd9d`, passed `cargo fmt --all -- --check`, Clippy with warnings denied, and the full workspace test suite: 40 passed, 0 failed. The worker-executor integration suite contributed 9 passing tests.
- **Important boundaries:** The executor is synchronous and sequential, not a parallel worker pool. Workers run in-process without sandboxing. There is no preemptive cancellation of an in-flight worker, timeout enforcement, durable event storage, output persistence in TaskRecord, or process isolation. Do not register untrusted worker implementations.
- **Next action:** Design isolated worker execution with cancellation-aware timeouts and a durable event store before exposing arbitrary tools or untrusted specialist code.


### SAKURA-RUNTIME-004 — Durable event store foundation
- **Status:** Partial implementation complete; isolated worker execution remains in progress.
- **Goal:** Replace the in-memory-only event persistence gap before introducing untrusted worker execution.
- **Branch:** `foundation/architecture-v0.1`
- **Files added:** `crates/sakura-core/src/event_store.rs`, `crates/sakura-core/tests/event_store.rs`.
- **Files updated:** `crates/sakura-core/src/lib.rs`, `README.md`, `docs/ARCHITECTURE.md`, `docs/ROADMAP.md`, `AGENT_WORKLOG.md`.
- **Implementation:** Added `FileEventStore`, an append-only local event log with delimiter-safe UTF-8 hex fields, stable event-kind identifiers, contiguous sequence enforcement, recovery/validation on open, corruption and incomplete-record rejection, and `sync_data` before an append is accepted. Failed writes attempt a best-effort truncate rollback.
- **Tests:** Five integration tests cover close/reopen recovery, Unicode and delimiter preservation, non-monotonic append rejection, malformed/unknown records, and sequence-gap detection during recovery.
- **TDD/CI record:** Tests were committed before the implementation. Initial CI attempts were blocked by rustfmt differences; formatting was corrected before the successful run. Do not claim that a behavioral RED assertion was captured. GitHub Actions run #85 (ID `48937989482`), commit `40b64ef8bb914f05f49964ccfdf21b49d9312ff2`, passed formatting, Clippy with warnings denied, and all 45 workspace integration/unit tests (45 passed, 0 failed).
- **Limitations:** This is a single-writer local file store, not a transactional database. There is no cross-process locking, rotation/compaction, schema migration, or concurrent-writer coordination. It does not yet replace the in-memory executor sink automatically. Worker execution remains synchronous and in-process; process isolation, enforced timeouts, cancellation-aware child termination, and OS sandboxing are not implemented.
- **Next action:** Design and test a portable subprocess worker protocol, then implement the Linux process runner with explicit stdin/stdout framing, bounded output, exit-status mapping, wall-clock timeout, and child termination. Keep OS sandboxing as a separate security boundary; process separation alone is not a sandbox.

### SAKURA-RUNTIME-004 — Durable events and subprocess worker boundary
- **Status:** Partially implemented; cancellation integration and OS sandboxing remain open.
- **Goal:** Replace in-memory-only event persistence and establish a real process boundary for worker execution.
- **Branch:** foundation/architecture-v0.1
- **Files added:** crates/sakura-core/src/event_store.rs, crates/sakura-core/tests/event_store.rs, crates/sakura-core/src/process_worker.rs, crates/sakura-core/tests/process_worker.rs.
- **Files updated:** crates/sakura-core/src/lib.rs, README.md, docs/ARCHITECTURE.md, docs/ROADMAP.md, AGENT_WORKLOG.md.
- **Event store:** Append-only local file persistence, delimiter-safe UTF-8 hex encoding, contiguous sequence checks, recovery validation, corrupt/incomplete record rejection, and sync_data before append success. Five integration tests cover recovery, Unicode/delimiters, invalid append sequence, malformed/unknown records, and sequence gaps.
- **Subprocess worker:** Added ProcessWorker implementing the existing Worker trait. It invokes an executable directly (no shell), clears inherited environment variables, supports explicit environment allowlisting, uses the SAKURA/1 stdin/stdout protocol, bounds stdout, drains stderr, enforces wall-clock timeout, kills and waits for the direct child, and maps spawn/exit/timeout/protocol/remote failures to stable error codes.
- **Subprocess tests:** Cover UTF-8 and delimiter round-trip, nonzero exit, timeout, malformed response, oversized stdout, remote error mapping, capability mismatch, and missing executable. A test fixture is run as a child process using the integration-test binary.
- **Verification:** Event-store-only baseline passed GitHub Actions run #85 (ID 48937989482): formatting, Clippy with warnings denied, and 45 tests. Subprocess implementation passed run #95 (ID 48938297238): formatting, Clippy with warnings denied, and 51 tests. The expanded subprocess boundary suite and documentation passed GitHub Actions run #100 (ID 48938430630), commit c56c2193e26f192a9c19177316dae1ae34537055: formatting, Clippy with warnings denied, and all 54 workspace tests (54 passed, 0 failed).
- **Limitations:** The executor is still synchronous/sequential; scheduler cancellation is not propagated to child processes. Timeout kills only the direct child, not its descendants. No filesystem/network sandbox, OS identity restriction, syscall filtering, or CPU/RAM quota is enforced. ProcessWorker is a process boundary, not a safe place to execute arbitrary untrusted code yet. Event storage is single-writer, with no cross-process locking or rotation.
- **Next action:** Run the full CI for the latest test additions; then add cancellation-aware process control and process-tree termination before claiming isolated untrusted execution. Treat OS sandboxing as a distinct security milestone.

### SAKURA-LEARNING-001 — Learning data and training pipeline architecture
- **Status:** Architecture and ADR committed; executable implementation pending.
- **Goal:** Define a governed, reproducible boundary from runtime execution evidence to future project-owned model training.
- **Branch:** foundation/architecture-v0.1
- **Files added:** docs/LEARNING_ARCHITECTURE.md, docs/decisions/ADR-0003-learning-data-governance.md.
- **Files updated:** docs/ARCHITECTURE.md, docs/ROADMAP.md, README.md, AGENT_WORKLOG.md.
- **Decision:** Separate runtime telemetry/audit, learning-data preparation, and offline training/evaluation. Runtime events are not training examples by default. Candidate trajectories require provenance, authorization/consent, license/rights, privacy/redaction, quality, deduplication, and leakage checks. Unknown eligibility remains quarantined; redaction does not grant training rights. Only immutable published dataset versions may enter training. Online weight updates are out of scope.
- **Schema direction:** Versioned JSONL trajectory envelope with event/source references and access-controlled content references; dataset manifests preserve schema/preprocessing/governance versions, source references, split seed/counts, and checksums.
- **Verification:** Documentation files were written to the feature branch and fetched from GitHub during this task. No executable behavior changed, so no local test or CI result is claimed for this documentation-only milestone.
- **Limitations:** No trajectory validator, JSONL importer/exporter, redaction engine, dataset builder, tokenizer, model, optimizer, checkpoint manager, or training job exists yet. The runtime event store is not automatically connected to the learning pipeline. No model training has occurred.
- **Next action:** Implement the versioned trajectory schema and fail-closed eligibility state machine as a small dependency-light Rust module, with table-driven tests before implementation. Then add deterministic JSONL/manifest generation and a synthetic end-to-end fixture.


### SAKURA-LEARNING-002 — Fail-closed trajectory eligibility contract
- **Status:** Implemented and CI-verified on the foundation branch.
- **Goal:** Add the first executable learning-data domain contract without introducing a model framework or storing raw user content.
- **Branch:** foundation/architecture-v0.1
- **Files added:** crates/sakura-core/src/learning.rs, crates/sakura-core/tests/learning_eligibility.rs.
- **Files updated:** crates/sakura-core/src/lib.rs, README.md, docs/ROADMAP.md, docs/LEARNING_ARCHITECTURE.md, AGENT_WORKLOG.md.
- **Implementation:** Added metadata-only TrajectoryCandidate, EligibilityStatus, GovernanceAssessment, GovernanceStatus, QualityStatus, and stable LearningError variants. New candidates start quarantined. Validation requires redaction first, explicit approval of authorization/consent/license/privacy, and a passed quality assessment. Publication requires validation and a separate review step. Rejection requires a non-empty reason and is terminal. Sensitive prompt/output payloads are intentionally outside this type.
- **Tests added:** 8 integration tests and 3 unit tests covering quarantine defaults, invalid metadata/event ranges, unknown/denied governance, failed/unknown quality, redaction gate, review gate, publication, terminal rejection, and metadata accessors.
- **Verification:** Source, tests, and module exports were fetched back from GitHub. GitHub Actions returned no workflow runs and no commit status checks for the implementation commit; therefore compilation, Clippy, and test success are NOT verified yet. No test count is claimed as passing.
- **Limitations:** This is an in-memory domain contract only. It does not parse/emit JSONL, persist eligibility transitions, redact content, verify consent/licenses, build dataset manifests, deduplicate, split datasets, or connect to the event store. Governance approvals are supplied by a future trusted evaluator and are not self-certified by this type.
- **Next action:** Obtain a real CI run or local Cargo verification, fix any compile/lint/test failures, then implement deterministic JSONL import/export and manifest generation with synthetic fixtures.

### SAKURA-LEARNING-003 — Deterministic JSONL dataset builder
- **Status:** Implemented on the foundation branch; final CI verification is pending.
- **Goal:** Create reproducible training-ready JSONL partitions and integrity manifests, accepting only examples constructed from published trajectory candidates.
- **Branch:** foundation/architecture-v0.1
- **Files added:** crates/sakura-core/src/dataset.rs, crates/sakura-core/tests/dataset_builder.rs.- **Files updated:** crates/sakura-core/Cargo.toml, crates/sakura-core/src/lib.rs, README.md, docs/ROADMAP.md, docs/LEARNING_ARCHITECTURE.md, docs/ARCHITECTURE.md, AGENT_WORKLOG.md.- **Dependencies:** serde (derive), serde_json, and sha2 0.10. No ML framework or training backend was added.
- **Implementation:** Added DatasetConfig with validated basis-point split ratios; TrainingExample can only be constructed through the published-candidate gate and is intentionally not deserializable, preventing ordinary JSON deserialization from bypassing publication eligibility. DatasetBuilder validates records, rejects duplicate trajectory IDs, removes exact duplicate training content deterministically, assigns whole groups to one partition using SHA-256(seed, group ID), and emits stable JSONL bytes for Train/Validation/Test. DatasetManifest records schema/version/seed/counts and per-partition SHA-256 checksums, preprocessing revision, and split/deduplication strategy identifiers. Artifacts remain in memory; callers own persistence.
- **Tests added:** 14 integration tests plus 2 unit tests cover publication gating, empty inputs, split ratio validation, deterministic order-independent output, exact deduplication, group-level split isolation, JSONL validity, duplicate ID rejection, manifest round-trip, checksums, and stable error codes.
- **Security/data boundary:** The builder does not detect or redact PII, verify consent, or establish licenses. Callers must supply content already reviewed and redacted under the upstream governance process. Raw audit events are not accepted directly. Exact duplicate detection is not semantic/near-duplicate detection.
- **Verification:** Files were fetched back from GitHub after writes. GitHub Actions run #145 (ID 48941830954) failed at rustfmt on the first implementation snapshot; formatting was corrected. Run #151 (ID 48942016535) passed rustfmt but failed Clippy because of one unused import; the import was removed in commit 5285f345. Run #153 (ID 48942109934) then failed rustfmt because the import removal itself needed formatting; that final formatting adjustment was committed in 62c80185. The final formatting adjustment was committed in 62c80185, but no CI run has yet completed against that final source revision. The test step has not run on the final source. This environment has no local Rust toolchain. Do not treat the tests as passing until a successful CI/local Cargo run completes.
- **Limitations:** No JSONL importer, persistent dataset writer, bounded-memory streaming builder, near-duplicate detector, runtime-event-store integration, redaction engine, tokenizer, model, optimizer, checkpoint manager, or training job exists yet.
- **Next action:** Restore reliable CI verification first; then add a synthetic end-to-end fixture and a bounded-memory persistence interface, followed by provenance-aware ingestion and near-duplicate contamination checks.


### SAKURA-LEARNING-004 — Correct learning eligibility test preconditions
- **Status:** Test-fixture correction committed; verification of the corrected revision is pending.
- **Branch:** foundation/architecture-v0.1
- **Commits:** 0ee1cda3086e6298226248f5790caee24fd702eb and 5cc572151a1ab66ef8177a6f9de94498aac76910.
- **Root cause:** GitHub Actions run #156 (ID 48942212477), on commit 114aa778, passed rustfmt and Clippy. The full test command compiled successfully; the dataset-builder suite passed all 14 tests, but two learning-eligibility tests failed because they attempted to assert governance/quality errors while the candidate was still Quarantined. The implementation intentionally requires redaction before governance and quality validation, so the actual earlier error was RedactionRequired.
- **Correction:** Updated the two tests to call mark_redacted() before exercising governance/quality rejection, and to assert that failed validation leaves the candidate in Redacted state. Production behavior was not weakened or changed.
- **Verification:** GitHub Actions run #158 (ID `48942804346`) on commit `5cc572151a1ab66ef8177a6f9de94498aac76910` passed formatting, Clippy with warnings denied, and the full workspace test suite: 81 passed, 0 failed. Run #159 (ID `48942839755`) on the subsequent Worklog-only commit `7d2d930c5c6bfc3b9cf23a8b12b1045dfdfda684` also passed formatting, Clippy, and tests. The corrected eligibility tests now exercise governance/quality gates only after satisfying the redaction precondition.
- **Next action:** Obtain CI verification for the corrected commit. If green, continue with a synthetic end-to-end dataset fixture and bounded-memory persistent writer design; keep training/model implementation deferred.

### SAKURA-LEARNING-005 — Published-trajectory to dataset end-to-end fixture
- **Status:** Implemented and CI-verified on the foundation branch.
- **Branch:** foundation/architecture-v0.1
- **Commit:** 14aaef7b195a562e5a2afc3c67b1564c432a0d89.
- **Files updated:** crates/sakura-core/tests/dataset_builder.rs.
- **Coverage:** Added one end-to-end integration test that creates a quarantined candidate, records redaction, validates all governance gates and quality, completes review/publication, constructs a TrainingExample, builds the dataset artifact, and verifies the published trajectory appears exactly once in the JSONL partitions with the expected schema and consistent manifest counts.
- **Verification:** GitHub Actions run #161 (ID 48942919656) passed formatting, Clippy with warnings denied, and the full workspace suite: 82 passed, 0 failed.
- **Limitations:** DatasetBuilder still accepts a Vec and retains the complete in-memory artifact; no persistent streaming writer or bounded-memory ingestion exists yet. Exact deduplication still requires an in-memory content index.
- **Next action:** Design a persistence API with explicit atomicity, partial-write, checksum, and memory-bound semantics before implementing it. Do not label a writer bounded-memory while input sorting and exact deduplication remain O(N) in-memory.


### SAKURA-LEARNING-006 — Atomic persistent dataset publication
- **Status:** Implemented and CI-verified on the foundation branch.
- **Goal:** Persist a completed DatasetArtifact as an immutable version without exposing partially written output.
- **Branch:** foundation/architecture-v0.1.
- **Files added:** `crates/sakura-core/src/dataset_store.rs`, `crates/sakura-core/tests/dataset_store.rs`.
- **Files updated:** `crates/sakura-core/src/lib.rs`, `docs/LEARNING_ARCHITECTURE.md`, `docs/ROADMAP.md`, `AGENT_WORKLOG.md`.
- **API:** `DatasetStore::new(root).publish(&artifact)` returns the published version path. Public errors have stable codes.
- **Publication protocol:** Validate safe single-component dataset/version identifiers; verify manifest serialization, per-split SHA-256, and JSONL line counts; create a unique staging directory under the destination parent; write each file with create-new semantics and sync it; sync the staging directory; atomically rename the complete directory to dataset_id/version; then sync the parent directory. Existing versions are rejected. A failure before rename triggers best-effort staging cleanup. A parent-directory sync failure after rename is reported distinctly as durability-uncertain because the published directory may already be visible.
- **Tests added:** Publish all four files and compare bytes; reject an existing immutable version; reject path traversal in dataset identity.
- **Important boundaries:** This persists an already-built in-memory artifact. It does not make DatasetBuilder streaming or bounded-memory: sorting, exact deduplication, and partition buffers remain O(N). No JSONL importer, external-memory deduplication, runtime-event ingestion, abandoned-staging recovery, or cross-process writer coordination is implemented. Directory sync and atomic rename behavior must be verified per target OS/filesystem; Linux CI is the current verification target.
- **TDD/CI:** Tests were committed first in commit d817fd55c56226250a9b285445f010d3681b239d. Implementation and exports followed. GitHub Actions run #172 (ID 48944894799) reached formatting and failed because the newline byte literal was over-escaped; Clippy and tests were skipped. The literal was corrected in commit 94eab9d1d3b8f8b2179df023a32aac9025238e65. No successful CI run is yet recorded for the corrected revision, so compilation, Clippy, and test success are not claimed.
- **Next action:** Obtain a green CI run, add failure-injection coverage for staging cleanup and durability reporting, then design JSONL import and external-memory deduplication before claiming bounded-memory ingestion.

 
### SAKURA-LEARNING-007 — Persisted dataset integrity verification
- **Status:** Implemented and CI-verified on the foundation branch.
- **Goal:** Verify a stored immutable dataset after publication rather than trusting that files remain unchanged.
- **API:** `DatasetStore::verify(dataset_id, version)` returns the parsed `DatasetManifest` only after checking safe identifiers, canonical manifest serialization, identity match, and all three partition SHA-256 checksums and line counts.
- **Security hardening:** Reject symlinked version directories, manifests, and partition files during verification. Stable read error codes were added.
- **Tests added:** Successful verify/manifest round-trip; partition tampering detection; Unix symlinked partition rejection; read-error code stability.
- **Files updated:** `crates/sakura-core/src/dataset_store.rs`, `crates/sakura-core/tests/dataset_store.rs`, `docs/LEARNING_ARCHITECTURE.md`, `docs/ROADMAP.md`, `AGENT_WORKLOG.md`.
- **Limitations:** A checksum in an unsigned manifest detects partition changes relative to that manifest; it does not provide authenticity against an attacker able to replace both manifest and data. Verification reads each partition fully into memory. No signature/key management, cross-process publication lock, crash-staging recovery, or bounded-memory importer is implemented.
- **Verification:** GitHub Actions run #188 (ID `48946248706`) on commit `93a7429eabb55dd4569a401ce0281e38d8785aa8` passed rustfmt, Clippy with warnings denied, and the full workspace suite: 89 passed, 0 failed. Earlier formatting-only failures were corrected before this run.
- **Next action:** Implement a streaming JSONL reader with bounded record size and incremental checksum/count verification, without deserializing directly into `TrainingExample` or bypassing publication eligibility.


### SAKURA-LEARNING-008 — Bounded streaming JSONL verification
- **Status:** Implemented and CI-verified on the foundation branch.
- **Goal:** Remove full-partition reads from persisted dataset verification while enforcing a strict per-record memory bound and validating the JSONL record shape.
- **Branch:** foundation/architecture-v0.1
- **Files updated:** `crates/sakura-core/src/dataset_store.rs`, `crates/sakura-core/src/lib.rs`, `crates/sakura-core/tests/dataset_store.rs`, `docs/LEARNING_ARCHITECTURE.md`, `docs/ROADMAP.md`, `AGENT_WORKLOG.md`.
- **API:** `DatasetStore::verify_streaming(dataset_id, version, max_record_bytes)`; existing `verify` delegates with the exported 1 MiB default `DEFAULT_MAX_JSONL_RECORD_BYTES`.
- **Implementation:** Buffered line-by-line reads; checks the record limit before extending the current line buffer; incremental SHA-256 and record counting; strict newline termination; private `DatasetRecordEnvelope` deserialization with unknown-field rejection, schema-version validation, and non-empty required strings. The verifier never deserializes into `TrainingExample`, so it cannot bypass published-candidate construction.
- **Tests added:** valid streaming verification; per-record size cap; malformed JSON rejection while the manifest checksum is deliberately updated to isolate parsing; missing final newline rejection; stable new error codes. Tests were committed before implementation. The GitHub workflow lookup returned no run/status for the test-first commit, so no behavioral RED run is claimed.
- **Limitations:** This is bounded-memory verification of already-persisted JSONL, not a streaming dataset builder/importer. `DatasetBuilder` still takes a Vec, sorts and deduplicates in memory, and builds complete split buffers. The manifest remains unsigned; checksums do not authenticate the publisher. Cross-process locking and symlink race protection are not provided.
- **Verification:** GitHub Actions run #209 (ID `48946983282`) on commit `2d33e32870fbaf8023a2f3c982aa1e1d4790785c` passed rustfmt, Clippy with warnings denied, and the full workspace suite: 94 passed, 0 failed. The first implementation CI attempt exposed a compatibility regression in error precedence (malformed tampered data was reported before its checksum mismatch); the verifier now completes the incremental digest before returning record-shape errors, preserving the existing checksum-tampering contract. A subsequent run passed all checks.
- **Next action:** Design a provenance-preserving streaming import interface and disk-backed exact deduplication before claiming end-to-end bounded-memory dataset construction.


### SAKURA-LEARNING-009 — Provenance-aware streaming import and disk-backed deduplication
- **Status:** Implemented and CI-verified on the foundation branch.
- **Goal:** Import governed JSONL trajectories incrementally, verify their authoritative provenance and content, perform exact deduplication without an in-memory corpus index, and atomically publish deterministic Train/Validation/Test partitions.
- **Branch:** foundation/architecture-v0.1
- **Files added:** `crates/sakura-core/src/dataset_import.rs`, `crates/sakura-core/tests/dataset_import.rs`, `crates/sakura-core/tests/dataset_import_payload_provenance.rs`.
- **Files updated:** `crates/sakura-core/src/learning.rs`, `crates/sakura-core/src/dataset.rs`, `crates/sakura-core/src/dataset_store.rs`, `crates/sakura-core/src/lib.rs`, `crates/sakura-core/Cargo.toml`, `docs/LEARNING_ARCHITECTURE.md`, `docs/ROADMAP.md`, `AGENT_WORKLOG.md`.
- **API:** `DatasetImporter::new(store, config, options).import(reader, resolver)`; public `PublishedTrajectoryResolver`, `PublishedTrajectory`, `DatasetImportOptions`, `DatasetImportError`, and `training_payload_sha256`.
- **Trust model:** Input records are claims only. A trusted resolver must load the authoritative published candidate, source reference, group ID, event range, and reviewed-content digest. The importer rejects missing/failed resolution and every metadata or payload mismatch; only after those checks does it call `TrainingExample::from_published`. It never constructs TrainingExample via direct deserialization.
- **Content integrity:** Canonical SHA-256 is length-prefixed over UTF-8 input and target fields. The digest comes from the resolver, is checked at import, is persisted in v2 provenance, and is recomputed again by `DatasetStore::verify` from the saved content.
- **Resource path:** Input uses a bounded JSONL reader. Exact duplicate candidates are found via a SQLite SHA-256 index in the staging directory and then confirmed by exact field comparison. Duplicate trajectory IDs are rejected; duplicate payload representative selection is deterministic (lowest trajectory ID). SQLite cache defaults to 8,192 KiB; temporary storage is file-backed and memory mapping is disabled. Split files are streamed incrementally with per-record output bounds, incremental checksums/counts, file sync, manifest creation, and atomic staging-directory publication.
- **Tests:** Synthetic resolver-backed successful publication; forged source reference; missing trajectory; duplicate trajectory IDs; order-independent disk-backed dedup; input and generated-output record limits; unreviewed candidate construction rejection; payload digest boundary ambiguity; payload tampering rejection; invalid digest rejection; persisted payload tampering rejection even when the partition checksum is recomputed; resolver unavailable vs integrity failure; four-file publication with no scratch database leakage; rejection of symlinked dataset-parent directories in both legacy and streaming publication paths.
- **Important boundaries:** The resolver is a trusted application adapter and must validate the original governance evidence; the importer itself does not redact content or grant consent/licenses. Configured record/page-cache budgets are not a hard process RSS cap. The original DatasetBuilder remains an in-memory API. Static symlinked dataset-parent paths are rejected, but TOCTOU symlink races are not fully eliminated. No automatic FileEventStore adapter, semantic near-duplicate detection, cross-process publication lock, crash-staging recovery, or signed manifest/authenticity is implemented.
- **Verification:** GitHub Actions run #286 (ID `48949825936`) on commit `0b637596360a37a211681ed5370560b67feae785` passed `cargo fmt --all -- --check`, Clippy with `-D warnings`, and the full workspace test suite: 110 passed, 0 failed. This run includes explicit SQLite memory-map disablement, native-path sidecar cleanup, and symlinked dataset-parent rejection.
- **Next action:** Continue with a separate milestone for near-duplicate contamination detection, trusted event-store resolver integration, or signature-backed manifest authenticity; do not broaden the importer without a separately reviewed design.


### SAKURA-LEARNING-010 — Persistent provenance registry
- **Status:** Implemented and CI-verified on the foundation branch.
- **Goal:** Replace in-memory-only resolver fixtures with a durable metadata registry that survives process restarts and can serve the streaming dataset importer.
- **Branch:** foundation/architecture-v0.1
- **Files added:** `crates/sakura-core/src/provenance_registry.rs`, `crates/sakura-core/tests/provenance_registry.rs`.
- **Files updated:** `crates/sakura-core/src/learning.rs`, `crates/sakura-core/src/lib.rs`, `docs/LEARNING_ARCHITECTURE.md`, `docs/ROADMAP.md`, `README.md`, `AGENT_WORKLOG.md`.
- **API:** `ProvenanceRegistry::open(path)`, `register_published(&PublishedTrajectory)`, `resolve(trajectory_id)`; `ProvenanceRegistry` implements `PublishedTrajectoryResolver`.
- **Persistence:** SQLite schema v1 with application ID and user-version checks; unknown schemas are rejected; `quick_check(1)` on open; DELETE journaling; FULL synchronous mode; five-second busy timeout; mmap disabled; file-backed temporary storage.
- **Record model:** Stores trajectory ID, task type, capability, inclusive event range, opaque source reference, stable group ID, and canonical payload SHA-256. It deliberately stores no input/target text. Event sequence numbers are 8-byte big-endian BLOBs to preserve the entire `u64` range.
- **Mutation policy:** Unique trajectory IDs; IMMEDIATE transactions; duplicates are rejected without overwriting existing records; SQL UPDATE/DELETE triggers enforce append-only behavior through the normal schema/API. SQLite coordinates local concurrent writers.
- **Resolver behavior:** Reconstructs a published metadata projection through a crate-private constructor. Missing records return `None`; missing/unavailable DB maps to `ProvenanceResolutionError::Unavailable`; malformed stored metadata maps to `IntegrityFailure`. Integration test closes and reopens the registry, then uses it directly with `DatasetImporter` to publish and verify a dataset.
- **Tests:** restart persistence and metadata-only storage; duplicate ID non-overwrite; missing ID; append-only SQL guards; symlink database path rejection; corrupt record fail-closed mapping; persistent registry-to-importer integration; missing database unavailable mapping; missing-schema-object integrity failure; unsupported schema rejection; full-width `u64` event sequence round-trip.
- **Trust boundaries:** This is a durable publication index, not a standalone authorization authority. The application service allowed to call `register_published` remains trusted and must verify actual redaction, authorization, consent, licensing, privacy, quality, and review evidence. The registry does not fetch/verify event-store ranges, persist signed governance evidence, support revocation, sign records, or protect against an owner who can alter the SQLite file/drop triggers. Static symlink checks do not eliminate TOCTOU races.
- **Verification:** GitHub Actions run #309 (ID `48985176990`) on source commit `b082e50b92fce1dd6d830914e7b249522e79b893` passed `cargo fmt --all -- --check`, Clippy with `-D warnings`, and the full workspace suite: 120 passed, 0 failed. The test-first commit `4b3d10c80cc44a4b9dbc054e63be33a5521218f6` failed at compile time as expected because the registry API did not yet exist. A subsequent regression test confirms missing schema objects map to an integrity failure rather than an availability result.
- **Next action:** Build the trusted publication adapter that verifies authoritative event-store contents and governance evidence before it calls `register_published`; keep signatures/revocation as separately reviewed security work.


### SAKURA-LEARNING-011 — Trusted publication adapter
- **Status:** Implemented and CI-verified on the milestone branch.
- **Branch:** `milestones/learning-011-012`
- **Base:** `foundation/architecture-v0.1` at `7a51a489b1fa5c94afa45bcb1a8a2197e1843f3c`.
- **Goal:** Add the missing trusted application gate before persistent provenance registration.
- **Files added:** `crates/sakura-core/src/publication.rs`, `crates/sakura-core/tests/trusted_publication.rs`.
- **Files updated:** `crates/sakura-core/src/lib.rs`, `.github/workflows/ci.yml`, `docs/LEARNING_ARCHITECTURE.md`, `docs/ROADMAP.md`, `AGENT_WORKLOG.md`.
- **API:** `TrustedPublicationService`, `TrustedPublicationRequest`, `TrustedPublicationResult`, `GovernanceEvidence`, and `EvidenceStatus`.
- **Behavior:** Requires an already-Reviewed candidate; six explicit Approved governance decisions and non-empty reviewer/evidence references; non-empty task/source/group IDs; a valid request event range exactly matching the candidate; every event in the inclusive range present and assigned to the claimed task; and a recomputed length-prefixed SHA-256 of the supplied input/target. Only after these checks does it transition the candidate to Published and call `ProvenanceRegistry::register_published`.
- **Privacy:** Input and target are retained only for digest calculation. No prompt/target text is added to FileEventStore or ProvenanceRegistry. Event detail is not interpreted as training content.
- **Trust boundary:** GovernanceEvidence is a serializable snapshot that production callers must load from a persisted, access-controlled governance source. This adapter validates its statuses and opaque references but does not fetch/authenticate the evidence, authenticate the caller/reviewer, or persist the evidence body. Direct `register_published` remains public for compatibility and trusted tests; production must use this service. This is not cryptographic publisher authentication.
- **Tests:** End-to-end publication → registry restart → DatasetImporter → DatasetStore verification; missing event at range end; wrong task in range; unknown and denied governance; unreviewed candidate; duplicate trajectory ID non-overwrite; changed target digest and failed import of the original text.
- **TDD/CI:** Test-first commit `df761e77e873ec9ad04e9c9275b6c322bb271bff` reached the expected compile-time RED failure because the new API did not exist. Final code verification is GitHub Actions run #318 (ID `48986538212`) on code commit `163919811e65de8d80194bf720e5a3f5b829af94`: `cargo fmt --all -- --check` passed; Clippy with `-D warnings` passed; `cargo test --workspace` passed 127 tests, 0 failed. CI was enabled for `milestones/**` branches because the original workflow only selected main and the foundation branch.
- **Remaining limits:** No cryptographic signatures, revocation, evidence-body storage, caller authentication, event-format changes, or sandboxing. The event log proves only that the requested task ID has a contiguous sequence range in that opened log; it does not prove that the event detail contains the reviewed training content.
- **Next action:** SAKURA-LEARNING-012 — deterministic persisted dataset quality report, cross-split normalized exact check, and append-only accept/quarantine/reject sidecar decisions. Do not start it unless this milestone's checks are green.


### SAKURA-LEARNING-012 — Dataset quality report and near-duplicate gate
- **Status:** Implemented and CI-verified on the milestone branch.
- **Branch:** `milestones/learning-011-012`
- **Goal:** Audit an already-published immutable dataset version, report split integrity, detect normalized cross-split duplicates, and persist one terminal quality decision without building or rewriting datasets.
- **Files added:** `crates/sakura-core/src/dataset_quality.rs`, `crates/sakura-core/tests/dataset_quality.rs`.
- **Files updated:** `crates/sakura-core/src/dataset_store.rs`, `crates/sakura-core/src/lib.rs`, `docs/LEARNING_ARCHITECTURE.md`, `docs/ROADMAP.md`, `AGENT_WORKLOG.md`.
- **API:** `DatasetQualityService::evaluate`, `reject`, and `decision`; `DatasetQualityReport`; `DatasetQualityDecision`; `DatasetQualityError`.
- **Verification path:** Calls the existing streaming `DatasetStore::verify` before scanning and again after scanning. Reports manifest schema, seed, preprocessing revision, split counts/checksums, trajectory-ID uniqueness, group split isolation, algorithm ID, collision count/references, terminal decision, reason, and report SHA-256.
- **Near-duplicate algorithm:** `normalized-whitespace-lowercase-v1`; uses Unicode-aware `split_whitespace` and standard-library `char::to_lowercase` on input/target pairs across different splits only. It does not report same-split normalized matches. Rust std does not expose full Unicode case-folding; this implementation is explicitly lowercase, not full casefold or Unicode normalization.
- **Decision persistence:** Separate `.sakura-dataset-quality.sqlite3` sidecar, keyed by dataset ID/version, stores canonical report bytes and digest. Accepted is explicit; collision, duplicate trajectory ID, or group leakage quarantines; manual rejection requires a non-empty reason. Normal UPDATE/DELETE operations are blocked by SQLite triggers. Exact same report evaluation is idempotent; changing a terminal decision/report is rejected. Unknown has no row and is never treated as accepted.
- **Immutability:** Quality decisions do not rewrite or delete dataset files. Version verification happens before a decision can be written or read; checksum/record failure prevents acceptance.
- **Tests:** Clean accepted report; train/validation normalized collision quarantines without changing dataset bytes; exact duplicates removed by DatasetBuilder do not count as cross-split hits; group leakage detected after a deliberately modified and rechecksummed partition; checksum tampering prevents sidecar creation; reject-to-accept transition rejected; report bytes/hash stable; empty rejection reason rejected.
- **TDD/CI:** Test-first commit `08568b5e7b24920039dc7f02942aaaeebad97051` passed formatting and failed at compile time as expected because the quality API did not exist. Final GitHub Actions run #329 (ID `48987499899`) on implementation commit `accdfdf47fd999e43be4cf843977e3a1ce51afbe` passed `cargo fmt --all -- --check`, Clippy with `-D warnings`, and `cargo test --workspace`: 135 passed, 0 failed.
- **Remaining limits:** Normalized keys and ID/group indexes are held in memory (O(N)); this is not a hard bounded-RSS quality index. The standard-library algorithm is Unicode lowercase, not full Unicode case folding or normalization. No semantic/embedding near-duplicate detection, PII detection, signatures, manifest authenticity, revocation, or training/model code. SQLite triggers are not protection against an owner who can replace the sidecar/drop triggers; static symlink checks do not eliminate TOCTOU races.
- **Next action:** Learning data quality gates are implemented; review the combined 011/012 branch and decide whether to merge. No tokenizer, neural model, optimizer, checkpoint, or training loop was added.


### SAKURA-LEARNING-013 — Quality decision sidecar integrity hardening
- **Status:** Implemented and CI-verified.
- **Branch:** `milestones/learning-011-012`
- **Task:** Independently review the SAKURA-LEARNING-011/012 publication and quality trust boundaries, then harden quality decision retrieval.
- **Finding fixed:** `DatasetQualityService::decision` previously returned the sidecar decision column without validating the stored report body. A malformed or inconsistent `report_json` could therefore be masked by a healthy SQLite database and a valid dataset.
- **Implementation:** The decision lookup now parses the stored `DatasetQualityReport`, requires exact canonical-byte round-trip, checks the dataset/version/decision/reason/digest columns, recomputes the SHA-256 over the canonical report body, and checks collision-count consistency. It also compares the report's schema, seed, preprocessing revision, split counts, and split checksums against the manifest from the current `DatasetStore::verify`.
- **Files changed:** `crates/sakura-core/src/dataset_quality.rs`, `crates/sakura-core/tests/dataset_quality.rs`, `docs/LEARNING_ARCHITECTURE.md`, `docs/ROADMAP.md`, `AGENT_WORKLOG.md`.
- **Tests added:** Corrupted sidecar report JSON must fail with `dataset_quality.corrupt_report`; a record changed and rechecksummed together with its manifest must invalidate the previous quality decision.
- **TDD evidence:** The sidecar-corruption regression was introduced in test commit `7cfd4f2c9f3700355abbce9fa4859618250f9b8f`; its first CI attempt exposed the missing `CorruptReport` API at compile time. The fixture was corrected to restore the expected SQLite trigger schema after controlled mutation. The stale-manifest regression was then run against a temporary implementation without manifest binding on commit `87b69bfebebd8f3aa4b1f94fae945dfd4730b620`; CI run #348 failed specifically at `rechecksummed_dataset_changes_invalidate_its_previous_quality_decision` (9 passed, 1 failed), reproducing the issue. The manifest-binding fix is commit `76857fc4ceea18bcc9473e1c47c70801921136b1`. Final GitHub Actions run #350 (ID `48991292424`) on branch head `3055513399cb5bd69aee9a9a01b80b3dc891d8dc` passed `cargo fmt --all -- --check`, Clippy with `-D warnings`, and `cargo test --workspace`: 137 passed, 0 failed.
- **Review findings retained as explicit limitations:** The publication adapter checks that `source_ref` is non-empty but does not resolve it to an authenticated event-store identity; the trusted host application must supply the authoritative mapping. Governance evidence statuses and refs are caller-supplied snapshots; the service does not authenticate the reviewer or fetch the persisted evidence. The event store is a local snapshot without cross-process writer coordination. These are documented trust-boundary limits, not cryptographic guarantees.
- **Deliberately not built:** Signatures, trusted key management, revocation, source-ref authority service, distributed event-store locking, full sandboxing, PII detection, semantic near-duplicate detection, tokenizer, model, optimizer, checkpoint, and training loop.
- **Next action:** Product Owner review of the remaining publication-source and governance-evidence authority boundary before any production ingestion or training use. Do not treat unsigned local sidecars as adversarially authentic.


### SAKURA-LEARNING-014 — Trusted source and governance authority contracts
- **Status:** Implemented and CI-verified.
- **Branch:** `milestones/learning-014`
- **Base:** `milestones/learning-011-012` at `295dce1a4a79b0626d7a5b8e85fa7d51c8a50177`.
- **Goal:** Close the gap where a non-empty source reference and caller-supplied Approved evidence snapshot could pass publication without resolving either from an authoritative host registry.
- **API added:** `TrustedSourceRecord`, `TrustedSourceResolver`, `GovernanceEvidenceResolver`, and `SourceAuthorityError`. `TrustedPublicationService::new` now requires both resolvers.
- **Source checks:** Resolve the requested source reference; require exact source-ref equality, binding to the same opened event-store path, and exact group/isolation binding.
- **Governance checks:** Resolve the opaque evidence reference independently; require the canonical record to bind to the exact trajectory ID, task ID, source reference, and group ID; require all six governance statuses to be Approved and reviewer/evidence references to be non-empty. A caller-supplied snapshot cannot grant approval; it can only make the gate stricter.
- **Failure behavior:** Missing source, source mismatch, missing evidence, evidence-scope mismatch, resolver unavailability, and resolver integrity failure all fail closed with stable error codes. Registry insertion remains after all authority, event-range, task, and payload-digest checks.
- **Tests added/updated:** Successful publication through authority fixtures; forged/unresolved source; source bound to a different event log; governance evidence bound to a different task; denied/unknown governance; missing evidence; authority backend unavailable; authority integrity failure; existing end-to-end import, event-range, task ownership, duplicate-ID, and payload-digest regressions adapted to explicit resolvers.
- **Files changed:** `crates/sakura-core/src/publication.rs`, `crates/sakura-core/src/lib.rs`, `crates/sakura-core/tests/trusted_authority.rs`, `crates/sakura-core/tests/trusted_publication.rs`, `docs/LEARNING_ARCHITECTURE.md`, `docs/ROADMAP.md`, `AGENT_WORKLOG.md`.
- **TDD evidence:** The authority regression suite was committed before the implementation in test-first commit `dac0c9ee92645202ccd6e4c097f1f90e6ba15938`. No RED result is claimed because no workflow run was returned for that isolated test commit. Intermediate CI attempts exposed formatting-only issues and one test-fixture API mismatch; each was corrected. Final GitHub Actions run #379 (ID `48993455074`) on code commit `3c59376e8891b2536485f9e4cd2ecb91cd4b0a7e` passed `cargo fmt --all -- --check`, Clippy with `-D warnings`, and `cargo test --workspace`: 145 passed, 0 failed.
- **Explicit limits:** The new resolver traits are host-supplied authority contracts, not concrete persistence backends. No SQLite source/governance authority store, reviewer authentication, signatures, key management, revocation, cryptographic source identity, or owner-resistant tamper evidence has been implemented. Production ingestion must remain disabled until audited durable resolvers and actor authentication are supplied. File path binding does not eliminate filesystem replacement/TOCTOU races.
- **Verification:** 16 test suites plus the doc-test target completed; the new authority suite contributes 8 passing tests. No dependencies were added.
- **Next action:** Implement a concrete durable source/governance authority backend, reviewer authentication, and revocation semantics before allowing any production ingestion or training.


### SAKURA-LEARNING-015/016 — Durable authority and reviewer governance
- **Status:** Completed and CI-verified on `milestones/learning-015-016` (no merge/PR).
- **Base:** `milestones/learning-014` at `3b0c53230ea2cc21e9a9dfef7ee5951df033afba`.
- **Approved scope:** SAKURA-LEARNING-015 implements durable SQLite source/governance authority stores; SAKURA-LEARNING-016 adds authenticated reviewer decision recording and append-only evidence revocation.
- **Design constraints:** Reuse existing `rusqlite` and `sha2` dependencies; no production ingestion enablement, no training, no main-branch changes, no PR or merge without Product Owner request. Authority data is metadata-only. Host identity/key management remains an explicit trust boundary unless a reviewed local authenticator is implemented.
- **TDD:** Add persistence, restart, immutability, and fail-closed resolver tests before implementation. CI outcome is pending and must be reported exactly.
- **Files planned:** `crates/sakura-core/src/authority_store.rs`, `crates/sakura-core/tests/authority_store.rs`, `crates/sakura-core/src/lib.rs`, `docs/LEARNING_ARCHITECTURE.md`, `docs/ROADMAP.md`, `AGENT_WORKLOG.md`.
- **Next action:** Product Owner review of the trust boundaries and deployment plan; keep production ingestion disabled until host key management and deployment controls are reviewed.


#### SAKURA-LEARNING-015 implementation update
- **Status:** Completed; CI run #386 passed 149 workspace tests.
- **Implementation:** Added `SqliteAuthorityStore` with versioned SQLite schema, source bindings, canonical governance evidence, append-only UPDATE/DELETE triggers, duplicate rejection, schema/application-ID checks, quick integrity check, symlink/non-regular-file checks, busy timeout, and resolver trait implementations.
- **Trust boundary:** Persists host-supplied records; it does not authenticate the host process or reviewer, sign records, provide revocation, or resist an administrator replacing the database. SAKURA-LEARNING-016 addresses authenticated decision recording and revocation; production ingestion remains disabled.
- **Tests:** Persistence across reopen, immutable duplicate rejection, unknown-reference behavior, and fail-closed empty-reference behavior. CI is the executable verification source; no local cargo run is claimed.
- **Next action:** SAKURA-LEARNING-016 completed; see its final verification below.


- **CI correction:** GitHub Actions run #385 (ID `48994608863`) on implementation commit `fe2ff9c2d568a2218733f1f04ae9d58c6724f98c` failed at `cargo fmt --all -- --check` only; Clippy and tests were skipped. The failure was formatting-only in the new module and test import list. The exact rustfmt diff was applied. No compile/test success is claimed until a new CI run completes.


### SAKURA-LEARNING-016 — Authenticated reviewer decisions and revocation
- **Status:** Completed and CI-verified; see final run #402 below.
- **Base:** SAKURA-LEARNING-015 implementation commit `6467903dc4b5be6b20552e7291bc545e71d22f9d`.
- **SAKURA-LEARNING-015 verification:** GitHub Actions run #386 (ID `48994763398`) passed formatting, Clippy with `-D warnings`, and `cargo test --workspace`: 149 passed, 0 failed (18 test targets including doc-tests).
- **016 design:** HMAC-SHA-256 reviewer proofs with host-resolved per-reviewer keys and key IDs; bounded proof lifetime; constant-time signature comparison; unique persisted nonces; atomic evidence registration; append-only revocation records. Only the reviewer who created an evidence record may revoke it in this milestone. Key provisioning/rotation and the trusted host clock remain host responsibilities.
- **TDD:** Added tests for authenticated approved evidence, rejection of unsigned approval, forged/expired proofs, nonce replay, successful revocation, and cross-reviewer revocation denial. Implementation must migrate the existing v1 authority schema to v2 without losing records.
- **Production boundary:** No ingestion enablement, no PR, no merge, and no main changes. SQLite remains local and is not owner-resistant against database replacement.
- **Next action:** Product Owner review of HMAC key provisioning, trusted-clock integration, and deployment identity policy before enabling production ingestion.


- **SAKURA-LEARNING-016 implementation update:** HMAC-SHA-256 reviewer proofs, host-resolved key IDs, bounded expiry, constant-time signature comparison, persistent nonce replay protection, authenticated approval recording, and append-only self-revocation have been implemented. SQLite schema v1→v2 migration is included. New databases initialize directly at v2. CI verification is pending; no completion claim until all checks pass.

- **CI correction:** GitHub Actions run #389 (ID `48995296255`) on implementation commit `67e2f16667be0b52a55ade1e2599f7c54da5b522` failed at `cargo fmt --all -- --check` only; Clippy and tests were skipped. Applied the exact rustfmt changes to the authority module and reviewer governance tests. The next run is the executable verification gate.

- **CI correction 2:** GitHub Actions run #390 (ID `48995367736`) on formatting commit `c5b4ca790252e30c74a80c7aeff2da348db81751` found one remaining rustfmt difference in the public re-export line in `lib.rs`; Clippy/tests were skipped. The re-export is now formatted and the internal `AuthenticatedReviewer` type is no longer exported. Awaiting the next CI run.


- **Security review correction:** Reviewer proofs now bind the operation, evidence reference, and canonical metadata/revocation scope digest, not merely the actor and nonce. This prevents a valid proof from being substituted to approve different evidence or revoke a different item/reason. Tests now sign exact operation scopes.


- **Proof binding refinement:** Tests now construct and sign the complete action/resource/scope tuple. Reviewer identity, key ID, nonce, operation, resource, canonical metadata digest, and validity window are all covered by HMAC.


- **Additional regression coverage:** Added exact-scope substitution rejection and a simulated schema-v1 database migration test proving that existing source/evidence records survive the v1→v2 upgrade. Updated the test HMAC helper to iterator-based XOR to keep Clippy clean.


- **Formatting correction:** Run #393 (ID `48995588830`) failed only at rustfmt; Clippy/tests were skipped. Applied the exact rustfmt diff to the authority module and reviewer tests, preserving the additional migration and scope-substitution regressions.


- **Formatting correction 3:** Run #395 (ID `48995710504`) found only test import ordering and one extra blank line in `reviewer_governance.rs`; implementation module formatting passed. Corrected both; awaiting full CI.


### SAKURA-LEARNING-016 auditability refinement
- **Status:** Completed; full reviewer action metadata is persisted and queryable.
- **Goal:** Persist the exact authenticated action, resource, signed scope, signature digest, key ID, validity window, nonce, and recorded timestamp, and expose a read-only audit lookup. The nonce ledger should double as an append-only reviewer decision audit, not merely a replay filter.
- **TDD:** Added a test that queries both an approval and its later revocation by reviewer/key/nonce and checks the exact resource/scope/action plus signature digest and recorded timestamp.
- **Next action:** Extend schema-v2 nonce rows with signed action metadata and implement the read-only audit query without storing raw HMAC signatures or secret keys.


- **Auditability implementation:** The append-only nonce ledger now also stores the exact action, resource reference, canonical scope digest, signature digest, key ID, proof issue/expiry times, and recorded time. Added a read-only `reviewer_decision` lookup. Raw HMAC signatures and secret keys are not stored.


- **Audit persistence fix:** The nonce-consumption transaction now writes the full verified decision metadata into the append-only ledger (operation/resource/scope/signature digest/key/times), so the audit lookup is backed by durable rows rather than an uncorrelated replay marker.


- **Formatting correction 4:** Run #399 (ID `48996007876`) found only extra blank lines before the reviewer audit API and its test; formatting/lint/test execution was otherwise blocked at the format gate. Removed the blank lines and will rerun CI.


- **Cryptographic primitive verification:** Added an RFC 4231 HMAC-SHA-256 known-answer unit test (test case 1) so the production HMAC implementation is checked against an independent standard vector rather than only against a duplicated test helper.


- **Formatting correction 5:** Run #401 (ID `48996195698`) found only one extra blank line before the RFC 4231 unit-test module; removed it. The next CI run will execute the known-answer test and full workspace checks.


### Final verification — SAKURA-LEARNING-015/016
- **Status:** Both milestones completed on the isolated branch `milestones/learning-015-016`.
- **Final verified implementation commit:** `45bf2fdf609b4e8a91144ea5fa99e1d8ec3f42e6` (subsequent commits are documentation-only).
- **Base:** `milestones/learning-014` at `3b0c53230ea2cc21e9a9dfef7ee5951df033afba`.
- **Final implementation CI:** GitHub Actions run #402 (ID `48996241913`) completed successfully: `cargo fmt --all -- --check`, Clippy with `-D warnings`, and `cargo test --workspace`; 159 passed, 0 failed across 19 test targets including doc-tests. This includes the RFC 4231 HMAC-SHA-256 known-answer test, proof scope substitution regression, nonce replay, revocation, audit lookup, and v1→v2 migration coverage.
- **SAKURA-LEARNING-015:** Versioned SQLite source/governance authority store, immutable source/evidence rows, durable resolver implementations, restart persistence, schema integrity checks, and transactional v1→v2 migration.
- **SAKURA-LEARNING-016:** HMAC reviewer proof verification, per-reviewer/key-ID lookup contract, bounded expiry, exact action/resource/scope binding, constant-time signature comparison, nonce replay prevention, append-only reviewer audit ledger, authenticated evidence registration, self-revocation, and resolver fail-closed behavior for revoked evidence.
- **Dependencies:** No new crates added; existing `rusqlite` and `sha2` reused.
- **Explicit limits:** HMAC key provisioning/rotation/removal and trusted clock are host responsibilities. A reviewer may revoke only their own evidence; no administrator override or quorum is implemented. SQLite is local and not owner-resistant against privileged database replacement or schema tampering. Production ingestion/training remains disabled pending deployment security review.
- **Documentation:** Final roadmap normalization commit `473794cdebf50b827daf3fda3c0eb4294874d5be`; it changes only line breaks in `docs/ROADMAP.md`.
- **Repository safety:** `main` remained at `d11e1dae577dfaa3c54c054316654069244c96da`; no PR opened, no merge performed, and no production ingestion enabled.
- **Next action:** Product Owner review; do not merge or enable production ingestion without explicit approval.


### SAKURA-HEART-001 — First runtime-hosted linear training pulse
- **Status:** Implemented; CI verification pending. Do not mark complete until all five acceptance tests and the full workspace checks pass.
- **Branch:** `milestones/heart-001`, created from `milestones/learning-015-016` at base commit `9813ecc86ac33f79839db4a84492daaebab7fd72`.
- **Scope:** Added a deterministic, dependency-free 256-byte-vocabulary linear model (`y = Wx + b`), SGD updates, mean squared error, fixed in-code training text, fixed prediction input, and a stable key-value output. No tokenizer, external dataset, model backend, Burn, Candle, or persistence was added.
- **Worker contract:** `heart.trainer` advertises only the exact capability `model.step`. Requests use `seed=<u64> steps=<positive-u32>`; the scheduler's per-task step budget is the only execution ceiling. Malformed requests fail with `heart.invalid_request` before consuming a scheduler step. Prediction is the model's argmax for the fixed training-pattern byte `a`, constrained by the 256-output vocabulary.
- **Runtime integration:** Extended the existing Worker contract with a default step-budget-aware execution method. Existing workers still consume one scheduler step per invocation; HeartTrainer consumes one scheduler step before each SGD update. WorkerStarted, TaskCompleted, and TaskFailed continue through WorkerExecutor and the supplied EventSink. Acceptance tests use InMemoryEventSink only; no EventStore was introduced.
- **TDD RED evidence:** Five acceptance tests were committed before implementation in commit `a2c3537620d0f3771e60cd2e027ff316c0a53798`. After a formatting-only correction, CI run #495 (ID `49025925786`) passed formatting and failed Clippy compilation exactly because `sakura_core::heart` did not yet exist; tests were skipped. This is the expected RED signal.
- **Implementation commits:** `e8c3935891601e6e747433b47e7214b106358e24` (trainer), `c6f8bdfadee4cc4abb3121eb705677409a00c8f1` (one-hot target correction), `880daf7c58de40d80970575a1423b712395a5329` (per-operation scheduler step-budget hook), and `a895ffc105e158d738baa5a14cf27b0210dda522` (module export).
- **Governance boundary:** L0 remains open. Its only remaining item is connecting the eligibility lifecycle to the provenance-aware redaction/review interface. No L0 authority, publication, dataset-quality, or dataset-import files were changed by this milestone.
- **Verification:** CI for implementation commits is in progress. No GREEN claim is made yet. Final status must be based on the latest branch-head workflow after all changes.
- **Next:** Resolve any CI findings, prove all five acceptance criteria, run full `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, and `cargo test --workspace`, then append exact final CI evidence. If loss does not decrease, keep this milestone open.


### SAKURA-HEART-001 — Final acceptance verification
- **Status:** Acceptance criteria met; implementation and full workspace CI verified on Linux.
- **Latest code/test commit:** `ea553e77013c84760d8fc357555ec2f33303a7bd`.
- **CI:** GitHub Actions run #505 (ID `49026311049`) completed successfully for that commit. `cargo fmt --all -- --check` passed, `cargo clippy --workspace --all-targets -- -D warnings` passed, and `cargo test --workspace` passed. The dedicated `heart_worker` integration suite reports 5 passed, 0 failed.
- **Acceptance evidence:** (1) fixed-seed training reduced loss; (2) repeated seed/step count produced identical output metrics; (3) executor registered `heart.trainer`, matched `model.step`, and emitted WorkerStarted then TaskCompleted; (4) malformed seed returned `heart.invalid_request`, consumed zero scheduler steps, and emitted TaskFailed; (5) with a one-step TaskRecord budget and a two-step training request, the first SGD update consumed the single step and the next was rejected as `task.step_budget_exceeded`, leaving the task Failed with one step used and a TaskFailed event.
- **Prediction:** The output's `prediction` is the actual argmax over 256 model logits for fixed input byte `a` from the in-code training pattern. It is not asserted to be the correct next byte; loss reduction is the learning criterion.
- **Scope confirmation:** No new dependency, tokenizer, dataset ingestion, BPE, checkpoint persistence, Burn, Candle, or EventStore integration. No authority/publication/dataset governance file changed. L0 remains open; its remaining redaction/review integration is explicitly outside Heart-001. No merge, PR, or main-branch change was made.
- **Next milestone gate:** Implement save/load for these same linear weights before considering the larger Burn-backed F4 prototype. Do not start BPE, dataset integration, or a backend implementation as part of Heart-001.


### SAKURA-HEART — Three-milestone roadmap approval and HEART-002 kickoff
- **Product Owner decision:** All three roadmap milestones HEART-002, HEART-003, and HEART-004 approved together on 2026-12-13. Execution remains gated and sequential; later milestones do not begin until the prior milestone's acceptance criteria and CI pass.
- **Planning record:** `planning/heart-next-three`; approval recorded in `docs/HEART_NEXT_THREE_MILESTONES.md`.
- **Implementation branch:** `milestones/heart-002`, based directly on completed HEART-001 commit `4a7ea831e156e4e584fda6436cd2315e77dfd560`.
- **TDD start:** Added `crates/sakura-core/tests/heart_checkpoint.rs` first in commit `86380494247f3b4aa687a288a34cb02da99571f0`. It specifies round-trip prediction/loss parity, resumed-training parity, truncated/unsupported-version rejection, shape/non-finite validation, stable filesystem errors, oversized-file rejection, and preservation of an existing checkpoint after a failed save.
- **CI/TDD evidence:** Run #508 (ID `49027490939`) failed only at `cargo fmt --all -- --check` because of one formatting difference in the new test file; Clippy and tests were skipped. The exact rustfmt correction was committed in `e5ef79328787e5aad01323bfba086cf3e9c06968`. Run #509 (ID `49027519565`) was triggered by the worklog-only commit before the correction and also failed at the same formatting gate. Run #510 (ID `49027542910`) for the formatting-corrected commit is queued at the time of this update. No compile-time RED result is claimed yet; inspect run #510 before proceeding.
- **Implementation status:** No checkpoint implementation has been added yet. HEART-002 remains in progress.
- **Next action:** Confirm CI trigger/run status, then implement the smallest versioned checkpoint API that satisfies these tests; run the focused checkpoint suite and full workspace checks. Do not begin HEART-003 until HEART-002 passes.


### HEART-002 — checkpoint implementation added
- **TDD RED confirmation:** CI run #511 (ID `49027562884`) passed `cargo fmt --all -- --check` and failed Clippy compilation exactly because the new tests could not import `HeartModel` and `HeartModelError` from `sakura_core::heart`. The test job was skipped. This is the expected compile-time RED signal; no acceptance tests had run yet.
- **Implementation commit:** `059fcb0d1a2fa173445aa826b320258cf8404fc2` adds a version-1 JSON checkpoint for the existing 256×256 linear weights, 256 biases, seed, vocabulary metadata, and training-step cursor. It adds `HeartModel::new/train_steps/predict/loss/save_checkpoint/load_checkpoint` and stable error codes.
- **Validation design:** Checkpoint reads are size-bounded (2 MiB), validate version, vocabulary, exact parameter shapes, and finite numeric values before constructing a live model. Writes use a unique same-directory temporary file, flush/sync, then rename; failed writes clean up the temporary file. No model mutation occurs during load.
- **Compatibility:** The Heart-001 `HeartTrainer` execution contract and its training loop remain unchanged. No new dependency was added; existing serde/serde_json dependencies are reused.
- **Verification status:** Implementation has been committed but has not yet passed CI. Do not mark HEART-002 complete until focused checkpoint tests and full format/Clippy/workspace tests pass. Inspect the new branch-head CI, fix actual failures, and record exact run IDs.
- **Scope boundary:** No HEART-003 backend work, external data, tokenizer, L0 governance changes, PR, merge, or main-branch change.


- **Formatting follow-up:** CI run #512 (ID `49028671226`) stopped at the formatting gate and reported only rustfmt layout differences in `heart.rs`; Clippy and tests were skipped. Those exact formatting differences were corrected in commit `0dcec6015c4f8bd805b4236ffefe5879804203e1`. The branch-head CI after this correction is the next verification gate.


- **Static review adjustment:** Removed an unnecessary mutable binding in checkpoint loading in commit `c57d36eccfc25deb46c81bf4461007e6b7726dae` before treating the implementation as verified. The final branch-head CI must include this commit.


- **CI #517 diagnosis:** Formatting passed. Clippy/test compilation failed because `Result::unwrap_err()` in the acceptance tests requires the success type `HeartModel` to implement `Debug`. Added `Debug` derives to `HeartModel` and its contained `LinearModel` in commit `9cca64c23fa8f2c7bad65ddb932b71a1ad09732b`. This was a compile-time test-harness/API ergonomics issue; no behavioral test had executed yet.
- **Next gate:** Wait for CI on the updated branch head. If compilation succeeds, inspect actual acceptance-test results and fix behavioral defects before declaring HEART-002 complete.


- **CI #519 diagnosis and correction:** Run #519 (ID `49028949336`) passed formatting but Clippy failed on two test-only warnings promoted to errors: an unused `HeartModelError` import and an unnecessary `mut` binding in `heart_checkpoint.rs`. Removed both in commit `22ac03afe607da22c13e98806f703f2cff09f921`. No behavioral tests ran in #519; HEART-002 remains unverified until the new branch-head CI completes all gates.


- **CI #521 test result and diagnosis:** Formatting and Clippy passed. The focused checkpoint suite ran 7 tests: 6 passed, 1 failed. The oversized-file test created a file of exactly 2 MiB, which is the configured inclusive maximum, so the implementation correctly proceeded to JSON validation and returned `heart.checkpoint_invalid`; the test incorrectly expected `heart.checkpoint_too_large`. Corrected the test fixture to create a file of 2 MiB + 1 byte in commit `c045c4d951e7ef17af209142df7f77a2983d7b2e`. This preserves the 2 MiB limit and its inclusive boundary. Awaiting fresh CI; no checkpoint behavioral defect was demonstrated by this failure.


- **CI #522 result:** Run #522 (ID `49029624799`) completed successfully: formatting, Clippy, and workspace tests all passed after the oversized-file fixture correction. This verifies the code state tested by that run, before the subsequent overflow regression test.
- **Additional review finding:** A final checkpoint API review found that `train_steps` updated model parameters before checking whether the persisted `training_steps` cursor could overflow. Added a test-first regression case in `heart_checkpoint.rs` (commit `56bd5ddab31958c0bc93576376624fd0f989b4e1`) which loads a checkpoint at `u64::MAX`, attempts one step, and asserts both a stable error and unchanged prediction/loss.
- **Overflow fix:** Commit `4434aa15429138907158dc567f43aecfa0bbb867` preflights the full cursor advance with `checked_add` before any parameter mutation; the loop then increments only after the precondition has been proven. This makes overflow failure atomic with respect to model state.
- **Verification caveat:** GitHub's commit-workflow lookup returned no workflow run for the overflow-test or fix commits at the time of this entry. The previous #522 success does not include these later commits. HEART-002 is therefore **not yet complete**; obtain fresh CI evidence for the latest branch head and inspect the new regression test result before proceeding to HEART-003.


### HEART-002 completion and HEART-003 kickoff — 2026-12-13
- **HEART-002 final verification:** GitHub Actions run #525 (ID `49030185100`) passed Format, Clippy, and workspace tests on the overflow-atomicity fix commit `4434aa15429138907158dc567f43aecfa0bbb867`. Run #526 (ID `49030208343`) also passed all three gates on the latest HEART-002 branch-head worklog commit `260d084f02fc945ba07b240a7bfe21749d082ffb`. This supersedes the earlier verification caveat above. HEART-002 acceptance gates are satisfied; branch remains isolated and unmerged.
- **HEART-003 branch:** `milestones/heart-003`, created from `milestones/heart-002`; no production workspace or Heart-001/002 code is changed.
- **Candidate clarification:** Burn 0.22.1 exposes Flex as an eager pure-Rust CPU backend, distinct from CubeCL CPU. The experiment evaluates only Burn Flex + autodiff against the existing hand-written pure-Rust approach. No backend adoption decision has been made.
- **Files added:** `experiments/heart-003/Cargo.toml`, `experiments/heart-003/tests/correctness.rs`, `experiments/heart-003/src/lib.rs`, `experiments/heart-003/src/main.rs`, `experiments/heart-003/README.md`, and `.github/workflows/heart-003.yml`.
- **Test-first status:** Numerical acceptance tests were committed before the implementation. Initial dedicated workflow run #2 (ID `49030475141`) failed because `--locked` was specified before a lockfile existed; this was a workflow setup error, not a RED test result. The workflow was corrected to allow initial dependency resolution. Workflow run #3 (ID `49030482606`) is the test-first compile gate on the tests-only commit; its final outcome must be inspected before claiming RED. Later implementation commits have their own CI runs in progress.
- **Workload:** Both candidates compute the same fixed 4×4 linear forward pass, MSE loss, and weight gradient. Burn results are compared to an independent f64 reference for loss and gradient L2 norm with tolerance `2e-5`. The prototype is a correctness/overhead probe, not full training throughput.
- **Measurement plan:** Record device initialization, warm-up, average forward/backward latency, executable size, and Linux peak RSS when available, alongside OS/CPU/Rust environment. CI evidence is Linux x86_64 only; it cannot support ARM, Android, iOS, Redmi 13C, or GPU claims.
- **Next action:** Finish the tests-only RED evidence and run the complete latest HEART-003 branch-head workflow. Fix any actual compile/test issues, add formatting/Clippy gates and reproducible dependency lock data, then record benchmark metrics and an evidence-backed adopt/defer/reject ADR. HEART-003 is not complete and no backend is approved for production.


### HEART-003 implementation and CI handoff — 2026-12-13
- **Current branch head before this worklog entry:** `4f9e88ba14e709f8b6b163f213c0db1c2b23299b`.
- **Implementation:** Added an isolated Burn 0.22.1 Flex + autodiff prototype, an independent f64 pure-Rust reference, and full-vector gradient comparison with tolerance `2e-5`. Benchmark runs 5 warm-up steps and 5 repeated samples of 100 steps, reporting median per-step time, device initialization, executable size, and Linux peak RSS.
- **Test quality improvement:** Acceptance test compares every gradient element rather than only the gradient norm. This catches direction/element errors that a norm-only check could miss.
- **Workflow:** Dedicated `.github/workflows/heart-003.yml` now generates a per-run lockfile, applies format and Clippy gates, runs correctness tests and release benchmark, records dependency/build footprint, and uploads Cargo.lock + raw metrics + dependency tree as an Actions artifact. Workflow concurrency cancels stale duplicate branch runs.
- **CI history:** Run #10 (ID `49030710064`) failed only at rustfmt; its diff was applied. Run #14 (ID `49030847232`) also failed only at rustfmt in two gradient-norm expressions; the exact formatting corrections were committed in `dff720ce47d2853dc94fadb4413bab2123f7059b` and `4f9e88ba14e709f8b6b163f213c0db1c2b23299b`. Run #14 successfully generated and uploaded its dependency lockfile artifact despite the formatting gate failing; it did not compile or benchmark.
- **TDD evidence caveat:** Tests were committed before the implementation, but no genuine failing assertion/compile RED result is claimed. The first dedicated run failed because `--locked` was used before a lockfile existed; the later tests-only run was superseded before its test step completed. Preserve this distinction in future reporting.
- **Latest verification:** Dedicated HEART-003 run #16 (ID `49030897734`) is currently executing. Format passed; Clippy is still running; correctness tests and benchmark have not yet started. Do not infer compilation or runtime success until this run or a newer branch-head run completes.
- **Next action:** Inspect Clippy output; resolve warnings/errors, then verify all correctness tests. Run and capture the benchmark artifact. Reassess workload representativeness before recording the ADR. Do not adopt Burn in production or start HEART-004 until HEART-003 acceptance gates are met.

### HEART-003 — Benchmark result, workflow correction, and provisional backend decision — 2026-12-13
- **Benchmark result:** GitHub Actions run #16 (ID `49030897734`), commit `4f9e88ba14e709f8b6b163f213c0db1c2b23299b`, completed the Release benchmark on Ubuntu 26.04 x86_64 / AMD EPYC 7763 / Rust 1.100.1. Five warm-up steps and five samples of 100 steps were used.
- **Measured values:** pure-Rust reference 11 ns/step; Burn 0.22.1 Flex CPU 12,775 ns/step; Burn device initialization 6,052 ns; executable 5,469,744 bytes; process peak RSS 5,096 KiB; dependency tree 171 unique normal-dependency lines. The tiny-workload ratio is about 1,161× in favor of the hand-written reference. Correctness tests passed, including loss and every gradient element against the independent f64 reference.
- **CI diagnosis:** Format, Clippy, correctness tests, and Release benchmark all passed. The job failed only in the build-footprint step because it looked for outputs in repository-root `target/`; Cargo placed them under `experiments/heart-003/target/`. Artifact #16641346595 confirms the raw benchmark and dependency tree; the build-footprint file was empty due to this path error.
- **Workflow fix:** Updated `.github/workflows/heart-003.yml` to measure `experiments/heart-003/target/release/deps` and `experiments/heart-003/target/release/heart003-bench`. A fresh branch-head run is required; do not treat run #16 as full CI success.
- **Provisional ADR:** Added `docs/decisions/ADR-0003-defer-burn-flex.md`. It recommends deferring Burn for production and retaining pure Rust provisionally because Burn's overhead is severe on the 4×4 probe. It explicitly does not claim Burn is slower on representative larger workloads.
- **Next gate:** Wait for the corrected HEART-003 branch-head CI and verify the build-footprint artifact. HEART-004 remains blocked until the complete HEART-003 acceptance gate passes. No production backend adopted; no PR, merge, or main-branch change.


- **Run #17 follow-up:** Run #17 (ID `49031708728`) passed Format, Clippy, numerical tests, and Release benchmark. New measurements on AMD EPYC 9V74: pure Rust 9 ns/step; Burn Flex 9,678 ns/step; initialization 6,700 ns; executable 5,469,744 bytes; peak RSS 5,112 KiB. Dependency tree contained 171 unique lines.
- **Second footprint-path diagnosis:** The revised command still failed because `experiments/heart-003/target/release/deps` does not exist in this runner's artifact layout, although the benchmark executable exists. This is limited to the footprint collection step. Replaced the fragile `deps` directory assumption with measurement of the existing `release` directory and explicit executable stat.
- **Next gate:** Run the corrected workflow on a fresh branch-head commit; HEART-003 remains open until the artifact includes non-empty build-footprint data and the full qualification workflow succeeds.

### HEART-003 final qualification — 2026-12-13
- **Status: COMPLETE.** Final corrected dedicated workflow run #18 (ID `49032387566`) completed successfully on commit `3566cb920a4df9502e691d284dc893609033bf76`. All steps passed: environment capture, dependency resolution, formatting, Clippy, numerical correctness tests, release benchmark, build-footprint collection, and artifact upload.
- **Independent workspace CI:** run #552 (ID `49032387619`) passed formatting, Clippy, and the complete workspace test suite.
- **Final benchmark environment:** Linux x86_64, Intel Xeon Platinum 8573C. Five warm-up steps and five samples of 100 steps.
- **Final measured results:** pure-Rust reference 11 ns/step; Burn 0.22.1 Flex CPU 11,715 ns/step; Burn device initialization 5,353 ns; executable 5,469,744 bytes; whole-process peak RSS 5,060 KiB; 171 unique normal-dependency lines; release directory footprint 484,829,143 bytes. The release-directory footprint includes build outputs/intermediates and must not be presented as shipped binary size.
- **Artifact:** #16640969039, containing Cargo.lock, benchmark-results.txt, dependency-tree.txt, and non-empty build-footprint.txt. Artifact upload and report collection passed.
- **Decision:** Updated `docs/decisions/ADR-0003-defer-burn-flex.md` to accepted for the HEART-004 prototype path: retain pure Rust for the tiny-model experiment; defer Burn from production. The 4×4 workload does not establish that Burn loses on larger workloads, and no ARM/mobile/GPU/SSD-as-VRAM claims are made.
- **Acceptance conclusion:** HEART-003 gates are satisfied. This closes the backend qualification experiment only; it does not qualify a production backend or prove mobile performance.
- **Next:** HEART-004 is unblocked. Start it on a separate `milestones/heart-004` branch from this completed branch, with a narrow character-level next-token prototype, fixed synthetic corpus, train/held-out split, baseline comparison, bounded resources, and test-first acceptance. Do not merge or modify `main` without explicit Product Owner approval.

### HEART-004 kickoff — 2026-12-13
- **Status:** In progress; isolated model implementation is GREEN, with additional checkpoint hardening tests passing.
- **Branch:** `milestones/heart-004`, created from the completed `milestones/heart-003` branch.
- **HEART-003 prerequisite:** Closed successfully. Dedicated run #18 (ID `49032387566`) passed every benchmark workflow step, including non-empty build-footprint collection and artifact upload. Workspace run #552 (ID `49032387619`) passed format, Clippy, and all workspace tests. Final benchmark and backend decision are recorded in ADR-0003.
- **Files added:** `docs/HEART_004_SPEC.md`, `experiments/heart-004/Cargo.toml`, `experiments/heart-004/src/lib.rs`, `experiments/heart-004/tests/acceptance.rs`, `experiments/heart-004/examples/benchmark.rs`, `.github/workflows/heart-004.yml`.
- **Acceptance suite:** Eight tests cover train-loss reduction and held-out improvement over a train-only unigram baseline, fixed-seed reproducibility, checkpoint round-trip and resumed-training parity, truncated/unknown-version/incompatible-shape/oversized checkpoint rejection, atomic-write cleanup, and hard training/parameter limits.
- **Model design:** Tiny six-character character-level next-token model; learned embedding + linear vocabulary projection; context length 1; deterministic generated cyclic corpus with disjoint train/held-out sequences; pure Rust; no external dataset or Burn/Candle dependency. This is a learning-path proof, not an LLM.
- **Resource constraints:** At most 256 parameters and a hard maximum training-step budget. The test verifies an over-budget call fails without mutating model state.
- **Next action:** Review the model/evaluation design and consider a stronger held-out protocol before closing the milestone. Do not start production integration, mobile claims, external-data ingestion, PR, or merge.
- **Initial workflow issue:** HEART-004 run #1 (ID `49033405342`) was cancelled by the newer branch-head push. Run #2 (ID `49033421549`) failed at the formatting command because Cargo treated the nested experiment as part of the root workspace without membership. This was a workspace-isolation configuration issue, not the intended test RED result. Added an explicit `[workspace]` to the experiment manifest. A fresh run was required. The actual expected pre-implementation RED was later captured in dedicated run #9 (ID `49033894687`), which failed because the model API was not yet implemented.

### HEART-004 — first implementation and benchmark verification — 2026-12-13
- **Status:** Initial implementation is GREEN and CI-verified; milestone remains in progress pending review and any further acceptance hardening.
- **Latest verified branch head:** `6253336ab211368afe54ba092696f793e321e2ab`.
- **Implementation:** `experiments/heart-004/src/lib.rs` now contains a pure-Rust character-level next-token model: six-character vocabulary, context length 1, embedding dimension 4, learned embedding + linear projection + softmax cross-entropy, deterministic seeded initialization, deterministic sample order, and SGD. Total trainable parameter count: 54.
- **Dataset protocol:** Fixed generated cyclic sequences only. Three distinct rotations are used for training and three for held-out evaluation; held-out sequences are excluded from gradient updates. The transition rule is shared across both splits, so this is a controlled rule-learning smoke test, not evidence of broad language or unseen-transition generalization. The add-one-smoothed unigram baseline is computed from training targets only.
- **Checkpoint:** Versioned JSON checkpoint stores vocabulary, dimensions, seed, training cursor, and parameters. Loader enforces 64 KiB size limit, version, shape, step cursor, and finite parameter values before model construction; save uses a same-directory temporary file and atomic rename.
- **Resource limits:** Hard maximum of 10,000 optimizer steps; a call exceeding the remaining budget is rejected before parameter mutation. Model has 54 parameters (acceptance ceiling 256).
- **TDD RED evidence:** Dedicated workflow run #9 (ID `49033894687`) on the tests-only state failed at Clippy compilation because `Heart004Model` and `MAX_TRAINING_STEPS` did not yet exist. This is the expected pre-implementation RED result. Earlier scaffold runs had unrelated Cargo workspace isolation/formatting issues; those were corrected and are not represented as the TDD RED.
- **Acceptance GREEN:** Latest dedicated workflow run #21 (ID `49034428127`) passed Format, Clippy, all 8 acceptance tests, Release benchmark, and benchmark artifact upload. Separate workspace CI run #582 (ID `49034428107`) passed Format, Clippy, and all workspace tests.
- **Final benchmark environment:** Ubuntu 26.04, Linux x86_64, Intel Xeon Platinum 8573C, 2 vCPUs, Rust/Cargo 1.100.1.
- **Measured benchmark:** 8,000 training steps in 865,699 ns; training cross-entropy 0.00033248; held-out cross-entropy 0.00033248; train-only unigram baseline cross-entropy 1.79175947; 20,000 varied-input inference calls at 34 ns/call average; checkpoint size 1,197 bytes; process peak RSS 2,796 KiB.
- **Benchmark caution:** These are hosted Linux x86_64 microbenchmark figures for a 54-parameter toy model. They are not representative of a larger language model and do not imply Android/ARM/Redmi 13C/iOS performance.
- **Artifact:** #16642442215 (`heart-004-run-49034428127`) contains the experiment Cargo.lock and captured benchmark output.
- **Next:** Review the learning/evaluation protocol and checkpoint edge cases; consider a more meaningful held-out generation setup before claiming broad generalization or closing HEART-004. Keep experiment isolated; no production backend adoption, dataset ingestion, PR, merge, or main-branch change.

### HEART-004 — unseen-context evaluation and autoregressive generation — 2026-12-13
- **Status:** Extension implemented and CI-verified; milestone remains open. This proves learning and generation on a controlled synthetic rule, not natural-language capability or broad generalization.
- **Latest verified branch head:** `661b5648b9e3b4112807aa0f67570c40e34d6d6b`.
- **Test-first evidence for two-character generalization:** Dedicated run #24 (ID `49034931680`) failed during Clippy compilation because `Evaluation.held_out_accuracy` and `Heart004Model::predict_next_context` did not exist. This was the expected RED state for the revised evaluation contract.
- **Test-first evidence for generation:** Dedicated run #35 (ID `49035427906`) failed during Clippy compilation because bounded `generate` and `GenerationTooLong` were not implemented. This was the expected RED state for the generation tests.
- **Model:** Two position-specific learned embeddings (embedding width 4) feed a linear vocabulary projection with softmax cross-entropy. Context length is 2. Total parameters: 102 (48 embeddings + 48 projection weights + 6 biases). Training remains deterministic pure Rust with SGD and a hard 10,000-step limit.
- **Synthetic generalization task:** For each two-character context `(x, y)`, target is `x` (the generated pattern is `xyx`). The six contexts `(x, next(x))` are held out; all six individual characters remain represented in both context positions in the training split. Held-out contexts are never used for gradient updates. This is a deliberately simple compositional smoke test, not natural-language generalization.
- **Autoregressive generation:** `generate(initial_context, steps)` accepts exactly two initial characters, rolls the context forward after every predicted character, and rejects invalid characters/context lengths and requests above 128 generated characters.- **Checkpoint:** Version 2 records the two-character context shape and updated parameter arrays. Save/load parity and continued-training parity remain covered.
- **Acceptance GREEN:** Dedicated run #38 (ID `49035691523`) passed Format, Clippy, all 11 acceptance tests, release benchmark, and artifact upload. Workspace Rust CI run #601 (ID `49035691551`) passed format, Clippy, and all workspace tests.
- **Benchmark environment:** Ubuntu 26.04, Linux x86_64, Intel Xeon Platinum 8573C, 2 vCPUs, Rust/Cargo 1.100.1.- **Measured benchmark:** 8,000 training steps in 1,178,040 ns; training cross-entropy 0.00030692; held-out cross-entropy 0.00031055; add-one unigram baseline cross-entropy 1.79175947; held-out exact-match accuracy 1.0000; 20,000 held-out-context inference calls at 44 ns/call average; checkpoint size 2,220 bytes; process peak RSS 2,800 KiB.
- **Artifact:** #16643400621 (`heart-004-run-49035691523`) contains the experiment lockfile and benchmark output.
- **Limitations:** Metrics are for a 102-parameter toy model on a hosted x86_64 runner. The task has one deliberately simple rule, six held-out pairs, and a tiny vocabulary. No claim is made about broad linguistic generalization, mobile/ARM performance, larger-model throughput, or production readiness.
- **Next:** Expand evaluation to multiple deterministic rules or a more varied generated corpus, establish a stronger held-out protocol, and inspect failure cases before closing HEART-004. Do not enable external data ingestion, change L0, adopt a production backend, make mobile claims, open a PR, merge, or modify main without separate approval.


### HEART-004 final acceptance and closure — 2026-12-13
- **Status: COMPLETE.** All HEART-004 acceptance gates passed. The milestone remains isolated on `milestones/heart-004`; no PR, merge, or `main` changes were made.
- **Final implementation:** Pure-Rust character-level next-token model with vocabulary `abcdef`, context length 2, embedding width 4, 102 trainable parameters, deterministic SGD, checkpoint schema v2, and bounded autoregressive generation (maximum 128 output characters).
- **Evaluation protocol:** The six contexts `(x, next(x))` are held out from the 30-pair training split. All six symbols remain represented in both context positions during training. A new exhaustive test evaluates every one of the 36 possible context pairs across six independent initialization seeds (`0, 1, 7, 42, 2026, u64::MAX`), asserting both next-character predictions and four-character autoregressive continuations.
- **Acceptance suite:** 12 tests passed, 0 failed. Coverage includes training loss reduction, held-out cross-entropy against the train-only add-one unigram baseline, held-out accuracy, all-context multi-seed generalization, generation, deterministic reproducibility, checkpoint round-trip and resumed-training parity, malformed/unknown-version/incompatible/oversized checkpoint rejection, atomic-write cleanup, and hard resource limits.
- **TDD/CI record:** The first dedicated run #40 (ID `49038152741`) failed only at rustfmt; the diff was applied. Do not label that formatting failure as a behavioral RED test. Corrected dedicated run #41 (ID `49038267423`) passed Format, Clippy, all 12 acceptance tests, Release benchmark, and artifact upload. Workspace Rust CI run #604 (ID `49038267462`) passed formatting, Clippy, and all workspace tests.
- **Benchmark environment:** Linux x86_64, AMD EPYC 9V74, 2 vCPUs, Rust/Cargo 1.100.1.
- **Final measured benchmark:** 8,000 training steps in 868,841 ns; training cross-entropy 0.00030692; held-out cross-entropy 0.00031055; train-only add-one unigram baseline cross-entropy 1.79175947; held-out exact-match accuracy 1.0000; 20,000 inference calls at 35 ns/call average; checkpoint size 2,220 bytes; process peak RSS 2,844 KiB.
- **Artifact:** #16643557377 (`heart-004-run-49038267423`) contains the experiment Cargo.lock and raw benchmark output.
- **Scope of conclusion:** This proves a deterministic, bounded end-to-end learning and generation path for one deliberately simple synthetic rule. It does not establish natural-language generalization, larger-model throughput, production readiness, Android/ARM/Redmi 13C/iOS performance, GPU acceleration, or SSD-as-VRAM feasibility.
- **Backend decision:** Keep pure Rust for this tiny prototype. HEART-003's Burn/Flex experiment remains deferred from production; this small task does not justify adopting a tensor backend.
- **Next:** HEART-004 is closed. Any larger architecture, additional synthetic task family, production integration, mobile qualification, or new backend evaluation requires a separately scoped milestone and evidence. Keep external data ingestion disabled and L0 unchanged.


### HEART-005 kickoff — multi-pattern compositional learning design — 2026-12-13
- **Status:** Design drafted; awaiting Product Owner approval. No implementation has started.
- **Branch:** `milestones/heart-005`, created from completed HEART-004 HEAD `ada97affe922b291b0e7940b1fa93d3acb3e7d13`.
- **Design file:** `docs/superpowers/specs/2026-12-13-heart-005-multi-pattern-learning-design.md`.
- **Proposed model:** Pure-Rust MLP with 21 one-hot input features (pattern ID plus three six-symbol inputs), 48 ReLU hidden units, and six output classes; 1,350 trainable parameters.
- **Task:** One explicit pattern ID selects among modular sum, modular product-plus-offset, and folded bitwise-XOR rules. The same three-symbol tuple may therefore map to different outputs under different pattern IDs.
- **Evaluation:** Deterministic generated dataset of 648 examples; stratified 75/25 split per pattern (162 train / 54 held out); per-pattern train-only add-one unigram baseline; six fixed seeds; per-pattern and overall cross-entropy/accuracy; confusion matrix and error examples.
- **Limits:** 20,000 training steps, no external/private data, no production runtime changes, no Transformer/GPU/Burn/Candle/mobile claims, no L0 changes, no PR/merge/main edits.
- **Approval gate:** The design must be explicitly approved before writing the implementation plan or any experiment code. After approval, create the plan under `docs/superpowers/plans/`, then implement test-first.
- **Verification:** GitHub accepted the design document commit `15a2e5d7b2ace5049cf2f00ad11866b3c3f24ee5`. No code, tests, training, or benchmark has been run for HEART-005.


### HEART-005 — approval, implementation plan, acceptance RED, and first implementation — 2026-12-13
- **Status:** Model implementation is in progress; first implementation commit pushed. Acceptance GREEN and benchmark qualification are pending.
- **Branch:** `milestones/heart-005`; base is completed HEART-004 commit `ada97affe922b291b0e7940b1fa93d3acb3e7d13`.
- **Product Owner approval:** Explicit approval received for the HEART-005 design before implementation.
- **Design:** `docs/superpowers/specs/2026-12-13-heart-005-multi-pattern-learning-design.md` (approved).
- **Plan:** `docs/superpowers/plans/2026-12-13-heart-005-implementation-plan.md`.
- **Files added so far:** isolated Cargo package `experiments/heart-005`, acceptance tests, dedicated workflow, MLP library, and benchmark example. No HEART-001/002 production runtime code was modified.
- **Model:** 21 one-hot input features, 48 ReLU hidden units, 6 output classes, 1,350 parameters; pure-Rust deterministic mini-batch SGD. Dataset consists of 648 internally generated examples across modular sum, modular product-plus-offset, and folded XOR rules.
- **Split/evaluation contract:** 162 train and 54 held-out examples per pattern; deterministic stratification; train-only smoothed per-pattern baseline; overall/per-pattern CE and accuracy; confusion matrix and error examples; six fixed seeds.
- **TDD RED evidence:** Dedicated HEART-005 run #3 (ID `49040453976`) passed Format and failed Clippy compilation because the acceptance tests imported the not-yet-implemented `heart005_experiment` library. This is the expected missing-implementation RED. Earlier runs #1/#2 failed only because rustfmt corrections were required and are not claimed as behavioral RED.
- **Current implementation verification:** Pending. The first MLP implementation commit is `0063c9231257eb16f5f34831856629bffb87882c`; benchmark and workflow resource capture were added afterward. Wait for the latest branch-head dedicated workflow before reporting compile/test results.
- **Resource constraints:** 20,000 optimizer-step cap; 2 MiB checkpoint bound; no external/private data. Benchmark records hosted runner environment and peak RSS when available.
- **Next:** Run latest HEART-005 workflow; resolve compiler/test/metric failures with evidence. Do not mark milestone complete unless held-out cross-entropy beats the train-only baseline and all acceptance/CI gates pass.
- **No-go boundaries:** No Transformer, GPU, Burn/Candle, mobile claims, L0 changes, external ingestion, PR, merge, or main-branch edits.


### HEART-005 — implementation and aggregate acceptance — 2026-12-13
- **Status:** Aggregate-only gate passed, but the later strengthened per-pattern gate is not met. HEART-005 remains open. Do not claim robust learning of all three patterns or general reasoning. No production integration, PR, merge, or main-branch change.
- **Branch:** `milestones/heart-005`; implementation branch remains isolated from `main`.
- **Latest source/test commit before this worklog update:** `dc065e20fc6fc3b32dd67f27e7b89b4c7d4516e7`.
- **Design:** Approved Product Owner design at `docs/superpowers/specs/2026-12-13-heart-005-multi-pattern-learning-design.md`; implementation plan at `docs/superpowers/plans/2026-12-13-heart-005-implementation-plan.md`.
- **Implementation files:** `experiments/heart-005/Cargo.toml`, `src/lib.rs`, `tests/acceptance.rs`, `examples/benchmark.rs`, and `.github/workflows/heart-005.yml`.
- **Architecture:** 21 one-hot input features (pattern ID + three six-symbol values), one 48-unit ReLU hidden layer, six output classes, 1,350 trainable parameters. Pure Rust deterministic mini-batch SGD; batch size 16, learning rate 0.015, L2 weight decay 0.002 on weight matrices; hard cap 20,000 optimizer steps.
- **Synthetic task:** 648 internally generated examples across modular sum, modular product-plus-offset, and folded XOR. Stratified split per pattern: 162 training + 54 held out. Baseline is add-one-smoothed target-frequency computed from training examples only. No external/private data.
- **Evaluation/reporting:** Overall and per-pattern train/held-out cross-entropy, exact-match accuracy, confusion matrix, incorrect held-out examples, six fixed seeds, and train-only baseline comparison. Six-seed acceptance test trains and compares two independent instances per seed and requires aggregate held-out CE below baseline for each seed.
- **Checkpoint:** Versioned JSON schema stores architecture/rule metadata, seed, training cursor, and parameters. `serde_json` uses `float_roundtrip` for exact f64 checkpoint round-trip. Loader enforces 2 MiB bound, version/metadata/shape/finite-value checks. Save uses same-directory temporary file, flush/sync, atomic rename, and cleanup. Acceptance covers round-trip, resumed-training parity, truncated/unknown-version/wrong-shape/non-finite/oversized rejection, and temp cleanup on failed atomic write.
- **TDD RED evidence:** Dedicated HEART-005 run #3 (ID `49040453976`) passed Format and failed Clippy compilation because acceptance tests referenced the not-yet-implemented `heart005_experiment` library. This is the captured expected missing-implementation RED. Later failure runs are recorded as actual implementation/evaluation issues, not mislabelled as RED.
- **Learning/evaluation corrections:** Initial unregularized model overfit badly (run #12: 10 passed, one held-out baseline test failed; held-out CE 2.615233 vs baseline 1.786271). Added weight decay and adjusted the mini-batch configuration. The final six-seed evaluation meets the aggregate baseline gate.
- **Final dedicated CI:** HEART-005 workflow run #28 (ID `49042152540`) passed Format, Clippy, all 11 acceptance tests, release benchmark, and artifact upload. Workspace Rust CI run #642 (ID `49042152574`) passed Format, Clippy, and all workspace tests.
- **Benchmark environment:** Ubuntu 26.04, Linux x86_64, 2 vCPUs. Benchmark runs after release build so peak RSS is runtime-only.
- **Final six-seed aggregate results (train-only baseline CE 1.78627113):**
  - seed 0: held-out CE 1.61333468, accuracy 30.9%.
  - seed 1: held-out CE 1.48445568, accuracy 32.7%.
  - seed 7: held-out CE 1.73594289, accuracy 27.8%.
  - seed 42: held-out CE 1.59485278, accuracy 33.3%.
  - seed 2026: held-out CE 1.64977706, accuracy 34.0%.
  - seed `u64::MAX`: held-out CE 1.70661418, accuracy 31.5%.
- **Per-pattern limitation:** Modular product-plus-offset beats its per-pattern baseline for all six seeds. Folded XOR beats its per-pattern baseline for five of six seeds. Modular sum fails its per-pattern baseline for all six seeds: held-out CE 1.7321–2.0637 vs baseline 1.80433742; exact-match accuracy 14.8%–20.4%. Its training CE is 1.0721–1.2977, indicating underfitting. This must remain visible in any summary.
- **Performance:** Seed-42 training (20,000 steps) 209,567,032 ns; inference average 277 ns/call over 20,000 calls; checkpoint 27,360 bytes; runtime-only peak RSS 2,756 KiB. These are hosted Linux x86_64 results only, not Android/ARM/mobile claims.
- **Decision:** HEART-005's aggregate six-seed acceptance criteria pass. The current 48-unit design does not demonstrate per-pattern generalization for modular sum. Do not change architecture or claim complete mastery silently. Next decision is whether to open a separately approved design revision (e.g. stronger inductive bias/architecture) before a new milestone.
- **Boundaries:** No Transformer, GPU, Burn/Candle, external ingestion, L0 changes, mobile deployment claims, PR, merge, or main-branch edits.


### HEART-005 — strengthened per-pattern gate and current blocker — 2026-12-13
- **Status:** OPEN / NOT COMPLETE. The Product Owner's stricter acceptance test now requires each rule family to beat its own train-only baseline for every fixed seed. Do not revert or weaken this test to obtain a green workflow.
- **New acceptance test:** Commit `c83e3e76441a3bbc208979b55c1b1267c89f2b33` added a per-pattern baseline assertion for all six fixed seeds.
- **Training-data correction:** Commit `a7f63285f645fb9ce38d9ca59cbef258db05819b` globally shuffles the already-stratified training and held-out partitions after per-pattern splitting, preventing long contiguous blocks of a single pattern in minibatches. Stratified counts and train/held-out disjointness remain intact.
- **Hyperparameter experiments:** Subsequent configurations tested weight decay 0.0001, 0.0015, and learning rate 0.025. They did not satisfy the stricter per-pattern gate. Do not claim these variants as qualified.
- **Latest dedicated workflow:** Run #34 (ID `49042664396`) passed Format and Clippy but failed the six-seed per-pattern acceptance test. First failure: seed 0 / ModularSum held-out cross-entropy 2.107047 vs its train-only baseline 1.804337. Because the test stops on the first failure, other per-pattern results for this exact configuration are not established by this run.
- **Root Rust CI:** Run #650 (ID `49042664387`) passed on the code commit preceding the latest experiment configuration; no production runtime code changed.
- **Latest code commit at this note:** `b1d6db64e2b9cecf90c924532fc3fc90aba27fea`. Latest spec clarification is recorded in `docs/superpowers/specs/2026-12-13-heart-005-multi-pattern-learning-design.md`.
- **Current technical diagnosis:** The approved 21→48 ReLU MLP underfits ModularSum under the current synthetic split/training budget. Aggregate CE improvement is not enough under the strengthened gate. A different inductive bias or larger/revised architecture may be necessary.
- **Next action:** Stop hyperparameter-only iteration unless a measurable hypothesis is available. Prepare a design revision comparing (a) wider 96/128-unit MLP, (b) a small interaction-feature/structured-input MLP, and (c) separate pattern-specific heads. Obtain Product Owner approval before changing the approved 48-unit architecture or training contract.
- **Boundaries:** Keep the failing acceptance test. No main changes, PR, merge, L0 changes, external ingestion, GPU/Burn/Candle, or mobile claims.


- **Branch-head recheck:** Dedicated HEART-005 run #35 (ID `49042792728`) repeated the same per-pattern failure on seed 0 / ModularSum (held-out CE 2.107047 vs baseline 1.804337); no benchmark was run because acceptance tests failed first. Root Rust CI run #652 (ID `49042792700`) passed Format, Clippy, and all workspace tests. The experiment-specific per-pattern gate remains the blocker.


### HEART-005 isolated Adam + Tanh experiment — 2026-12-13
- **Status:** Implementation pushed to an isolated experiment branch; validation pending. Do not mark the experiment successful until dedicated CI and benchmark evidence are retrieved.
- **Product Owner approval:** Explicit approval received to test Adam + Tanh with a 100,000-step cap and zero weight decay.
- **Branch:** `experiments/heart-005-adam-tanh`, created from the current `milestones/heart-005` branch. The baseline milestone branch and `main` were not modified.
- **Experiment spec:** `docs/superpowers/specs/2026-12-13-heart-005-adam-tanh-experiment.md`.
- **Fixed architecture/data:** 21 one-hot input features, 48 hidden units, 6 output classes, 1,350 parameters; same three synthetic rule families, 648 examples, 162 train + 54 held out per pattern, and six fixed seeds.
- **Configuration:** Tanh hidden activation with derivative (1-h^2); Adam `beta1=0.9`, `beta2=0.999`, `epsilon=1e-8`; learning rate 0.01; weight decay 0; batch size 16; hard cap 100,000 optimizer steps.
- **Implementation:** Adam first/second moments are persisted in checkpoint schema v2, including validation and restore, so resumed-training parity remains testable. The implementation uses one shared deterministic one-hot encoder for forward and backward passes. The benchmark consumes the 100,000-step constant and reports all six seeds plus per-pattern metrics.
- **Acceptance additions:** Tests assert the experiment configuration and exact 21-feature one-hot positions. The strict per-pattern baseline gate and six-seed reproducibility checks remain enabled.
- **TDD record:** Test-contract commit `5e26a98cf6515d66bf3ccac5ec07ee0db9d980ef` was pushed before the implementation commit. The connector has not returned a workflow run for the experiment branch, so the RED state has **not** been verified by CI and must not be claimed as observed.
- **Implementation commits:** Initial Adam/Tanh implementation `0c748eff5c6bef0a0d176303c6642b4abdaefc6c`; subsequent performance, encoder, and checkpoint-schema corrections followed. Latest known experiment documentation commit: `95af6693a1cd98ef91d8e9ee1e5cffe510257cf0`.
- **CI status:** Workflow branch filters were expanded to include this experiment branch. GitHub Actions run lookup returned no runs for the pushed commits, and combined commit status was empty. CI/benchmark validation is therefore **not yet available**, not passed.
- **Caveats:** Tanh is smooth but not periodic; Adam and 100,000 steps are hypotheses, not guaranteed fixes. No held-out tuning, no changes to the approved 48-unit architecture, no production integration, no main edits, no PR/merge, and no mobile performance claims.
- **Next:** Obtain a verifiable Actions run for the latest branch head, fix formatting/Clippy/test failures, then inspect benchmark artifacts and all per-pattern results. If Actions remains unavailable, use an authorized local/remote Rust runner before claiming validation.


### HEART-005 Adam + Tanh experiment — benchmarked, rejected as generalization fix — 2026-12-13
- **Status:** Experiment implemented and benchmarked; **not qualified**. Keep the original `milestones/heart-005` SGD/ReLU branch unchanged.
- **Dedicated CI run #52:** ID `49043577532`. Format passed; Clippy passed; 12 acceptance tests ran (10 passed, 2 failed). The two failures were held-out aggregate baseline and six-seed per-pattern baseline. Diagnostic release benchmark and artifact upload succeeded after workflow conditions were corrected to run even when acceptance failed.
- **Seed-42 acceptance failure:** Aggregate held-out CE 2.26483065 vs baseline 1.78627113. Per-pattern held-out CE: ModularSum 2.93572637 (baseline 1.80433742), ModularProductOffset 2.82645536 (baseline 1.82703170), FoldedXor 1.03231022 (baseline 1.72744426). Per-pattern exact accuracy: 75.93%, 72.22%, 83.33%.
- **Six-seed release benchmark:** All six runs reduced training CE to the displayed 0.00000000. Held-out CE: seed 0 = 1.57677257 (79.01% accuracy); seed 1 = 3.69033617 (62.35%); seed 7 = 2.26183176 (75.31%); seed 42 = 2.26483065 (77.16%); seed 2026 = 2.47503479 (72.22%); seed `u64::MAX` = 1.78645340 (74.07%). The six-seed per-pattern gate failed: ModularProductOffset failed for all six seeds, ModularSum failed for five of six, FoldedXor passed for four of six.
- **Conclusion:** Adam + Tanh + zero weight decay + 100,000 steps overfits the 486 training examples. It does not validate the claim that 100k steps trigger Grokking and does not provide robust held-out generalization. Do not promote this configuration or replace the original baseline.
- **Performance:** Each 100,000-step training run took 2.59–2.67 seconds in release mode on Ubuntu 26.04 / AMD EPYC 7763 / 2 vCPUs. Six-seed benchmark elapsed 15.74 seconds; inference 980 ns/call; checkpoint 87,408 bytes; peak RSS 2,924 KiB. Hosted x86_64 only.
- **Artifact:** #16646107218 (`heart-005-run-49043577532`) contains Cargo.lock, benchmark output, and resource report.
- **Workflow corrections:** Run #47 exposed rustfmt diffs; corrected. Run #48 verified Format and Clippy but acceptance failed; benchmark initially skipped because GitHub's implicit `success()` condition remained active. Run #52 uses explicit `always()` conditions and successfully retained diagnostic benchmark evidence.
- **Experiment report:** `docs/superpowers/specs/2026-12-13-heart-005-adam-tanh-experiment.md` records full per-pattern and multi-seed results.
- **Next:** A follow-up should not tune against the final held-out set. Propose a separate train/validation/held-out protocol, then evaluate regularization/optimizer schedules or a stronger inductive bias. Obtain Product Owner approval before changing the approved experimental contract. No production integration, PR, merge, main changes, or mobile claims.


### HEART-005 validation and weight-decay experiment — implementation pushed, verification pending — 2026-12-13
- **Status:** Implementation and experiment contract committed on a dedicated branch; do not report the sweep as run or successful until CI/runtime evidence is available.
- **Branch:** experiments/heart-005-validation-wd, based on experiments/heart-005-adam-tanh. The original HEART-005 milestone, prior Adam/Tanh experiment, and main remain untouched.
- **Approval:** Product Owner explicitly approved train/validation/held-out separation, weight-decay tuning, learning curves, and final test evaluation after model selection.
- **Data split:** Original 25% test partition preserved at 54 examples per pattern (162 total). The remaining 486 examples are stratified into 390 train (130 per pattern) and 96 validation (32 per pattern), approximately 80.25/19.75 due to integer counts. Partitions are deterministic, pairwise disjoint, and complete.
- **Leakage controls:** Training reads only train rows. Validation evaluation and the train-only baseline score use validation rows only. Existing acceptance tests no longer evaluate the final test partition; a test mutates held-out targets and asserts that baseline metrics do not change. The validation sweep evaluates held-out data only once after selecting the lowest mean validation cross-entropy.
- **Training:** Same 21→48→6 Tanh MLP and Adam hyperparameters; decoupled weight decay candidates 0, 1e-5, 1e-4, 1e-3 applied to weight matrices only (not biases). Every candidate is run across all six fixed seeds. Selection uses mean final validation cross-entropy; mean validation accuracy is also reported. Learning curves log train/validation CE and validation accuracy every 5,000 steps.
- **Checkpoint:** Schema v3 persists weight decay with parameters, optimizer cursor, and Adam first/second moments. Resume rejects changing weight decay mid-run. Added tests for nonzero-WD checkpoint/resume parity and invalid-WD rejection.
- **Files changed:** experiments/heart-005/src/lib.rs; experiments/heart-005/tests/acceptance.rs; new experiments/heart-005/tests/validation_wd.rs; new experiments/heart-005/examples/validation_wd.rs; experiments/heart-005/examples/benchmark.rs (validation-only); .github/workflows/heart-005.yml; new docs/superpowers/specs/2026-12-13-heart-005-validation-weight-decay.md.
- **TDD:** New validation/weight-decay contract tests were committed before implementation. The GitHub Actions connector has not returned a workflow run for this branch yet; therefore no RED/GREEN CI result or successful test execution is claimed.
- **Verification pending:** Run rustfmt, Clippy, all acceptance tests, six-seed/four-candidate release sweep, and inspect uploaded learning-curve artifact. No local Rust runner was available through this session.
- **Boundaries:** No final-test tuning, production integration, main edits, PR, merge, external data, GPU/mobile qualification, or L0 changes.

- **CI update:** Dedicated GitHub Actions run #76 (ID 49044855840), commit 5e3aa18b7c5fc28b928875af74a8d991020448dd: Format passed, Clippy passed, and the complete acceptance suite passed. The six-seed/four-candidate release sweep was still running at this worklog update; no validation ranking or final-test metrics are recorded yet.
- **Formatting history:** Run #71 and #75 stopped at rustfmt only. Their exact formatter diffs were applied; run #76 is the first run to pass Format, Clippy, and all tests.

- **Run #76 artifact inspected:** artifact 16647360334 (heart-005-run-49044855840) contains the full CSV learning curves and successful validation sweep output. The sweep and upload steps succeeded; the enclosing run was later marked cancelled after a docs-only push. Run #77 is repeating the same implementation for a clean final workflow status.
- **Validation baseline:** train-only smoothed baseline scored on validation: CE 1.82633664, accuracy 21.7949%.
- **Mean final validation metrics (six seeds):** WD=0 → CE 4.11635604 / accuracy 60.7639%; WD=1e-5 → 4.08962121 / 60.5903%; WD=1e-4 → 3.91246948 / 59.7222%; WD=1e-3 → 3.40320193 / 63.3681%. WD=1e-3 wins the declared selection criterion, but no candidate beats baseline CE.
- **Learning-curve finding:** every one of the 24 candidate/seed runs reached its best recorded validation CE at the first 5,000-step checkpoint. Mean best-checkpoint CE by WD: 0 → 1.96682042; 1e-5 → 1.96647015; 1e-4 → 1.96333296; 1e-3 → 1.93401582. The 100k-step endpoint is materially worse; early stopping is the most evidence-supported next experiment.
- **Final test (selected WD=1e-3, seed 42, after selection only):** CE 3.20532461, accuracy 66.6667%; per-pattern accuracy 70.3704%, 64.8148%, 64.8148%. Test metrics did not affect candidate ranking.
- **Conclusion:** Weight decay improved validation CE versus WD=0 but did not solve generalization or beat the train-only baseline. High accuracy paired with high CE suggests poorly calibrated/confident errors. No Grokking or production capability claim.

### HEART-005 early-stopping experiment — implementation pushed, verification pending — 2026-12-13
- **Branch:** `experiments/heart-005-early-stopping`, created from `experiments/heart-005-validation-wd`. Earlier branches and `main` remain untouched.
- **Approval:** Product Owner approved the early-stopping and calibration follow-up.
- **Question:** Does best-validation-checkpoint retention with patience improve held-out performance compared with the 100,000-step endpoint?
- **Fixed variables:** Same deterministic 648-example dataset and 390/96/162 train/validation/test split; same 21→48→6 Tanh MLP and Adam; fixed WD=1e-3 selected by the prior validation sweep; six seeds 0, 1, 7, 42, 2026, and u64::MAX.
- **Policy:** Evaluate every 1,000 steps, maximum 100,000; patience 5 validation evaluations; min_delta=0.0001. Snapshot the model only when validation CE improves by more than min_delta. Retain the best snapshot, not the final step.
- **Test contract:** Added tests for snapshot retention, patience, min_delta, invalid configuration/metrics, and strictly increasing positive evaluation steps. Tests were committed before the implementation. A RED CI result has not been observed; do not claim a verified RED run.
- **Implementation:** Added generic `EarlyStopping<T: Clone>` in the experiment library and `examples/early_stopping.rs`. The example runs all six seeds, reports best and stopping steps, aggregates validation metrics, and evaluates final test once for predeclared representative seed 42.
- **Workflow:** Added the early-stopping branch to the workflow filters, a release sweep step, and an artifact output. Workflow-run lookup currently returns no run/status for the latest commits; Format, Clippy, tests, and release benchmark are therefore **not yet verified**.
- **Calibration boundary:** No temperature is fit in this phase. A subsequent calibration experiment must reserve a dedicated calibration subset from validation, separate from the examples used for early-stopping selection. Final test remains untouched and is not used to fit temperature.
- **Files:** `experiments/heart-005/tests/early_stopping.rs`, `src/lib.rs`, `examples/early_stopping.rs`, `early_stopping_contract.md`, `.github/workflows/heart-005.yml`, and the early-stopping spec.
- **No** main edits, PR, merge, production integration, external data, GPU/mobile claims, or L0 changes.

- **CI run #81 (49048284571):** Format failed only because rustfmt wanted two layout adjustments in the new example; Clippy, tests, and benchmarks were skipped. Applied the exact rustfmt changes in commit `f2805b5a2433ef4612d3c618a6199fe1952ecd05`.
- **CI run #83 (49048354495), commit `96dca5dd0f2f7fc2a3d2ae7a3eceb342a48e1718`:** Format passed and Clippy passed. The full test step was still running at the latest inspection; validation/WD and early-stopping release sweeps had not started. Do not claim test or benchmark success until run completion.

### HEART-005 early-stopping — CI and benchmark results — 2026-12-13
- **CI run #83:** [49048354495](https://github.com/ahora8019/Sakura-Ai/actions/runs/49048354495), commit `96dca5dd0f2f7fc2a3d2ae7a3eceb342a48e1718`, completed **success**. Format, Clippy, all tests, previous validation/WD regression sweep, early-stopping release sweep, and artifact upload all passed.
- **Artifact:** `heart-005-run-49048354495`, artifact ID `16647589087`, 8,367 bytes. Contains `heart005-early-stopping-results.txt` and the prior validation/WD regression output.
- **Protocol observed:** 390 train / 96 validation / 162 held-out; validation baseline CE 1.82633664. Fixed WD=1e-3, six seeds, validation every 1,000 steps, patience 5, min_delta 0.0001, max 100k.
- **Per-seed selected checkpoints:** seed0 step1000 CE1.38761913 acc41.67%; seed1 step2000 CE1.54845285 acc50.00%; seed7 step2000 CE1.28514269 acc56.25%; seed42 step2000 CE1.47399578 acc55.21%; seed2026 step2000 CE1.98030088 acc40.63%; seed u64::MAX step1000 CE1.46844796 acc34.38%. Actual stop steps were 6k or 7k.
- **Six-seed mean best validation:** CE 1.52399321 and accuracy 46.3542%; mean selected step 1,666.7. Validation baseline CE 1.82633664 / accuracy 21.7949%. Mean best validation CE is ~16.6% lower than baseline CE, and accuracy is +24.56 percentage points. This is a material validation improvement on this synthetic task.
- **Final test (once, representative seed42):** CE 1.65481051, accuracy 45.6790%. Per-pattern accuracies: 37.04%, 50.00%, 50.00%. Test was not used for checkpoint selection.
- **Interpretation:** Early stopping materially improved validation CE versus the train-only baseline and the previous 5k best-checkpoint sweep, while seed42 test CE is also below the validation baseline CE. However, the held-out accuracy is modest (45.68%), and seed-to-seed spread is substantial; this is not evidence of broad generalization or natural-language reasoning. Keep as an isolated experimental result, not a production model.
- **Runtime evidence:** six-seed example elapsed 2,036 ms on the hosted CI runner; seed42 best checkpoint 87,855 bytes. Do not extrapolate to mobile or ordinary hardware.
- **Calibration:** Temperature scaling remains a separate experiment and must use a dedicated calibration partition within validation. No temperature was fit and test was not used for calibration.
- **Scope:** no main edits, PR, merge, production integration, external/private data, GPU/mobile qualification, or L0 changes.

### HEART-005 temperature-scaling and calibration experiment — implementation pushed, verification pending — 2026-12-13

- **Branch:** `experiments/heart-005-calibration`, created from `experiments/heart-005-early-stopping`. Prior experiment branches and `main` remain untouched.
- **Question:** Can post-hoc scalar temperature scaling improve probabilistic calibration of the early-stopped model without changing predicted classes?
- **Protocol:** Preserve 390 train / 96 validation / 162 held-out. Deterministically split validation into 48 early-stopping-selection examples and 48 calibration examples (16 per pattern in each). Early stopping reads only selection rows; temperature fitting reads only calibration rows; final test is evaluated once for seed 42 after fitting temperature.
- **Model:** Same 21→48→6 Tanh MLP, Adam, weight decay 1e-3, six fixed seeds, 1,000-step validation interval, patience 5, min_delta 1e-4, max 100k steps.
- **Implementation:** Added explicit raw-logit access and temperature-scaled softmax; bounded scalar T in [0.05, 20.0] fitted by deterministic 96-iteration golden-section search in log-temperature space. Added NLL, multiclass Brier score, 10-bin ECE, and accuracy diagnostics before/after scaling. Positive temperature preserves class ordering by design.
- **Tests:** Added `tests/calibration.rs` for stratified partition sizes/disjointness, deterministic bounded fitting, non-worsening calibration NLL, finite Brier/ECE, and unchanged accuracy. Test-contract commit `3f954f1d53b3e1a6795fd7b8a2593006ffc52bd8` was pushed before implementation; GitHub workflow lookup returned no run for that commit, so a RED result is not claimed.
- **Files:** `src/lib.rs`, `tests/calibration.rs`, `examples/calibration.rs`, `.github/workflows/heart-005.yml`, `docs/superpowers/specs/2026-12-13-heart-005-calibration.md`, and this worklog.
- **CI:** Calibration branch is included in workflow filters; dedicated calibration release sweep and artifact upload are configured. Workflow run/Format/Clippy/tests/benchmark evidence is still pending retrieval. Do not claim validation success until Actions evidence and artifact are inspected.
- **Boundaries:** No production promotion, main edits, PR, merge, external data, GPU/mobile qualification, or L0 changes.

### HEART-005 temperature scaling — verified results — 2026-12-13

- **CI run #94:** [49049406463](https://github.com/ahora8019/Sakura-Ai/actions/runs/49049406463), tested commit `9c7fbcbd20152ab7940c48f5b625271da7fb710d`, completed **success**. Format, Clippy, all tests, validation/WD regression sweep, early-stopping sweep, calibration sweep, and artifact upload all passed.
- **Artifact:** `heart-005-run-49049406463`, ID `16649270234`, 9,087 bytes; downloaded and inspected. Contains `heart005-calibration-results.txt`, `heart005-early-stopping-results.txt`, `heart005-validation-wd-results.txt`, and Cargo.lock.
- **Partition:** 390 train / 48 early-stopping-selection / 48 calibration / 162 held-out. Each validation subpartition has 16 examples per pattern. Early stopping used only selection rows; temperature fitting used only calibration rows; final held-out set was evaluated once for seed 42.
- **Six-seed calibration means:** temperature 2.25377627; calibration NLL 1.35378107 → 1.23766995; Brier 0.64899417 → 0.61576460; 10-bin ECE 0.15687244 → 0.09841707. Accuracy is invariant under positive scalar temperature, as expected.
- **Per-seed fitted temperatures:** seed0 1.26519529; seed1 2.05047708; seed7 1.57740184; seed42 1.53894981; seed2026 6.03705658; seed u64::MAX 1.05357700.
- **Final test (once, seed42):** T=1.53894981; NLL 1.65481051 → 1.38726463; Brier 0.77637743 → 0.69872817; ECE 0.27327279 → 0.16787770; accuracy unchanged at 45.6790%.
- **Runtime:** six-seed calibration sweep 1,967 ms on hosted CI. This is hosted-runner evidence only.
- **Interpretation:** Temperature scaling improved all reported probability-quality metrics on the calibration partition and on the one predeclared held-out evaluation, without changing classification accuracy. This is a post-hoc calibration improvement, not a classifier-accuracy improvement. Held-out accuracy remains 45.68%; do not infer general intelligence or natural-language capability.
- **Branch HEAD at verification:** `9c7fbcbd20152ab7940c48f5b625271da7fb710d`. Main and all prior experiment branches remain unchanged; no PR, merge, or production promotion.


### HEART-005 consolidated error analysis — implementation and CI verification pending — 2026-12-13
- **Branch:** `experiments/heart-005-error-analysis`, based on `experiments/heart-005-calibration`. Earlier experiment branches and `main` remain untouched.
- **Scope:** One consolidated report covers six-seed validation stability, per-pattern held-out breakdown, global and per-pattern confusion matrices, grouped error clusters, individual misclassified inputs, confidence/entropy/margin diagnostics, and raw-versus-temperature-scaled calibration metrics.
- **Leakage boundary:** All six seeds are compared on the existing early-stopping selection partition. Only the predeclared seed 42 model is inspected on the held-out set. The held-out analysis is supplemental reporting only; it must not select seeds, architecture, thresholds, or hyperparameters. Temperature is fitted only on the reserved calibration partition.- **Implementation:** Added `experiments/heart-005/examples/error_analysis.rs` with deterministic report output and focused tests for per-pattern confusion accounting and confidence-bin boundary handling. Added the branch and artifact output to `.github/workflows/heart-005.yml`.
- **Verification:** Awaiting the dedicated GitHub Actions run. Do not claim Format, Clippy, tests, or the diagnostic report succeeded until the run and uploaded artifact are inspected.
- **Boundaries:** No model architecture/training behavior changed; no main edits, PR, merge, production promotion, external data, GPU/mobile qualification, or L0 changes.


### HEART-005 consolidated error analysis — CI passed and artifact inspected — 2026-12-13

- **CI:** Run #98 `49050343536`, commit `bfd3db69816b528b1a37b7d65717e6a1ca940f56`, completed successfully. Format, Clippy, tests, validation/WD regression, early-stopping sweep, calibration sweep, consolidated error analysis, and artifact upload all passed.
- **Artifact:** `heart-005-run-49050343536`, artifact ID `16649660716`, 12,834 bytes. Inspected `heart005-error-analysis-results.txt` and the three prior sweep reports.
- **Protocol:** 390 train / 48 early-stopping selection / 48 calibration / 162 held-out; six seeds. Six-seed selection-partition mean CE 1.69775874 and accuracy 34.0278%. Best steps were 1,000 or 2,000; stopping occurred at 6,000 or 7,000.
- **Representative held-out test:** Predeclared seed 42 only; 88/162 errors, accuracy 45.679%, CE 1.65481051. Per-pattern accuracy: ModularSum 37.037% (20/54), ModularProductOffset 50.000% (27/54), FoldedXor 50.000% (27/54).
- **Confidence:** Raw mean top-1 confidence was high relative to accuracy; raw ECE 0.27327279. Using temperature fitted only on calibration data, held-out ECE was 0.16787770 and NLL 1.38726463 vs 1.65481051; accuracy unchanged at 45.679%. Calibration improves probability quality, not classification correctness.
- **Interpretation:** Errors span all three patterns; no single pattern explains all failures. ModularSum is weakest on seed-42 test. Several incorrect predictions are highly confident, consistent with residual overconfidence / representation or generalization limitations. Six-seed selection accuracy varies widely (10.4%–47.9%), showing initialization sensitivity on this small partition.
- **Data boundary:** Held-out report is supplemental diagnosis for predeclared seed 42 only; it was not used for model or hyperparameter selection. No architecture/training behavior changed.
- **Boundaries:** No main edits, PR, merge, production promotion, external data, GPU/mobile qualification, or L0 changes. This worklog-only update is after CI run #98; CI did not run on this documentation update.

### HEART-006 numerical architecture — component implementation started — 2026-12-13

- **Branch:** `experiments/heart-006-sinusoidal-gelu`, created from `experiments/heart-005-error-analysis`. HEART-005 experiment branches and `main` remain untouched.
- **Research motivation:** HEART-005 error analysis showed seed sensitivity, weak ModularSum performance, and high-confidence errors. HEART-006 tests a changed inductive bias rather than increasing hidden width.
- **Input contract correction:** HEART-005 has three pattern-identity one-hot features plus three modulo-6 symbols. Each symbol is encoded as four sinusoidal features, so HEART-006 input width is 3 + (3×4) = 15, not 12. With 48 hidden units and 6 outputs, parameter count is 15×48 + 48 + 48×6 + 6 = 1,062.
- **Implemented files:** `experiments/heart-006/Cargo.toml`, `src/lib.rs`, `tests/components.rs`, and dedicated `.github/workflows/heart-006.yml`.
- **Components:** Two-frequency modulo-6 sinusoidal embedding; full 15D example encoder preserving pattern identity; tanh-approximate GELU and analytic derivative of that same approximation; Xavier Normal with standard deviation sqrt(2/(fan_in+fan_out)) using Box-Muller and injected seeded RNG; max-subtracted stable softmax.
- **Numerical safeguards:** Reject invalid symbols/pattern IDs, reject invalid RNG values and non-finite samples, handle extreme finite GELU inputs through asymptotic branches, reject empty/non-finite softmax logits, and normalize after max subtraction.
- **Tests authored:** Circular distance (5 close to 0 vs 3), encoding order/validation, full 15D layout and 1,062 parameter count, GELU negative-region behavior, finite-difference derivative agreement, seeded Xavier reproducibility and scale, invalid RNG/dimensions, and stable softmax for large logits.
- **Verification status:** Code and test files are committed. The GitHub workflow-run lookup and combined commit status returned no runs/status for the latest branch commits; no successful Format, Clippy, or test execution is claimed. No local Rust toolchain was available in this session to execute Cargo commands.
- **Next:** Obtain actual CI execution for HEART-006, fix any formatting/compile/test failures, then implement the 15→48→6 MLP training loop and the four controlled ablations against HEART-005. Do not select or promote the architecture based on component tests alone.
- **Boundaries:** No main edits, PR, merge, production promotion, external data, GPU/mobile qualification, or L0 changes.

- **CI correction history:** Initial run #3 (ID `49051259480`) failed before compile because the nested experiment had not declared an isolated Cargo workspace. Added an empty `[workspace]` table. Run #4 (ID `49051393581`) then reached formatting and reported rustfmt-only differences; these were corrected. A later test run exposed an incorrect test assumption that GELU's derivative must be positive at x=-1. GELU's tanh approximation is non-monotonic in part of the negative region; the derivative is nonzero there but may be negative. The test was corrected to assert nonzero derivative at -1 and positive derivative at -0.5. This was a test expectation correction, not a derivative implementation defect.
- **Latest component CI:** HEART-006 run #9, ID `49051574166`, tested code commit `bf0bac1b25fed470d1bc1e6e022da08eb0823c8d` and completed **success**. Format, Clippy, unit tests, and integration tests passed: 1 unit test + 9 component tests, 10 total, 0 failures.
- **Verified scope:** This CI proves only the numerical components and feature encoder. It does not yet verify a trainable 15→48→6 MLP, optimizer/backpropagation, checkpointing, ablations, or learning/generalization performance.


### HEART-006-B — trainable sinusoidal GELU MLP — completed, quality gate failed — 2026-12-13

- **Branch:** `experiments/heart-006-sinusoidal-gelu`, isolated from HEART-005 Error Analysis. Main and prior HEART-005 branches remain untouched.
- **Design:** `docs/superpowers/specs/2026-12-13-heart-006-mlp-training-design.md`.
- **Architecture:** 15 input features (3 pattern identity + 3 symbols × 4 Fourier features), 48 GELU hidden units, 6 output logits with max-subtracted softmax. Trainable parameters = 1,062. Xavier Normal sigma sqrt(2/(fan_in+fan_out)); Adam beta1=.9, beta2=.999, epsilon=1e-8, LR=.01, batch 16; decoupled WD=1e-3 on weight matrices.
- **Implementation:** `experiments/heart-006/src/model.rs` adds deterministic three-pattern dataset, stratified 390/96/162 split, forward/backprop, Adam, finite checks, training budget and metrics. `examples/early_stopping.rs` evaluates six fixed seeds with validation every 1,000 steps, patience 5 and min_delta 1e-4; held-out test is inspected once for predeclared seed 42. `tests/model.rs` adds dataset/split integrity, normalized probabilities, parameter count, learning-step, budget, deterministic-seed and held-out isolation tests.
- **TDD:** Tests-only commit `a29110ff5306a31713e63361a57963527675716d` produced expected RED CI run #10 (ID `49051850971`) because model APIs were not yet implemented. After implementation, CI passed.
- **Latest verified CI:** Run #22, ID `49052382097`, tested code commit `a1d8930dbf1b81f3935361ae69ca183a81a81583`, completed success. Format, Clippy, all tests, six-seed release evaluation, source archive packaging and artifact upload all passed. Artifact ID `16649813494`, name `heart-006-formatted-source-49052382097`, includes formatted source and `heart006-early-stopping-results.txt`.
- **Validation baseline:** Train-only smoothed baseline validation CE = 1.82633664.
- **HEART-006 validation result:** Six-seed mean best validation CE = 2.93623114 and mean best validation accuracy = 21.0069%; mean selected step = 1,000. Every seed selected its first validation checkpoint (step 1,000), and stopped at step 6,000. This is substantially worse than the train-only baseline CE.
- **Overfit evidence:** At step 1,000, train CE was 0.359–0.529 while validation CE was 2.760–3.142. By step 6,000, train CE fell to 0.00115–0.00169 while validation CE increased to 6.81–8.61. Early stopping did not rescue this representation/training configuration.
- **Seed-42 untouched held-out test (one evaluation):** CE 2.80361312; accuracy 29.0123%. Per pattern: ModularSum CE 2.76858078 / accuracy 18.5185%; ModularProductOffset CE 3.14598018 / accuracy 40.7407%; FoldedXor CE 2.49627840 / accuracy 27.7778%.
- **Runtime:** six-seed run elapsed 3,295 ms on hosted GitHub Actions runner. No mobile/ordinary-hardware inference.
- **Interpretation:** Component correctness and CI success do not imply learning quality. This specific 15→48→6 sinusoidal/GELU/Xavier + Adam(0.01) setup overfits severely and fails the validation baseline. HEART-006 as an architectural hypothesis is not accepted/promoted. Do not tune against held-out test.
- **Next research step:** diagnose optimization/inductive-bias mismatch using predeclared validation-only ablations: learning-rate reduction (e.g. 1e-3), stronger regularization, and representation comparison against one-hot under the same optimizer/seed/split. If the 15D encoding still fails, investigate explicit pairwise Fourier interaction features while keeping parameter count controlled. Add gradient-check and checkpoint/resume tests before any promotion.
- **Boundaries:** No main edits, PR, merge, production promotion, external/private data, GPU/mobile qualification, or L0 changes.


### HEART-006-C — optimizer hyperparameter ablation — implementation in progress — 2026-12-13

- **Branch:** `experiments/heart-006-sinusoidal-gelu`. No changes to `main` or any HEART-005 branch.
- **Motivation:** HEART-006-B's sinusoidal/GELU model with Adam LR=0.01 and WD=1e-3 overfit severely and failed the validation baseline. Do not tune against held-out results.
- **Changes:** Added validated `TrainingConfig` with configurable finite positive learning rate and finite non-negative decoupled weight decay; `Heart006Model::new` retains the original defaults, while `with_config` supports isolated candidates. Adam now consumes the model's configured learning rate and weight decay.
- **Tests:** Added `tests/hyperparameters.rs` for default-protocol compatibility, deterministic custom-config training, and rejection of invalid hyperparameters.
- **Experiment:** Added `examples/hyperparameter_ablation.rs`. Four fixed candidates (LR/WD: 1e-2/1e-3, 1e-3/1e-3, 1e-3/1e-2, 3e-4/1e-2), six seeds, same deterministic 390/96/162 split, 1,000-step validation checks, patience 5, min_delta 1e-4. Candidate selection uses mean validation CE, accuracy as tie-breaker. The held-out set is evaluated once for predeclared seed 42 under the validation-selected configuration.
- **Workflow:** HEART-006 CI now runs the optimizer sweep and uploads its report with the existing source artifact.
- **Verification:** Workflow run #28 (ID `49149245450`) for commit `f978f0b8ffba05c7ae24ab05c2068c7157d004f1` reported failure. The connector returned no step details or downloadable logs, so the failure cause is not established. A subsequent small cleanup commit `f7898cddcc1a896865be4db7cd8a822e7d4b8784` has no workflow result available at the time of this entry. Do not claim this ablation compiles, passes tests, or has produced metrics until a successful CI run and artifact are inspected.
- **Next:** Obtain a fresh CI run on the latest branch head, fix any evidenced failures, inspect the ablation artifact, then implement the representation comparison (sinusoidal versus one-hot) under matched optimizer settings. Do not promote HEART-006 based on these optimizer tests alone.
- **Boundaries:** No production promotion, main edits, PR, merge, external/private data, GPU/mobile qualification, or L0 changes.


### HEART-006-C — CI diagnostics and optimizer-ablation follow-up — 2026-12-13

- **Branch:** `experiments/heart-006-sinusoidal-gelu`.
- **Additional tests:** Extended `tests/hyperparameters.rs` to reject learning-rate/weight-decay combinations whose decoupled multiplicative factor is unstable (`lr * wd >= 1`), including overflow-scale inputs.
- **CI observability:** Added explicit step IDs and an always-run GitHub Actions summary reporting Format, Clippy, tests, early-stopping and optimizer-ablation outcomes. Changed artifact upload to `if: always()` so source and partial experiment output can be inspected even after an earlier failure. Removed a duplicate YAML `if` key found during verification.
- **Commits:** Workflow diagnostics `58947082068563129dbf0e65ef54285dea83e5be`; duplicate-key correction `9cda0dc3b61411d0c5f4a9f30618b81a616444f5`; numerical-bound tests `f1fb15e30210c41b202a9f1301b85a0e7a7fa5fb`.
- **CI status:** Earlier runs #28 (`49149245450`) and #29 (`49149308277`) both failed. The GitHub connector did not expose job steps/logs (logs endpoint returned BlobNotFound), so their failure cause remains unknown. A rerun of #29 also failed without retrievable logs. No workflow run was returned for the later commits above at the time of this update. Do not claim compilation, tests, or optimizer metrics are verified.
- **Local verification:** No Rust toolchain is available in this execution environment; cannot independently run Cargo here.
- **Next gate:** Obtain a verifiable green run with artifact after the workflow observability changes. Then inspect all candidate results. Do not start or select the One-Hot-vs-Sinusoidal representation comparison until the optimizer sweep and CI are evidenced.
- **Boundaries:** No `main` changes, no HEART-005 edits, no PR/merge, no production promotion, no external/private data, no mobile/GPU qualification, no L0 changes.


- **Follow-up CI observation:** Run #32 (ID `49149629076`) was subsequently returned for code commit `f1fb15e30210c41b202a9f1301b85a0e7a7fa5fb` and also concluded `failure`. Job ID `151193296995`; the connector still returned no step details, logs endpoint returned BlobNotFound, and no artifacts were listed. The failure is therefore still not diagnosable from available evidence.


### HEART-006-C — CI failure root-cause investigation — runner never provisioned — 2026-12-13

- **Branch HEAD before this log update:** `bcc48733c40ba684aab59c1a5eea1b872ed0ecc1`. No source/model changes were made during this investigation.
- **Confirmed comparison:** Earlier HEART-006 run #22 (`49052382097`) had a real GitHub-hosted runner (`runner_id=150884253568`), recorded all workflow steps, and passed Format, Clippy, tests, early-stopping evaluation, packaging, and artifact upload.
- **Failed runs:** #28 (`49149245450`), #31 (`49149617573`), and #32 (`49149629076`) all ended within approximately 3–5 seconds after job start. Their job records report `runner_id=0`, empty `steps`, no runner name, and no artifacts. The connector's job-log download returns BlobNotFound because no runner log archive exists.
- **Rerun confirmation:** Reran only failed job #32 once. Attempt 2 created job `151198108060`, which again failed immediately with `runner_id=0` and no steps.
- **Diagnosis:** These failures occur before checkout, toolchain setup, Cargo, formatting, Clippy, tests, or example execution. They are runner-provisioning / GitHub Actions execution failures, not evidence of a Rust compile/test failure. Earlier successful execution on the same workflow proves the workflow has previously provisioned a hosted runner.
- **Remaining uncertainty:** The available API response does not expose the runner-allocation annotation text. Therefore the exact platform reason (for example, Actions spending/billing limit, hosted-runner availability, or repository/account policy) is not confirmed. Do not claim a specific billing cause.
- **Code review:** Static review of the optimizer config, model update path, tests, and ablation protocol did not reveal a demonstrated compile-time defect. This is not a substitute for executing Cargo. The optimizer ablation has no verified metrics yet.
- **Next gate:** Restore GitHub-hosted runner availability or obtain the exact annotation in the GitHub Actions UI, then rerun the existing workflow. Only after a real runner executes all steps and the artifact is inspected may the optimizer sweep be accepted.
- **Boundaries:** No `main` edits, no HEART-005 edits, no production promotion, no PR/merge, no L0 changes.


### HEART-006-D — Full isolated-source and workflow audit — 2026-12-13

- **Reviewed exact branch snapshot:** `2cb58ec0b98520bbe60eedeb5f3948e6b8d3a22e`.
- **Files reviewed:** HEART-006 Cargo manifest, numerical primitives, model/optimizer, all three integration/unit test files, early-stopping example, optimizer-ablation example, and the complete HEART-006 GitHub Actions workflow.
- **Workflow finding:** `runs-on: ubuntu-latest`, workflow event/path filters, step ordering, and read-only contents permission are structurally valid for this workflow. The artifact upload is post-test reporting and does not grant runner provisioning. The workflow has `workflow_dispatch` enabled, but the available GitHub connector does not expose a dispatch action.
- **Source review:** The sinusoidal embedding, GELU derivative, stable softmax, Xavier normal sampler, Adam bias correction, batch-gradient averaging, deterministic stratified split, and validation-only candidate selection were checked against their implementation. No definite mathematical or Rust source defect was established from static inspection.
- **Coverage gaps noted:** Public `Example` values permit construction of invalid targets; the forward path rejects them, but direct tests do not explicitly assert this. The numerical test suite could also add broader finite-difference checks and explicit Xavier edge cases. These are test-hardening opportunities, not a proven cause of the CI failures.
- **CI root cause reaffirmed:** Failed jobs terminate with `runner_id=0` and zero steps; the successful historical run #22 used an actual hosted runner and completed all steps. The latest failed attempts therefore cannot establish a source compile/test regression.
- **External blocker:** Exact GitHub runner-provisioning annotation is not accessible through the connected GitHub API surface. Browser inspection is unavailable in this execution context. Owner must inspect the run's **Annotations** / failure detail in GitHub Actions, or restore hosted-runner availability.
- **No code/workflow behavior changed in this audit.** Do not weaken CI, skip checks, or claim HEART-006 verified until a real runner executes the workflow and the optimizer-ablation artifact is reviewed.


### HEART-006 restart audit — 2026-12-13

- **Purpose:** Re-check the experiment from the live repository state after the Product Owner supplied GitHub's exact runner-allocation error.
- **Live refs:** `experiments/heart-006-sinusoidal-gelu` was confirmed at `a7b1e93877cda4f4ba6a7a925df5ece13b3b44d3`; `main` was independently confirmed at `d11e1dae577dfaa3c54c054316654069244c96da`. No branch was reset, force-pushed, merged, or deleted.
- **Files re-read:** HEART-006 `model.rs`, `lib.rs`, `hyperparameters.rs`, `hyperparameter_ablation.rs`, `early_stopping.rs`, `Cargo.toml`, the dedicated workflow, and this worklog.
- **Static source findings:** The sinusoidal encoder, GELU approximation/derivative, Xavier-normal sampler, stable softmax, Adam bias correction, batch-gradient averaging, deterministic stratified split, and validation-only candidate ranking are internally consistent on inspection. This is a static review only, not a compile/test result.
- **Hardening gaps identified:** Public `Example` values can be constructed with invalid fields; the internal forward path rejects them, but public convenience APIs (`probabilities`, `predict`, and `evaluate`) currently use `expect`/unchecked target indexing and can panic on malformed input. Add explicit API-contract tests and decide whether fallible `try_*` methods are needed before expanding external use. Additional numerical tests should finite-difference-check GELU derivatives and cover Xavier sampler edge cases. These are source-review findings, not the cause of the GitHub runner failure.
- **Workflow diagnosis:** GitHub reported: “The job was not started because recent account payments have failed or your spending limit needs to be increased.” The runner is therefore blocked before any workflow step executes. Fix account billing/spending limit before attempting a fresh Actions run; do not repeatedly rerun while blocked.
- **Verification boundary:** No Rust toolchain is available in this session, and no hosted runner was allocated. Format, Clippy, tests, optimizer ablation, benchmark, and artifact upload remain **UNVERIFIED** for this branch head.
- **Next engineering sequence:** (1) resolve GitHub Actions billing; (2) add the API/numerical hardening tests test-first; (3) run Format, Clippy, all tests and inspect actual logs; (4) execute the six-seed/four-config validation ablation; (5) inspect held-out results once for the predeclared seed/config protocol; (6) accept or reject HEART-006 based on declared gates. Do not tune against held-out data or promote an unqualified model.


### HEART-006 — first complete hosted run and measured outcome — 2026-12-13

- **Run:** Dedicated GitHub Actions run #33, ID `49152220457`, on code/workflow commit `7490040e7919f7c68d1e0cb377e86fa301c60156`; job conclusion **success**. The account billing/spending-limit blocker is cleared sufficiently for this run to allocate a hosted runner.
- **CI gates:** Rust toolchain setup, environment capture, Format, Clippy, all experiment tests, six-seed early-stopping evaluation, four-candidate optimizer ablation, result packaging, and artifact upload all completed successfully.
- **Artifact:** `heart-006-formatted-source-49152220457`, ID `16691784479`, 11,733 bytes. Downloaded and inspected; it contains the formatted-source archive and both raw evaluation outputs.
- **Early-stopping result:** Validation train-only baseline CE = 1.82633664. With LR=1e-2 / WD=1e-3, mean best validation CE across six seeds = 2.93623114 and mean accuracy = 21.0069%; best checkpoint was step 1,000 for every seed. Seed-42 held-out CE = 2.80361312, accuracy = 29.0123%. This configuration is substantially worse than the validation baseline.
- **Optimizer ablation:** Four fixed candidates × six seeds completed. Mean validation CE / accuracy:
  - LR=1e-2, WD=1e-3: 2.93623114 / 21.0069%.
  - LR=1e-3, WD=1e-3: 1.97252825 / 14.9306%.
  - LR=1e-3, WD=1e-2: 1.97064586 / 14.9306%.
  - LR=3e-4, WD=1e-2: **1.87045175 / 18.2292%** (selected by validation CE).
- **Held-out once:** The validation-selected LR=3e-4 / WD=1e-2 candidate, seed 42, scored held-out CE 1.89519237 and accuracy 17.2840%. Per-pattern accuracies: ModularSum 14.8148%, ModularProductOffset 18.5185%, FoldedXor 18.5185%.
- **Decision:** The run and all code-quality/test gates are GREEN, but HEART-006 is **NOT ACCEPTED**. The selected candidate's mean validation CE (1.87045175) still fails to beat the train-only baseline (1.82633664); its one-time held-out accuracy is only 17.2840%. A successful workflow is not evidence that the model learned the task adequately.
- **Next engineering action:** Preserve the fixed held-out partition and do not tune against it. Investigate the model/data/optimization mismatch using train/validation diagnostics, check baseline accuracy and per-pattern validation metrics, and formulate a new hypothesis before changing architecture or training protocol. Add the previously identified public-input and numerical edge-case tests test-first. Do not silently relax the baseline gate.
- **Boundaries:** No production promotion, PR, merge, `main` changes, L0 changes, external data, or mobile/GPU qualification.


### HEART-007 — compact GRU architecture experiment — first evaluation — 2026-12-13

- **Branch:** `experiments/heart-007-gru`, created from HEART-006's recorded experiment snapshot. HEART-006 and HEART-005 remain unchanged. `main` remains unchanged.
- **Hypothesis:** The corpus consists of ordered three-symbol rules. A compact recurrent model may capture position-sensitive interactions more effectively than the flattened HEART-006 MLP.
- **Architecture:** One-layer GRU, hidden width 12; each of the three original symbols is processed sequentially. Each time-step input is 9D (3-way pattern one-hot + 6-way symbol one-hot). Standard update/reset/candidate gates, tanh candidate, final-state 6-class linear head. Total trainable parameters = 870, versus 1,062 for HEART-006. No external ML dependencies; pure Rust BPTT and Adam.
- **Data protocol:** Reuses HEART-006's deterministic synthetic data and exact seed-42 split (390 train / 96 validation / 162 held-out), six initialization seeds [0, 1, 7, 42, 2026, u64::MAX], validation-only early stopping every 1,000 updates (patience 5, min_delta 1e-4). Held-out inspected once for predeclared seed 42 only.
- **TDD/CI:** Contract tests were committed before implementation. The RED workflow run #2 (ID `49153048193`) failed at Clippy because the tested GRU API did not yet exist; this is the expected pre-implementation failure. After implementation, run #6 (ID `49153175992`) passed Format, Clippy, tests, six-seed evaluation and artifact upload. A follow-up correction to apply decoupled weight decay to weight matrices only was verified in run #7 (ID `49153238387`), which also passed all steps. Latest verified code commit: `5559ce882f61162ecd64c5d02d175d9fa129e612`. Artifact ID `16692501741`, SHA256 `6f40c6e12c3173df4021eba3c4fd3b6e92caf1c30370e9a1e1f07747ad14ab78`.
- **Measured six-seed validation:** Mean best validation CE = **1.44608808**, mean best validation accuracy = **36.6319%**. HEART-006's validation-selected optimizer result was CE 1.87045175 / accuracy 18.2292%. The GRU beats the train-only smoothed validation CE baseline 1.82633664. Individual GRU validation CE varied by seed: 1.33584, 1.18807, 1.39912, 1.86182, 1.44262, 1.44906.
- **Held-out once:** Seed 42 GRU CE = **2.08079068**, accuracy = **29.6296%**. Per-pattern accuracy: ModularSum 24.0741%, ModularProductOffset 35.1852%, FoldedXor 29.6296%. HEART-006's validation-selected candidate scored 17.2840% held-out accuracy. This is a promising improvement, not yet robust generalization proof; held-out CE remains relatively high and seed variability is material.
- **Overfitting observation:** Training CE continues falling sharply while validation CE generally worsens after the best checkpoint (mostly step 2,000; seed 42 step 3,000). Early stopping is necessary. Runtime on the hosted runner for the six-seed run: 3,507 ms; this is not a mobile/device performance claim.
- **Quality decision:** HEART-007 is **implemented and CI-verified, but NOT ACCEPTED / NOT PROMOTED**. Validation beats the baseline and improves materially over HEART-006, but held-out performance and seed sensitivity still require further controlled study. Do not tune against held-out data.
- **Remaining engineering checks:** Add a finite-difference gradient check for BPTT, test optimizer/step-budget edge cases, and run a validation-only learning-rate/weight-decay sweep or other predeclared regularization experiment. Preserve the same split and six seeds. Keep held-out untouched until the validation-selected configuration is frozen.
- **Boundaries:** No main edits, PR, merge, production promotion, HEART-005/006 changes, L0 changes, external data, or mobile/GPU qualification.


### HEART-007 — BPTT gradient verification and validation-only optimizer sweep — 2026-12-13

- **Branch:** `experiments/heart-007-gru`. Latest implementation/evaluation commit before this log update: `08cfc9ed7d5f1fa765d7c16f6658641abd827375`. `main` remains `d11e1dae577dfaa3c54c054316654069244c96da`.
- **Gradient verification:** Added a central finite-difference test comparing analytical BPTT gradients against numerical derivatives at 11 parameter positions spanning update gate input/recurrent/bias, reset gate input/recurrent/bias, candidate input/recurrent/bias, and output head. Tolerance: relative error < 2e-4 or absolute error < 2e-7. The test passed in hosted CI run #13 (ID `49154695879`) and again in run #16. The helper loss function is test-only to keep production Clippy clean.
- **Guard tests:** Added tests proving training rejects a request beyond `MAX_TRAINING_STEPS` before updating parameters and rejects an empty training partition without advancing the step counter.
- **Validation-only sweep:** Added `examples/hyperparameter_sweep.rs`; four predeclared LR/WD candidates × six seeds, same seed-42 390/96/162 split, 1,000-step validation checkpoints, patience 5, min_delta 1e-4. Candidate selection by mean validation CE; accuracy is reported as a secondary metric. No held-out rows were accessed by this sweep.
- **CI:** Run #16, ID `49154824146`, completed successfully on commit `08cfc9ed7d5f1fa765d7c16f6658641abd827375`. Format, Clippy, all tests, four-config six-seed sweep, and artifact upload passed. Artifact ID `16693770347`, SHA256 `be544ed599bf2b2e15d1faabd0da5ae4ebd424c7d4755796a20155060119eeb1`; downloaded and inspected.
- **Baseline:** Train-only smoothed validation CE = 1.82633664.
- **Sweep results (mean best validation CE / accuracy):**
  - LR=1e-3, WD=1e-3: 1.43597644 / 32.6389%.
  - LR=3e-3, WD=1e-3 (original default): 1.44608808 / 36.6319%.
  - LR=3e-3, WD=1e-2: **1.38366630 / 43.7500%** — selected by validation CE.
  - LR=3e-4, WD=1e-2: 1.81388400 / 18.4028%.
- **Selected-candidate seed spread:** Validation CE/accuracy by seed for LR=3e-3 / WD=1e-2:
  - seed 0: 1.31666098 / 42.7083%.
  - seed 1: 1.05465788 / 63.5417%.
  - seed 7: 1.38181761 / 37.5000%.
  - seed 42: 1.72498506 / 39.5833%.
  - seed 2026: 1.39092242 / 46.8750%.
  - seed u64::MAX: 1.43295389 / 32.2917%.
- **Interpretation:** Stronger weight decay improves mean validation CE and accuracy versus the original default. The best config beats the baseline by 0.44267034 CE and improves mean validation accuracy by 7.1181 percentage points over the original default. However, the seed-42 validation result remains weaker than the other seeds and the spread is material; no robust-generalization claim is justified.
- **Held-out discipline:** The sweep prints `held_out_accessed=false` and does not read the held-out partition. The earlier exploratory seed-42 held-out result under the original default config (CE 2.08079068 / accuracy 29.6296%) remains recorded; it must not be used to tune the next config. Since that held-out set has already been inspected once, it is not a pristine final test for a new selected config.
- **Decision:** HEART-007 is **gradient-checked and CI-verified, but NOT ACCEPTED / NOT PROMOTED**. Next work should investigate seed sensitivity and design a genuinely separate generalization evaluation, ideally with newly generated task instances or a predeclared independent corpus. Do not claim mobile/GPU performance or modify HEART-005/006, L0, or `main`.


### HEART-007 — multi-split validation robustness study — protocol added — 2026-12-13

- **Branch:** `experiments/heart-007-gru`. Added `experiments/heart-007/examples/robustness_study.rs` and wired it into `.github/workflows/heart-007.yml`.
- **Frozen configuration:** LR=3e-3 / WD=1e-2, selected by the earlier validation-only sweep. No hyperparameter re-selection is performed in this study.
- **Protocol:** Five new deterministic partition seeds [13, 77, 2027, 9001, 65535] × six initialization seeds [0, 1, 7, 42, 2026, u64::MAX], for 30 validation-only runs. Early stopping remains validation-only (1,000-step checkpoints, patience 5, min_delta 1e-4).
- **Tests in the example:** Assert the frozen config and unique split seeds; assert the expected 390/96/162 partition sizes and that different split seeds change training membership.
- **Data discipline:** The same finite 648-row synthetic corpus is repartitioned; this is a partition-sensitivity diagnostic, not independent data or a true independent generalization test. The study does not iterate over held-out rows and prints `held_out_accessed=false`.
- **Verification status:** Protocol and CI workflow are committed. Hosted execution and measured results are pending; do not claim the study passed until the new workflow completes and its artifact is inspected.
- **Boundaries:** HEART-007 remains NOT ACCEPTED / NOT PROMOTED. No changes to `main`, HEART-005/006, L0, or forbidden directories; no mobile/GPU qualification.


- **First CI attempt:** Run #18 (ID `49155474667`) allocated a hosted runner. Format and Clippy passed; the Tests step failed because Rust arrays do not provide `dedup()`. The failure was isolated to the new protocol test helper; neither GRU implementation nor prior tests were reported failing.
- **Correction:** Replaced the fixed array with a `Vec` before sorting/deduplicating in commit `0a47c50bb299e13d1a7e460a22d16ce645d187d5`. Updated the workflow description in `3f61a6fcc8c4c6285e3fa763490c34b8b1f16b87` to retrigger the workflow. A follow-up run for the corrected head has not yet been returned by the connected GitHub Actions API; compilation/tests and robustness metrics therefore remain pending.


### HEART-007 — multi-split validation robustness — CI verified — 2026-12-13

- **Branch:** `experiments/heart-007-gru`. Protocol source: `experiments/heart-007/examples/robustness_study.rs`.
- **Hosted CI:** Run #20, ID `49155546711`, head commit `3f61a6fcc8c4c6285e3fa763490c34b8b1f16b87`; conclusion **success**. Format, Clippy, tests, four-config × six-seed validation sweep, 30-run multi-split robustness study, and artifact upload all passed.
- **Frozen model configuration:** LR=3e-3, WD=1e-2.
- **Robustness protocol:** 5 split seeds × 6 initialization seeds = 30 runs. Mean validation CE / accuracy by split:
  - split 13: 1.38592795 / 42.5347%; train-only baseline CE 1.82700482.
  - split 77: 1.43447843 / 35.9375%; baseline 1.84943287.
  - split 2027: 1.37924480 / 35.7639%; baseline 1.79861978.
  - split 9001: 1.52329555 / 38.5417%; baseline 1.83577706.
  - split 65535: 1.41121384 / 30.5556%; baseline 1.80857476.
  - Overall 30-run mean validation CE=1.42683211, accuracy=36.6667%; min/max per-run validation CE=1.06738455 / 1.85009744. All five split-level mean CEs beat their corresponding train-only baseline.
- **Data discipline:** Logs confirm `held_out_accessed=false`. The same finite synthetic corpus is repartitioned, so these results quantify partition/initialization sensitivity only; they are not independent generalization evidence.
- **Artifact:** `heart-007-gru-results-49155546711`, artifact ID `16692554642`.
- **Decision:** HEART-007 remains **NOT ACCEPTED / NOT PROMOTED**. Seed and split variability remain substantial; prior held-out evaluation was already inspected. Do not tune against it.
- **Next action:** Design a genuinely fresh, independently generated task corpus (with explicit generation-domain separation and a preregistered untouched test partition) before any new final generalization claim. Do not merely reshuffle the existing 648-row corpus and call it independent.
- **Boundaries:** No changes to `main`, L0, HEART-005/006, or protected directories. No mobile/GPU performance qualification.


### HEART-008 — independent sequence-generalization benchmark — specification drafted — 2026-12-13

- **Status:** Specification only; implementation has not started.
- **File added:** `experiments/heart-008/README.md`.
- **Motivation:** HEART-007's five split seeds only repartition the same 648 exhaustive examples (three task families × all 6^3 length-3 tuples). The split study is useful robustness evidence but not a fresh-data generalization test. The prior held-out partition was already inspected.
- **Proposed benchmark:** 16-symbol vocabulary, variable sequence lengths 3–8, eight output classes, task-conditioned recurrent input, and three deterministic algorithmic task families (modular sum, alternating checksum, rolling product-offset).
- **Data controls:** Versioned generator; disjoint sample-ID ranges and PRNG streams; cross-partition duplicate checks; balanced task/length histograms; manifest and partition digests; validation-only tuning; one-time final test after freeze.
- **Model controls:** New compact pure-Rust GRU with learned token/task embeddings; finite-difference checks; six initialization seeds; train-only and non-recurrent baselines; per-task and per-length metrics.
- **Acceptance proposal:** Beat both baselines on mean validation CE, no task-family validation accuracy below a pre-registered floor, all CI checks green, then freeze before one final-test run. Thresholds must be finalized before implementation/evaluation.
- **Boundaries:** This remains an algorithmic benchmark, not evidence of language/reasoning/code capability. HEART-007 remains not accepted; no held-out reuse, main changes, protected-directory changes, L0 completion, or device/GPU claims.


### HEART-008 — benchmark data generator foundation — implementation started — 2026-12-13

- Added standalone crate `experiments/heart-008` with a deterministic v1 data generator.
- Implemented 16-symbol tokens, sequence lengths 3–8, eight output classes, and three task functions: modular sum, alternating checksum, and rolling product-offset.
- Implemented train/validation/final-test partitions with disjoint sample-ID ranges and independent PRNG streams; exact (task, sequence) duplicates are rejected across all partitions.
- Added partition manifest counts, aggregate task/length histograms, and stable FNV-1a digests.
- Added tests for deterministic generation, digest stability, partition sizes, unique IDs, cross-partition sequence uniqueness, valid targets, balanced task/length histograms, hand-computed task outputs, and invalid inputs.
- Extended HEART-007 workflow triggers and added HEART-008 fmt/Clippy/tests plus generator smoke check.
- **Verification:** Hosted CI for this implementation is pending. No HEART-008 model architecture or training code exists yet; do not describe the benchmark as complete.


- **HEART-008 CI correction note:** First workflow run #21 (ID `49157006368`) stopped at Format because Cargo treated the standalone crate as an implicit member of the root workspace. Added an explicit empty `[workspace]` table to `experiments/heart-008/Cargo.toml`, and updated CI to format the standalone crate before checking it. The corrected run has not yet been confirmed through the Actions API. HEART-008 remains unverified until Format, Clippy, and tests all pass.


### HEART-008 — embedded GRU core and gradient verification — 2026-12-13

- **Branch:** `experiments/heart-007-gru`. No `main` changes.
- Added `experiments/heart-008/src/model.rs`: pure-Rust one-layer GRU with learned 16×4 token embeddings and 3×2 task embeddings, 8 hidden units, variable-length 3–8 sequence processing, and 8-class output.
- Model parameter count: **502**. Initialization is deterministic for a fixed seed. Public inference API exposes normalized probabilities and argmax prediction; loss and analytical BPTT gradient diagnostics are available for experiment development.
- Added finite-difference gradient tests covering token embedding, task embedding, input/recurrent GRU weights, candidate path, and output bias. Tests also cover normalized finite probabilities, deterministic initialization/prediction, and invalid token rejection.
- **TDD/CI correction trail:** First implementation CI exposed strict Clippy issues; subsequent run exposed a mistaken expected-parameter-count expression in the test. Both were corrected. The model's gradient finite-difference test passed.
- **Hosted CI:** Run #36, ID `49158986767`, head commit `57fbe49ada282411093442854b1e688408b6aa6e`; conclusion **success**. Format, root Clippy, HEART-007 tests, HEART-008 Clippy, HEART-008 tests, generator manifest smoke check, existing HEART-007 validation sweep, and existing HEART-007 robustness study all passed.
- **Artifact:** `heart-007-gru-results-49158986767`, artifact ID `16695116295`. The two sweep/robustness steps are HEART-007 diagnostics; they are not HEART-008 training or performance results.
- **Current boundary:** HEART-008 model is not trained. No validation score, task-family accuracy, generalization result, mobile/GPU performance, or acceptance claim exists yet. The final-test partition remains untouched by model tuning.
- **Next:** implement bounded Adam training with validation-only early stopping, baselines, per-task/per-length metrics, and six-seed evaluation. Keep final-test access disabled until protocol and thresholds are frozen.


### HEART-008 — bounded Adam training API and successful CI — 2026-12-13

- **Branch:** `experiments/heart-007-gru`; latest verified code commit: `1cd10d6cd05bfd1d067d21716bb8341c5bdd3fea`. No `main` changes.
- Added configurable Adam mini-batch training, decoupled weight decay, global gradient-norm clipping, hard step budget, deterministic optimizer state, and batch evaluation returning mean cross-entropy and accuracy.
- Added tests for same-seed deterministic updates, parameter mutation after a valid update, empty-batch rejection, exhausted-budget rejection without mutation, invalid configurations, and empty evaluation input.
- **Hosted CI:** Run #40, ID `49159322998`, conclusion **success**. Format, root Clippy, HEART-007 tests, HEART-008 Clippy, HEART-008 tests, generator manifest smoke check, HEART-007 validation sweep, HEART-007 robustness study, and artifact upload all passed.
- **Artifact:** `heart-007-gru-results-49159322998`, artifact ID `16694953957`. Existing sweep and robustness jobs still exercise HEART-007 only; they do not train or evaluate HEART-008.
- **HEART-008 status:** Generator + 502-parameter GRU + analytical BPTT + bounded Adam training/evaluation APIs are implemented and CI-verified. The end-to-end HEART-008 trainer, validation-only early stopping, baseline implementations, per-task/per-length metrics, and multi-seed HEART-008 experiment are not yet implemented. No HEART-008 training score or generalization claim exists. Final-test partition remains untouched.
- **Next:** build the HEART-008 training/evaluation harness and baselines; select hyperparameters only on train/validation; preregister thresholds before final-test access.


### HEART-008 — six-seed training harness implementation — 2026-12-13

- **Branch:** `experiments/heart-007-gru`; no `main` changes.
- Added `experiments/heart-008/examples/train.rs` with six fixed initialization seeds, deterministic shuffled mini-batches, a 200-update hard budget, validation-only evaluation every 20 updates, patience-based early stopping, and best-validation-checkpoint selection.
- Added two train-only baselines: task-conditioned class-frequency prior (with add-one smoothing and CE) and a non-recurrent task-conditioned token-histogram nearest-centroid classifier (accuracy only; no fabricated CE for an uncalibrated hard classifier).
- The harness reports validation CE/accuracy by seed, per task, and per sequence length; logs generator version and train/validation digests; explicitly prints `final_test_accessed=false`. The final-test partition is generated as part of the benchmark object but never read by the training/evaluation code.
- Added the harness to CI and artifact capture. First full Clippy run #44 failed on one strict style lint (`manual_is_multiple_of`); corrected in commit `107a97eda94c36a5d15b876c4f8c180748d3ec54`.
- **Verification:** Latest branch-head CI run #45 (ID `49160063595`) is in progress at the time of this entry. No training metric, baseline comparison, or HEART-008 acceptance result is claimed until the run and its artifact are inspected.
- **Boundaries:** No final-test access, no mobile/GPU/ARM claims, no L0 completion, no protected-directory changes, no promotion, and no `main` edits.


### HEART-008 — first six-seed training report and budget adjustment — 2026-12-13

- **First complete harness CI:** Run #47, ID `49160186314`, succeeded on code commit `8d27bd2498689fd407ce7bce39bbd3f72799ec14`; Format, Clippy, tests, generator smoke check, HEART-008 trainer, and existing HEART-007 experiment jobs passed. Artifact upload completed.
- **Initial protocol result (2,000 update cap):** six-seed mean validation CE **2.019687**, accuracy **15.28%**. Train-only task/class-frequency baseline: CE **2.073692**, accuracy **13.20%**. Non-recurrent task-conditioned token-histogram nearest-centroid baseline accuracy **12.00%** (CE intentionally not reported because this is an uncalibrated hard classifier). The GRU's aggregate validation metrics beat both baselines, but only modestly.
- **Per-task weakness:** RollingProductOffset8 was the strongest task (seed-level accuracy roughly 18.6–20.7% in most runs), while ModularSum8 and AlternatingChecksum8 remained near 12–14%. No task meets the proposed 35% validation floor. Per-length accuracies remained low, roughly 13–18% depending on seed/slice.
- **Important diagnosis:** All six runs selected the maximum 2,000 update checkpoint; the early-stopping patience condition did not fire. This is a training-budget censoring signal, not evidence that 2,000 updates are sufficient. The run did not access final-test examples; logs explicitly recorded `final_test_accessed=false`.
- **Next validation-only adjustment:** Increase the hard cap to 10,000 updates, evaluate every 250 updates, retain patience 8, and report train as well as validation metrics to distinguish under-training from overfitting. This is a budget diagnostic, not a final-test-informed change. Commit `e22a4fd9b6993e41b6792122be2ed1cce2829d2d` contains this change; its CI/evaluation is pending.
- **Decision:** HEART-008 remains **NOT ACCEPTED / NOT PROMOTED**. Do not inspect final-test labels or claim useful language/reasoning ability. No `main`, L0, protected-directory, device, or GPU changes.


### HEART-008 — 10,000-update validation diagnostic — 2026-12-13

- **Hosted CI:** Run #48, ID `49160339636`, succeeded on code commit `e22a4fd9b6993e41b6792122be2ed1cce2829d2d`. All format, Clippy, tests, generator, HEART-008 training, HEART-007 sweep/robustness, and artifact steps passed.
- **Protocol:** Same fixed generator seed and train/validation partitions; six initialization seeds; LR=0.003, WD=0.01; max 10,000 updates; validation check every 250 updates; patience 8; batch size 32. Final-test access explicitly false.
- **Results:** Six-seed mean validation CE **1.350627**, accuracy **28.58%**, compared with train-only class-frequency baseline CE **2.073692**, accuracy **13.20%**, and non-recurrent histogram-centroid accuracy **12.00%**. Training CE/accuracy and validation CE/accuracy were both recorded for every seed. Runtime for the six-seed harness was **12.097 s** on hosted CI.
- **Task means across seeds (computed from per-seed slice output):** ModularSum8 about **24.9%**, AlternatingChecksum8 about **25.6%**, RollingProductOffset8 about **35.4%**. Thus only RollingProductOffset8 clears the provisional 35% floor; the other two do not. Per-length performance also remains uneven, especially length 5.
- **Convergence signal:** Five seeds selected the 10,000-step cap; one selected 9,750. Validation was still improving sufficiently that patience did not terminate most runs. The 2,000-step budget was clearly too short, and the 10,000-step run still does not establish convergence for most seeds.
- **Next:** Extend the same validation-only diagnostic to a 30,000-update cap with validation checks every 500 steps, keeping the architecture and optimizer fixed. This is solely to determine whether the candidate is still under-trained. Commit `1ac09f8d3b55c9be693867647593d4917bd29bee`; CI pending.
- **Decision:** HEART-008 remains **NOT ACCEPTED / NOT PROMOTED**. The aggregate baseline improvement is encouraging but two task families fail the proposed floor. No final-test access, `main` change, L0 completion, protected-directory edit, mobile/GPU claim, or model capability claim.


### HEART-008 — 30,000-update run and CI artifact recovery — 2026-12-14

- **Run #49:** ID `49160475820`, code commit `1ac09f8d3b55c9be693867647593d4917bd29bee`. Format, Clippy, HEART-007 tests, HEART-008 Clippy/tests, generator smoke test, 30,000-update six-seed trainer, four-config HEART-007 sweep, and HEART-007 multi-split study all completed successfully. However, the `Upload experiment results` step failed and the workflow remained stuck in post-job cleanup. No artifact was available to inspect; the 30k metrics are therefore **not yet claimed**.
- The 30k training command's process exit was successful, but absence of a retrievable report prevents validating its numerical outcome. Do not infer metrics from the previous 10k run.
- Hardened workflow in commit `06dc089b4c0b4948737c460cfde9e4abb82eeadd`: verify all three report files are non-empty before upload, append the HEART-008 report to GitHub Step Summary, fail on missing artifact files, and disable unnecessary compression. This creates a fresh CI verification path for the report and artifact.
- **Boundaries:** final-test remains untouched; no model acceptance, no `main`, no L0 completion, no protected-directory changes, no device/GPU qualification.


### HEART-008 — capacity and positional-input ablations — 2026-12-14

- **16-unit GRU candidate (no positional embedding):** Run #55, ID `49162274148`, commit `78d6ea08e77a74e858629def224fb8d5ac5bd548`, passed the full workflow including artifact upload. Parameter count increased from 502 (8 hidden) to **1,310**. Six-seed mean validation CE **1.053078**, accuracy **43.42%**, versus the 8-unit/30k candidate's CE **1.268436**, accuracy **31.74%**. Train accuracy was 44.04–51.52%; validation accuracy 41.53–48.02%, so the aggregate train/validation gap is modest. Task validation means: ModularSum8 **28.51%**, AlternatingChecksum8 **25.36%**, RollingProductOffset8 **76.39%**. This is a material aggregate gain, but two task families remain below the provisional 35% floor and seed sensitivity remains visible.
- **Position-embedding ablation:** Added learned 2D embeddings for sequence positions 0–7 to the 16-unit GRU (1,422 parameters), including analytical gradient coverage. Run #58, ID `49162596596`, commit `7512e6889517306b3a3f63523055c08deca06462`, passed full CI and artifact upload. Six-seed mean validation CE **1.063301**, accuracy **43.38%**. This did not improve over the 1,310-parameter no-position model (slightly worse CE, essentially equal accuracy); per-task means were ModularSum8 25.81%, AlternatingChecksum8 23.66%, RollingProductOffset8 80.68%. **Decision: reject positional embeddings for now**; no reason to keep the extra parameters.
- **24-unit capacity candidate:** Added a test-first parameter-count assertion (RED confirmed 1,422 vs expected 2,502), then removed the positional embeddings and increased hidden width to 24. Parameter count is **2,502**. Finite-difference gradient probe indices were realigned to the 24-unit parameter layout. Run #61, ID `49162953285`, on commit `ef46ca5dc4d6c2a1acebd94053e1ec616be66876`: Format, root Clippy, HEART-007 tests, HEART-008 Clippy, HEART-008 tests, and generator smoke test have passed; the six-seed training report is still running. No 24-unit performance claim yet.
- **Next decision:** Inspect the 24-unit report before considering more capacity. Keep final-test untouched and do not accept/promote based on validation alone. No main, L0, protected-directory, device, or GPU changes.


### HEART-008 — 24-unit GRU capacity result — 2026-12-14

- **Branch:** `experiments/heart-007-gru`; no `main` changes.
- **CI:** Run #61, ID `49162953285`, head `ef46ca5dc4d6c2a1acebd94053e1ec616be66876`, completed successfully. Format, root Clippy, HEART-007 tests, HEART-008 Clippy/tests, generator smoke check, six-seed HEART-008 trainer, HEART-007 validation sweep/robustness study, report verification, and artifact upload all passed. Artifact ID `16696199366`.
- **Candidate:** 24-hidden-unit GRU, no learned positional embeddings, 2,502 parameters; LR=0.003, WD=0.01, up to 30,000 updates, six initialization seeds. The trainer's validation-only checkpoint selection was retained. Total six-seed hosted-CI training time: 144.202 seconds.
- **Aggregate validation:** mean CE **0.952837**, mean accuracy **48.69%**. Train-only class-frequency baseline: CE **2.073692**, accuracy **13.20%**. Non-recurrent token-histogram nearest-centroid baseline: accuracy **12.00%** (CE not applicable to its uncalibrated hard predictions).
- **Task means across six seeds:** ModularSum8 **36.88%**, AlternatingChecksum8 **30.88%**, RollingProductOffset8 **78.30%**. The aggregate result is substantially better than GRU-16 (CE 1.053078 / accuracy 43.42%), but AlternatingChecksum8 remains below the provisional 35% task floor.
- **Seed sensitivity:** individual validation accuracy ranged from **41.87% to 56.60%**. Most seeds selected checkpoints close to the 30,000-update cap; convergence is not established.
- **Protocol:** logs explicitly state `final_test_accessed=false`. No final-test examples were read. No language/reasoning/code-generation claim, mobile/GPU/ARM qualification, L0 completion, protected-directory changes, production promotion, or `main` edits.
- **README:** updated with the GRU-8/16/24 comparison, task means, baseline comparison, and next-step plan (commit `3e2cba746eab3e79cd2ac925bb91c00e8943a130`).
- **Next engineering experiment:** add a deterministic, fixed timestep-parity input feature (not learned positional embeddings) and run it as a validation-only ablation. Rationale: AlternatingChecksum8 depends explicitly on even/odd token positions, while the current recurrent input contains token and task embeddings only. Compare against the frozen GRU-24 baseline; retain no change unless the weak task improves without unacceptable regressions elsewhere.
- **Decision:** HEART-008 remains **NOT ACCEPTED / NOT PROMOTED**. Do not access final-test until candidate and thresholds are frozen.


### HEART-008 — fixed timestep-parity ablation result — 2026-12-14

- **Branch:** `experiments/heart-007-gru`; code commit `c6808daa94613c8b8600cc4f94dda12b27beeeb9`; no `main` changes.
- **CI:** Run #64, ID `49164669438`, completed successfully. Format, root Clippy, HEART-007 tests, HEART-008 Clippy/tests, generator smoke check, six-seed HEART-008 training, HEART-007 sweep/robustness diagnostics, report verification, and artifact upload all passed. Artifact ID `16697148533`.
- **Implementation:** Added one fixed scalar to each recurrent input: +1 for even token positions and -1 for odd positions. It is not a learned positional embedding. Model has 2,574 parameters (24-unit GRU); finite-difference gradient test probes include parity-input weights. The test-first attempt initially failed because implementation had not yet been added; after implementation all HEART-008 tests passed.
- **Training:** six fixed initialization seeds, LR=0.003, WD=0.01, max 30,000 updates; validation-only early stopping/checkpoint selection. Aggregate mean validation CE **0.894555**, mean validation accuracy **50.94%**, versus the frozen 24-unit no-parity candidate CE **0.952837**, accuracy **48.69%**. The baseline task/class-frequency model achieved CE **2.073692**, accuracy **13.20%**; non-recurrent histogram-centroid baseline accuracy **12.00%**.
- **Task means across six seeds:** ModularSum8 **37.255%**, AlternatingChecksum8 **35.078%**, RollingProductOffset8 **80.488%**. The parity feature materially improves AlternatingChecksum8 relative to the prior GRU-24 result (30.88% mean). However, individual AlternatingChecksum8 seed accuracies are **25.00%, 23.40%, 51.80%, 50.87%, 28.40%, 31.00%**; seed sensitivity remains substantial and the mean only narrowly clears the provisional 35% floor.
- **Per-seed aggregate validation accuracy:** 45.18%, 43.40%, 59.71%, 60.07%, 50.13%, 47.16%. Selected checkpoints used 22,500–30,000 updates; three selected the 30,000-step cap. Convergence is not established.
- **Runtime:** 137.068 seconds for all six training seeds on hosted CI. This is not a local/mobile/ARM/GPU benchmark.
- **Protocol:** logs explicitly state `final_test_accessed=false`. HEART-008 final-test partition was not read. HEART-007 split robustness study in this workflow is still HEART-007 only; it is not evidence of multi-split robustness for the new parity model.
- **README:** updated with the fixed parity feature, 2,574 parameter count, aggregate and task-level metrics, per-seed sensitivity, and next-step requirements (commit `60e1b9c96d41adbc0311a5db70a705e0fd2af79e`).
- **Next:** run a dedicated multi-split HEART-008 robustness study with distinct train/validation split seeds and no final-test access. Keep the candidate provisional; do not promote or freeze final-test protocol until robustness is acceptable.
- **Decision:** HEART-008 remains **NOT ACCEPTED / NOT PROMOTED**. No language/reasoning/code-generation claim, device/GPU qualification, L0 completion, protected-directory changes, production promotion, or `main` edits.


### HEART-008 — multi-split validation robustness study implementation — 2026-12-14

- **Branch:** experiments/heart-007-gru; no main changes.
- **Protocol frozen before results:** three partition seeds [13, 77, 2027] × three initialization seeds [0, 42, 2026] = nine runs. Existing candidate/config retained: 24-unit GRU + fixed timestep parity, LR=0.003, WD=0.01, max 30,000 updates, validation-only checkpoint selection, evaluation every 500 steps, patience 8.
- **Implementation:** added experiments/heart-008/examples/robustness_study.rs; it reads only partition.train and partition.validation, never accesses the final_test field, and reports split/run/per-task validation metrics. It explicitly emits final_test_accessed=false.
- **Test:** added a generator test proving different split seeds produce different train and validation digests.
- **CI:** HEART-008 robustness run is wired into .github/workflows/heart-007.yml, with its own heart008-robustness-results.txt artifact/report file. CI execution is pending at this log entry.
- **README:** records the preregistered matrix and protocol. Split sensitivity here is limited to this synthetic generator and does not establish external-domain or natural-language generalization.
- **Decision:** HEART-008 remains NOT ACCEPTED / NOT PROMOTED pending robustness results. Final-test partition remains unaccessed; no architecture/config tuning based on it, no main edits, and no protected-directory changes.


### HEART-008 — Cross-split overlap diagnostics
- **Status:** Implemented and CI-verified; robustness candidate rejected against the provisional task floor.
- **Branch:** `experiments/heart-007-gru`.
- **Code commit:** `8fe9ab3a8e1d7a55552436c8068dc0836239cd19`.
- **Documentation commit:** `be36e966f8b78ebb2f6305f50d967fa61258eb14`.
- **Change:** The three-split × three-initialization validation-only study now reports pairwise train/train, validation/validation, and cross train/validation overlap keyed by `(task, sequence)`, not sample ID. Added tests for duplicate sequence identity across different IDs and zero overlap for distinct sequences.
- **Interpretation:** Overlap across split seeds is expected because each split resamples from the same finite sequence space. The study measures partition and initialization sensitivity only; it is not evidence of independent external-domain generalization.
- **Safety boundary:** `final_test` remains unaccessed; no main edits, merge, promotion, or protected-directory changes.

- **CI result:** run #72 (`49166238564`, head `be36e966f8b78ebb2f6305f50d967fa61258eb14`) completed successfully. Format, Clippy, HEART-007/HEART-008 tests, generator smoke check, six-seed HEART-008 training, nine-run HEART-008 robustness study, HEART-007 validation sweep/robustness diagnostics, report verification, and artifact upload all passed. Artifact `16697812870` was downloaded and inspected. Duplicate run #71 (`49166206426`) was still in progress at the last poll; run #72 provides a complete verified result.

### HEART-008 — multi-split robustness result and decision — 2026-12-14

- **Branch:** `experiments/heart-007-gru`; no main changes.
- **CI:** Run #72, ID `49166238564`, completed successfully on documentation head `be36e966f8b78ebb2f6305f50d967fa61258eb14`. All workflow steps passed, including the three-split × three-initialization study and artifact verification. Artifact ID `16697812870` was inspected.
- **Frozen protocol:** partition seeds [13, 77, 2027] × initialization seeds [0, 42, 2026] = 9 runs; GRU-24 + fixed timestep parity, 2,574 parameters, LR=0.003, WD=0.01, maximum 30,000 updates; checkpoint selection used validation only.
- **Aggregate:** mean validation CE **0.973122**, mean validation accuracy **47.82%**. Split-level mean CE/accuracy: split 13 = 0.928903 / 48.59%; split 77 = 1.081483 / 43.86%; split 2027 = 0.908979 / 51.01%.
- **Nine-run task means:** ModularSum8 **30.90%**, AlternatingChecksum8 **31.64%**, RollingProductOffset8 **80.90%**. Both ModularSum8 and AlternatingChecksum8 fail the provisional 35% mean task floor. Some split/init combinations are materially stronger (aggregate validation accuracy 57.89% and 60.87%), while most are around 43–47%; initialization sensitivity remains substantial.
- **Cross-split overlap:** unique (task, sequence) pairs shared between split pairs: 13↔77 train/train 783, validation/validation 43, cross train/validation 382; 13↔2027 = 784 / 48 / 364; 77↔2027 = 781 / 39 / 388. These overlaps are expected because the split seeds sample from the same finite sequence domain. The study is a partition/initialization sensitivity analysis, not independent external-domain generalization.
- **Training duration:** 200.642 seconds for nine hosted-CI runs. Not a local/mobile/ARM/GPU benchmark; selected checkpoints used 22,500–30,000 updates, so convergence is not established.
- **Protocol integrity:** artifact explicitly records `final_test_accessed=false`; final-test remains untouched. No tuning against final-test.
- **README:** updated with the numeric robustness results, overlap diagnostics, failed task gates, and next-step sequence (commit `70cccf32e4988361384fe41936914fc43ae002c6`).
- **Decision:** HEART-008 is **NOT ACCEPTED / NOT PROMOTED**. Do not freeze or promote the current candidate. A future candidate needs a new preregistered validation-only experiment and must pass per-task robustness gates before final-test is considered. No main edits, merge, production promotion, protected-directory changes, L0 completion, or device-performance claims.

### HEART-008 — globally disjoint robustness rerun — 2026-12-14

- **Branch:** `experiments/heart-007-gru`; implementation commit `861c990d607ed798be1f161cd9a4b515a9e7a3b0`; no main changes.
- **TDD evidence:** commit `6aa5cd8968399c185e89529bc5e1b29dd489766e` added a failing test for cross-split train/validation uniqueness; CI run #74 failed as expected because the API did not yet exist. First implementation attempt run #75 exposed a real capacity constraint: requiring all three splits' final-test rows to be globally disjoint is impossible for the shortest sequence stratum. The contract was corrected to require global uniqueness only across train/validation rows, while retaining each split's final-test disjointness from its own train/validation. CI run #76 passed.
- **Implementation:** added `generate_disjoint_partitions`, sharing a uniqueness set across train and validation partitions and namespacing sample IDs per split. Each split's final-test partition remains disjoint from its own train/validation but is not part of cross-split uniqueness; the robustness study never reads any final-test rows. Added a unit test asserting global train/validation sequence and ID uniqueness and local final-test separation.
- **CI:** run #76, ID `49167425809`, commit `861c990d607ed798be1f161cd9a4b515a9e7a3b0`, completed successfully. Format, Clippy, HEART-007/HEART-008 tests, generator smoke check, six-seed training, disjoint nine-run robustness study, HEART-007 validation diagnostics, report verification, and artifact upload passed. Artifact ID `16698632540` was inspected.
- **Protocol:** 3 partition seeds [13, 77, 2027] × 3 initialization seeds [0, 42, 2026] = 9 runs. Pairwise overlap is zero for train/train, validation/validation, and cross train/validation directions for all split pairs. The final-test field is not read; report says `final_test_accessed=false`.
- **Results:** overall mean validation CE **0.912615**, accuracy **49.83%**. Split means: 13 = 0.928903 / 48.59%; 77 = 0.913812 / 49.67%; 2027 = 0.895130 / 51.25%. Task means: ModularSum8 **34.30%**, AlternatingChecksum8 **34.67%**, RollingProductOffset8 **80.53%**. The first two remain below the provisional 35% task floor; candidate remains rejected.
- **Important confound:** run seed currently controls both model initialization and minibatch shuffle RNG. Thus observed spread is combined initialization/order sensitivity, not pure initialization sensitivity. Next diagnostic should freeze minibatch order within each split or factor these seed dimensions explicitly.
- **Runtime:** 215.374 seconds for nine hosted-CI runs. Not a local/mobile/ARM/GPU benchmark; selected checkpoints used 18,000–30,000 updates, so convergence is not established.
- **README:** updated with the superseded overlap diagnostic, globally disjoint results, corrected acceptance decision, and remaining seed confound.
- **Decision:** HEART-008 remains **NOT ACCEPTED / NOT PROMOTED**. Do not access final-test, tune on it, or claim language/reasoning/code-generation capability. No L0 completion, protected-directory changes, production promotion, or main edits.

### HEART-008 — factorized initialization and minibatch order — 2026-12-14

- **Implementation:** in `experiments/heart-008/examples/robustness_study.rs`, `train_one` now accepts separate `initialization_seed` and `batch_order_seed`. A split-specific seed fixes the minibatch permutation sequence across all initialization runs within that split. The model constructor receives only the initialization seed. Added a unit test for deterministic split-specific batch ordering.
- **TDD:** CI run #78 (`49168922738`) failed the new test because `batch_order` did not exist (expected RED). The first implementation in run #79 exposed a strict Clippy dead-code warning because the tested helper was not used by training; run #80 uses the tested helper in the training path.
- **CI:** run #80, ID `49169122403`, commit `b259ff68758abac9a4f8ead8718aac87d1f8ce9c`, completed successfully. Format, Clippy, HEART-007/HEART-008 tests, generator smoke check, six-seed training, factorized nine-run robustness, HEART-007 validation diagnostics, result verification, and artifact upload passed. Artifact ID `16699328020` was inspected.
- **Protocol:** globally disjoint train/validation splits [13, 77, 2027] × initialization seeds [0, 42, 2026] = 9 runs. Each split uses one fixed minibatch-order stream shared across its three initialization seeds. Cross-split train/train, validation/validation, and train/validation overlaps remain zero. Final-test remains unread.
- **Results:** overall mean validation CE **0.756878**, accuracy **56.42%**. Split mean CE/accuracy: split 13 = 0.778484 / 56.41%; split 77 = 0.865395 / 53.36%; split 2027 = 0.626755 / 59.49%. Nine-run task means: ModularSum8 **45.85%**, AlternatingChecksum8 **43.97%**, RollingProductOffset8 **79.44%**. Aggregate per-task means clear the provisional 35% floor.
- **Seed sensitivity:** individual task/run values still fall below 35%: ModularSum8 range 32.13–52.53%; AlternatingChecksum8 range 29.00–52.20%. Because batch order is fixed per split, differences within a split are attributable to initialization under this protocol. Three initialization seeds are insufficient to establish robust stability.
- **Runtime:** 258.423 seconds hosted CI for nine runs; not local/mobile/ARM/GPU. Selected checkpoints were 27,000–30,000 updates; convergence not established.
- **README:** updated with per-split results, per-task matrix, seed sensitivity, protocol separation, and current decision.
- **Decision:** candidate clears the aggregate mean floor but remains **NOT ACCEPTED / NOT PROMOTED** pending a larger pre-registered initialization sample and explicit stability gates. Do not access final-test. No L0 completion, protected-directory changes, production promotion, or main edits.

### HEART-008 — six initialization seeds × three globally disjoint splits — 2026-12-14

- **Protocol preregistration:** README commit `11f1974d523ad7a9db00ca7617da12a5fb498b25` froze six initialization seeds [0, 1, 7, 42, 2026, u64::MAX], three globally disjoint partition seeds [13, 77, 2027], fixed split-specific minibatch order, validation-only checkpoint selection, and three acceptance gates: (1) each overall task mean ≥35%; (2) each split/task mean ≥35%; (3) each initialization/task mean across splits ≥35%. All gates required.
- **TDD:** CI run #82 (`49170168315`) failed the new six-distinct-seed test as expected; implementation then expanded `INIT_SEEDS` from 3 to 6.
- **CI:** run #83, ID `49170243345`, commit `b58e90bff036a026f1e5dc6d6cddb5ff2a2dc0e9`, completed successfully. Format, Clippy, HEART-007/HEART-008 tests, generator smoke check, six-seed training, 18-run robustness study, HEART-007 validation diagnostics, result verification, and artifact upload passed. Artifact ID `16700261555` was inspected.
- **Protocol integrity:** 18 runs = 3 globally disjoint train/validation splits × 6 initialization seeds. Batch order is held fixed within each split across all six initialization runs. All pairwise cross-split train/train, validation/validation, and train/validation sequence overlaps are zero. Report records `final_test_accessed=false`; final-test not read.
- **Aggregate:** mean validation CE **0.835996**, accuracy **53.67%**. Overall task means: ModularSum8 **41.79%**, AlternatingChecksum8 **40.03%**, RollingProductOffset8 **79.19%**.
- **Split task means:** split 13 = 37.10% / 35.91% / 80.41%; split 77 = 37.64% / **33.93%** / 81.54%; split 2027 = 50.62% / 50.26% / 75.61%, for ModularSum8 / AlternatingChecksum8 / RollingProductOffset8 respectively.
- **Initialization task means across splits:** seed 0 = 50.65% / 51.38% / 79.62%; seed 1 = 35.60% / 35.85% / 80.56%; seed 7 = 42.13% / 36.02% / 78.84%; seed 42 = 45.60% / 42.89% / 76.95%; seed 2026 = 41.31% / 37.65% / 81.76%; u64::MAX = 35.42% / 36.42% / 77.40%.
- **Gate assessment:** overall per-task means pass; initialization-mean gate passes narrowly; split/task gate **fails** because split 77 AlternatingChecksum8 is 33.93%. All gates were required, so HEART-008 remains **NOT ACCEPTED / NOT PROMOTED**. Do not lower threshold post hoc.
- **Runtime:** 414.793 seconds hosted CI for 18 robustness runs. Not local/mobile/ARM/GPU. Selected checkpoints mostly 28,000–30,000 updates; convergence not established.
- **README:** updated with all aggregate, split-level, and initialization-level metrics and failed gate.
- **Next:** no final-test access. Any next candidate must use a new validation-only protocol and preregister thresholds before metrics are examined. No L0 completion, protected-directory changes, production promotion, or main edits.


### Runtime integration architecture audit — 2026-12-14

- **Scope:** read-only audit of `crates/sakura-core/src/lib.rs`, `task.rs`, `scheduler.rs`, `executor.rs`, `event_store.rs`, `process_worker.rs`, and `learning.rs` on `experiments/heart-007-gru` at `40a849e97f595fa0fda9fb210c29b549097396fa`. No runtime behavior changed.
- **Policy gap confirmed:** `PolicyDecision` and `DecisionOutcome` are data contracts in `lib.rs`; there is no policy evaluator. `WorkerExecutor::execute_ready` accepts a scheduler and event sink, but no policy input/evaluator. Tool-level `execute_tool` checks `ToolContext` permissions only; this does not authorize task scheduling or bind worker execution to a policy decision.
- **Event persistence gap confirmed:** `WorkerExecutor` emits to `EventSink`; `InMemoryEventSink` implements it. `FileEventStore` has durable append/recovery methods but does not implement `EventSink`. Therefore the executor's lifecycle stream is not automatically persisted by the current composition. Also, `EventSink::emit` is infallible while durable append is fallible; the adapter contract must explicitly define persistence failure behavior rather than silently discarding it.
- **Agent/Worker boundary confirmed:** `Agent` only exposes descriptor/capability matching; execution is performed by `Worker`. This is not inherently wrong, but the routing/orchestration contract between Agent and Worker is absent and should not be papered over by merging the abstractions.
- **Scheduler lifecycle:** scheduler owns task state and dispatch leases; executor synchronously executes the ready batch and marks completion/failure. Policy and durable audit are not first-class preconditions/postconditions of this path.
- **Learning boundary:** `TrajectoryCandidate` is metadata-only and `PublishedTrajectory` requires trusted provenance construction. Preserve this fail-closed boundary: any future event-to-learning adapter must consume only trusted published trajectories, never raw runtime events or arbitrary event-store records. Protected learning/publication files were read only and were not modified.
- **Integration order recommended:** (1) define a fail-closed policy evaluation contract and make it mandatory before dispatch; (2) define a fallible durable event-sink contract or explicit adapter with tested failure semantics; (3) add an orchestration adapter that maps agent capability selection to worker requests without conflating Agent and Worker; (4) only then specify the trusted trajectory projection into learning. Keep adapters outside protected files until separately authorized.
- **No changes:** no edits to `main`, no branch merge/PR, no changes to `authority_store`, `publication`, `dataset_quality`, or `dataset_import`; L0 remains open. HEART-008 final-test remains untouched.


### HEART-008 validation diagnostics and final CI #88 — 2026-12-14

- **CI:** HEART-007 workflow run #88, ID `49171943868`, completed successfully. The HEART-008 multi-split study, four-config six-seed HEART-007 validation-only sweep, 30-run HEART-007 multi-split study, result-file verification, and artifact upload all passed. Artifact `16699619938` was downloaded and inspected. No final-test partition was accessed.
- **HEART-008 18-run aggregate (artifact-confirmed):** validation CE `0.835996`, accuracy `53.67%`; ModularSum8 `41.79%`, AlternatingChecksum8 `40.03%`, RollingProductOffset8 `79.19%`. Split 77 AlternatingChecksum8 remains `33.93%`, so the preregistered split/task gate fails. Candidate remains **NOT ACCEPTED / NOT PROMOTED**; thresholds were not changed.
- **Task-by-length diagnostics:** averaged across the 18 validation runs, ModularSum8 accuracy for lengths 3–8 = `44.44, 42.04, 41.00, 42.64, 41.69, 38.89%`; AlternatingChecksum8 = `43.64, 40.51, 40.47, 38.40, 38.87, 38.31%`; RollingProductOffset8 = `74.16, 81.62, 77.53, 82.69, 76.02, 83.11%`. These are diagnostics, not acceptance gates. Hosted CI robustness runtime `416.342s`; not a device benchmark.
- **HEART-007 multi-split artifact:** 30 runs, mean validation CE `1.42683211`, accuracy `36.6667%`; same finite synthetic corpus, partition-sensitivity only, not independent generalization. Held-out access false.

### Mandatory Policy Gate — implementation and verification — 2026-12-14

- **Contract:** introduced public `PolicyEvaluator::evaluate(&WorkerRequest) -> PolicyDecision`. `WorkerExecutor::execute_ready` now requires an evaluator argument; there is no policy-free executor entry point. Updated HEART trainer and executor tests to supply an explicit allow policy.
- **Runtime behavior:** each worker request is evaluated before worker lookup/invocation. The decision version/outcome/reason/constraints are emitted as a `PolicyEvaluated` event. Deny fails the task without invoking the worker; NeedsConfirmation pauses the task and releases the active slot. Invalid/empty policy version or malformed empty constraints fail closed. Non-empty `AllowWithConstraints` fails closed with `policy.constraints_unsupported` until the runtime can carry and enforce constraints.
- **Durable event format:** added `policy_evaluated` and `task_awaiting_confirmation` event kinds to FileEventStore encoding/decoding, with round-trip coverage.
- **Tests:** denied path verifies zero worker invocations and zero consumed steps; confirmation path verifies AwaitingConfirmation and released active slot; constrained allow verifies fail-closed behavior; HEART trainer path and ordered event sequence updated.
- **CI:** enabled the core Rust CI workflow on `experiments/heart-007-gru`. Run `49173327282` passed Format, Clippy, and all workspace tests on commit `ec7d6787b9c4326f77e0a4b7fb7b458a34490146`. The later README/architecture/worklog edits are documentation-only. No production promotion, no main edits, and no protected learning-directory modifications.
- **Known limitation:** policy evaluation currently occurs after the scheduler leases a task (but before any worker is selected or invoked). Constrained allow decisions are intentionally not executed until constraint propagation/enforcement exists. EventSink is still infallible and FileEventStore is not yet an EventSink adapter; that remains the next integration gap.


### Fallible durable EventSink integration — 2026-12-14

- **Contract:** changed `EventSink` to expose `next_sequence() -> Result<u64, EventSinkError>` and fallible `emit`. Sequence allocation belongs to the sink, so a newly constructed executor can continue a durable log's sequence after reopen.
- **Durable adapter:** `FileEventStore` now implements `EventSink`; append/recovery sequence validation remains authoritative. `InMemoryEventSink` implements the same fallible sequencing contract.
- **Executor semantics:** policy-evaluation and worker-start events must persist before worker invocation. If either pre-execution event cannot be persisted, the task is failed and the worker is not invoked. If completion persistence fails after worker execution, the task remains Completed and the executor returns `executor.event_sink_failed_after_execution` with an explicit do-not-retry warning; it does not misclassify completed side effects as failed. Worker-failure audit failures are separately surfaced.
- **Coverage:** FileEventStore EventSink round-trip and sequence continuation after reopen; executor integration across two executor/store lifetimes; sink failure before execution blocks worker invocation; completion-audit failure leaves task Completed; prior policy deny/confirmation/constrained-policy tests remain.
- **CI:** core Rust CI run `49174142860` passed Format, Clippy, and all workspace tests on commit `dfc8b62bca9f0230a70f1d64b760f70a3da2b9e2`.

### ProcessWorker exit-status classification fix — 2026-12-14

- A full-suite CI run exposed a race in `subprocess_worker_maps_nonzero_exit_to_typed_failure`: a child that exits immediately can close stdin before the writer finishes, causing `stdin_failed` to mask the more informative nonzero exit status.
- Reordered result classification so a non-success child exit is reported as `worker_process.nonzero_exit` before a broken-pipe write result is considered. Successful child exits still surface stdin write failures.
- The existing regression test passed in core CI run `49174142860`. This was a real adjacent runtime bug discovered during full-suite verification, not a policy/event-sink side effect.
- No changes to `main`, no merges/PRs, no protected learning-directory edits, and L0 remains incomplete.


### CapabilityPolicy — deterministic default-deny evaluator — 2026-12-14

- **Implementation:** added `CapabilityPolicy` implementing `PolicyEvaluator`. Configuration is immutable and versioned, with three disjoint exact/case-sensitive capability sets: allow, require-confirmation, and deny. Unknown capabilities are denied with `missing_authorization`; explicit denies use `security_constraint`; confirmation rules return `needs_confirmation`; allowed capabilities use the precise `capability_allowed` reason (not `authorized_and_feasible`, because resource feasibility is not evaluated here).
- **Configuration validation:** empty policy version/capability, duplicate entries, and cross-list conflicts are rejected with stable error codes. No wildcard/prefix matching. No implicit default allow.
- **Scope limitation:** this is a capability-level gate only. It does not inspect request content, determine legal status, establish identity/consent, evaluate path-level scopes, or replace per-Tool permission checks. Richer context and specialist evaluators remain future work; the host must explicitly select the active policy.
- **Tests:** exact allow, unknown default-deny, explicit deny, confirmation, case sensitivity, invalid/duplicate/conflicting configuration, and end-to-end scheduler→policy→worker behavior. The integration test proves denied and confirmation tasks never invoke the worker while an allowed capability does.
- **CI:** core Rust CI run `49174852554` passed Format, Clippy, and all workspace tests on commit `f3dc688eda1996fd54f591deff6c9517e2b8035e`. Subsequent change `41d27bf8122b6868551ccf44a5d03f2438a1c57a` updates roadmap documentation only.
- **Current policy integration status:** mandatory evaluator + concrete default-deny capability evaluator + fallible durable event sink are now connected in the synchronous WorkerExecutor path. Agent orchestration and trusted event-to-learning projection remain separate open integrations.


### Capability policy end-to-end verification — 2026-12-14

- Added a real scheduler→CapabilityPolicy→WorkerExecutor integration test with concurrency fixed at one: explicit deny transitions directly to Failed, confirmation transitions to AwaitingConfirmation, and only the allowlisted capability invokes the worker. Invocation count is exactly one.
- Added stable `capability_allowed` reason code. This avoids claiming `authorized_and_feasible` when the initial capability policy has not evaluated resource feasibility.
- CI run `49174852554` passed Format, Clippy, and all workspace tests on commit `f3dc688eda1996fd54f591deff6c9517e2b8035e`. Roadmap documentation update followed in commit `41d27bf8122b6868551ccf44a5d03f2438a1c57a`.


### ProcessWorker remote-error response race — 2026-12-14

- **Reproduction:** core CI run `49175027977` passed formatting and Clippy but failed `subprocess_worker_maps_remote_error_records_to_typed_failure`: the child emitted a valid `SAKURA/1 ERR` response and exited before the stdin writer completed; the executor surfaced `worker_process.stdin_failed` instead of the typed `worker_process.remote_failure`.
- **Fix:** decode and classify the child's completed protocol response before considering a broken-pipe stdin write result. A valid remote error is now preserved; if the response is successful, a genuine stdin write failure is still surfaced.
- **Verification status:** code fix committed as `f0193a09a66f06cd006f8ddd85f4e4873ef1d96e`. CI for this commit is pending; do not treat the fix as verified until the focused and full workspace tests pass.
- No changes to `main`, no merges/PRs, no protected learning-directory edits; L0 remains incomplete.


### ProcessWorker race verification and policy-before-lease integration — 2026-12-14

- **ProcessWorker:** CI run `49189558112` passed Format, Clippy, and the full workspace test suite after the remote-error response ordering fix. The valid `SAKURA/1 ERR` response is now classified before a broken-pipe stdin write result; successful protocol responses still surface actual stdin write failures.
- **TDD RED:** added `execute_ready_preflights_fifo_policy_before_leasing_tasks`. The test failed on the old behavior because only one result was returned (the denied task had already been leased and the later FIFO entries were not preflighted). The behavioral failure was observed in CI run `49189737345` after Format and Clippy passed.
- **Implementation:** Scheduler now exposes FIFO queued IDs and available slots, plus queued-only failure and confirmation transitions. TaskRecord permits Queued → AwaitingConfirmation. WorkerExecutor evaluates policy, validates the decision, and checks exact worker availability before dispatch. Denied/confirmation/invalid/unsupported/missing-worker requests are removed while still queued; only approved requests fill free slots. Policy events persist before leasing. A failed policy-event write fails the queued task closed without invoking a worker.
- **Compatibility:** updated the existing capability-policy integration test to assert the new single-call FIFO preflight batch. It still verifies deny, confirmation, allow, and exactly one worker invocation.
- **Verification:** CI run `49190071183` passed Format, Clippy, and all workspace tests on code commit `e252fe693491c63a44ca5e9b3250d3385ae33524`. Earlier intermediate runs exposed and fixed test formatting and the TaskStatus match-arm comma; no test was disabled or skipped.
- **Documentation:** `docs/POLICY_AND_AUTONOMY.md` and `docs/ARCHITECTURE.md` now describe policy-before-lease ordering, FIFO capacity behavior, and fail-closed persistence semantics. Documentation commits are `a67625f60b44d008a6fe30517033284f1a0068cf` and `8d2a8d795c3c6c0a1f02614bb0374b32cb7f25fd`.
- **Current status:** code and documentation are CI-verified. Final verification run `49190228636` passed Format, Clippy, and all workspace tests on branch head `8255ad8b658879c7e11b68337a9301f08a3ed3c0`. No changes to `main`, no merges/PRs, no protected learning-directory edits; L0 remains incomplete. HEART-008 remains not accepted/not promoted, and its final-test partition remains untouched.


### SAKURA-AGENT-ORCHESTRATION-001 — Bounded AgentPlan and atomic scheduler submission — 2026-12-14

- **Branch:** `experiments/heart-007-gru`; no main changes, merge, or PR.
- **TDD RED:** added `crates/sakura-core/tests/agent_orchestration.rs` first. The first run exposed formatting drift; after formatting, CI run `49191619180` confirmed the intended compile-time RED: `AgentExecutor`, `AgentPlan`, and `AgentStep` did not exist and `Agent::plan` was not yet part of the contract.
- **Contracts:** `Agent::plan(&AgentTask) -> AgentPlan`; versioned plan identity; bounded `AgentStep` entries with unique task IDs, nonzero step budgets, and `WorkerRequest`; maximum 32 steps per plan.
- **Orchestration:** `AgentExecutor::plan_and_submit` verifies task capability acceptance and exact agent ID/version match, validates plan bounds/IDs, builds all TaskRecords, then calls `Scheduler::submit_work_batch`.
- **Atomicity:** batch submission validates queue capacity, duplicate IDs (against existing scheduler tasks and within the batch), and each task's Created→Queued transition in a staged collection before mutating queue/task/request state. Rejected batches leave scheduler state unchanged.
- **Policy boundary:** Agent planning does not authorize work. Every submitted WorkerRequest still goes through the regular policy preflight, event persistence, and exact worker-capability match. The integration test proves one allowed step executes while a second denied step fails without worker invocation.
- **Tests:** complete-plan FIFO submission and payload preservation; insufficient queue capacity leaves zero plan tasks registered; duplicate plan IDs rejected without partial mutation; per-step policy gating. Existing CodingAgent contract fixture now supplies a minimal deterministic plan.
- **Verification:** CI run `49191841991` passed Format, Clippy, and all workspace tests on code commit `ddbd537ee465b5d0ee4762cfea3e392d333c5aef`.
- **Documentation:** `docs/ARCHITECTURE.md`, `docs/ROADMAP.md`, and `README.md` updated in commits `f8505dde2d31069405e16471cbab7f32768efaaa`, `ae88d8fbf4d78ad6ec31abe859e7c6712da5ba56`, and `bf9a3301950f741308fee0c9feea075876122b9d`. The documentation commits and worklog all passed Format, Clippy, and workspace tests; final worklog-head verification is CI run `49191980914`.
- **Known limitation:** AgentPlan is currently a bounded FIFO batch, not a dependency graph. It does not declare predecessor relationships, bind prior outputs into later inputs, branch, retry, or coordinate parallel execution. Do not describe it as a complete multi-stage autonomous workflow engine.
- **Project boundaries:** L0 remains incomplete; protected learning paths untouched; HEART-008 remains not accepted/not promoted and final-test untouched.


### SAKURA-AGENT-ORCHESTRATION-002 — Dependency-aware AgentPlan runtime — 2026-12-14

- **Branch/scope:** `experiments/heart-007-gru` only. No `main` changes, merge, PR, branch reset, or protected learning-path edits.
- **Contract:** Added `AgentDependency` and `AgentPlanGraph`; legacy agents remain compatible through the default `plan_graph` implementation, which treats steps as independent.
- **Graph validation:** AgentExecutor rejects missing step references, self-dependencies, duplicate edges, and cycles before scheduler mutation. The graph is validated using a bounded Kahn topological pass over the existing maximum-32-step plan.
- **Scheduler:** Dependency edges are stored with the submitted batch. Dispatch scans the FIFO queue and leases only tasks whose prerequisites are Completed; blocked tasks do not prevent independent ready tasks from dispatching. Failed/Cancelled prerequisites propagate failure transitively to dependent queued tasks.
- **Policy/audit:** WorkerExecutor policy-preflights only dependency-ready queued tasks. Newly blocked dependents are failed and emit TaskFailed events; a dependent is never sent to a worker before its prerequisites complete.
- **Tests:** Added `agent_dependency_graph.rs`: valid DAG; missing reference; self-edge; duplicate edge; cycle; dependent dispatch waits for prerequisite completion; failed prerequisite blocks dependent; transitive failure propagation; independent step continues.
- **TDD/CI diagnostics:** Tests-only commit `76d6ee06d0a47d775f4e5036a6e9f7d17464cad6` failed at the intended compile-time RED because graph types were absent. Subsequent CI runs caught formatting drift and an MSRV violation (`Option::is_none_or` is newer than the repository's Rust 1.75 MSRV); the code was corrected to `map_or`. Run `49192956145` passed Format and Clippy but exposed an incorrect test expectation: independent `step-c` correctly dispatched alongside `step-a`. The assertion was corrected to preserve that concurrency behavior.
- **Code commits:** graph contract/validation `4fcd34c8e4a7c8845be098bae4ae7c2f2e39f6b4`; scheduler gating `54b7e796fd8e022adfee54f0ad2d325072762bca`; dependency handoff `89f73adeba4ebc6c0350eddb66efa446ce2c0913`; executor preflight `a0e5844b0a4838b4aad8dd08426071e895165d5f`; transitive failure propagation `5268f3e623c52bc11540479d97f5a1cbf84ba4b3`; MSRV fix `4275bebf6b94f50f8459358638839367f0c9ebcc`; test correction `ec96b190a0a4af4be393994d84fd87bd108eb5c7` / formatting follow-up `3a05d6331e81ce0afb030aabb02813fe05b21e31`.
- **Documentation:** Architecture `e2a2f023901df3536f3d8164a125ee484c46d98b`, roadmap `ff78a15966df71b14e8642ee57f77fa2bf76a895`, README `a1f844b8966971005b2e0ba243732f6fb3363237`. Final verification run `49193298383` passed Format, Clippy, and all workspace tests on branch head `8c7d70a312209d2b6ec3d39acbf561ad763697b2`.
- **Known limitations:** This milestone does not bind prior worker outputs into later inputs. Typed bounded output references, conditional branches, retry/idempotency and recovery semantics, durable plan persistence/replay, and parallel execution remain open. No model capability or mobile performance claim is implied.
- **Learning boundaries:** L0 remains incomplete. HEART-008 remains not accepted/not promoted; its final-test partition remains untouched.

### SAKURA-CORE-MODEL-001 — Backend-neutral inference boundary
- **Status:** Implemented; CI verification pending/unavailable at the time of this log update.
- **Branch:** `experiments/heart-007-gru`.
- **Files added:** `crates/sakura-core/src/model_backend.rs`, `crates/sakura-core/tests/model_backend_contract.rs`.
- **Files updated:** `crates/sakura-core/src/lib.rs`, `docs/ARCHITECTURE.md`, `docs/ROADMAP.md`.
- **Contract:** Added `ModelBackend`, `ModelDescriptor`, `ModelRunner`, `ModelOutput`, and stable `ModelError` identifiers. The runner validates backend metadata, non-empty token input, maximum context length, vocabulary bounds, output width, and finite logits; it returns raw logits plus deterministic argmax token ID.
- **TDD:** The integration test file was committed first (RED expected because the public API did not exist), followed by the implementation and public exports.
- **Boundary:** This is a token-ID-to-next-token-logits inference contract. Tokenizer, decoding/sampling, training, checkpoint management, device placement, and model-worker registration remain separate. Existing `HeartTrainer` is not adapted; HEART-008 remains unaccepted and is not promoted.
- **CI:** Workflow configuration includes push on `experiments/heart-007-gru`, but GitHub returned no workflow runs and no combined status for the final code commit `0d1bbacb0c58d75df1474bbff943b0b4d5c2a2d8` when queried. Do not mark the change CI-verified until a run is observed.
- **Latest branch commit at this update:** `0d1bbacb0c58d75df1474bbff943b0b4d5c2a2d8`.
- **Next:** Verify CI, then define the tokenizer/model vocabulary handshake and an explicit runtime adapter without coupling Core to any research architecture.


### HEART-008 extended training-budget diagnostic — preregistered and implemented — 2026-12-14

- **Branch:** `experiments/heart-007-gru`; no main changes, merge, PR, promotion, or final-test access.
- **Files added:** `experiments/heart-008/TRAINING_BUDGET_STUDY.md`, `experiments/heart-008/examples/training_budget_study.rs`, `.github/workflows/heart-008-training-budget.yml`.
- **Files updated:** `experiments/heart-008/README.md`.
- **Protocol:** fixed HEART-008 GRU-24 + parity, generator `heart008-v1`, globally disjoint split seeds [13, 77, 2027], six initialization seeds [0, 1, 7, 42, 2026, u64::MAX], same split-specific minibatch order, LR 0.003, WD 0.01; compare best validation checkpoint through 30,000 updates with best through 45,000 updates. No early stopping in this diagnostic. Final-test is not read.
- **Purpose:** determine whether the split-77 AlternatingChecksum8 failure (33.93% vs the existing 35% gate) is partly due to the prior 30,000-update cap. This is diagnostic only and cannot promote HEART-008 or change acceptance thresholds.
- **TDD/verification:** example includes tests for budget ordering, finite/improving checkpoint selection, and the 18-run seed matrix. The dedicated GitHub Actions workflow runs rustfmt, Clippy, all-target tests, and the release diagnostic with an artifact. No local Rust toolchain is available in this environment. GitHub workflow-run lookup for the latest workflow commit returned no runs; therefore formatting, compilation, tests, and the training diagnostic are **PENDING / NOT VERIFIED**. Do not mark this work complete until CI and the artifact are inspected.
- **Commits:** protocol `f88883b34e4446fc36e0fccdf9571c9dfa9a619f`; experiment `9b7ca4a7974da47d6bf7132752b2bccffce99825`; workflow `ac1fe067eaef1b77dc5f91c7535f631870e3165c`; workflow lint step `97abc29bc08dd8cc57dea6deb37528f5df15647e`; README update follows.
- **Next action:** obtain a workflow run for the latest branch commit, fix any format/lint/test issues, then inspect the uploaded report and evaluate all existing per-task split/initialization gates. Keep HEART-008 **NOT ACCEPTED / NOT PROMOTED** and final-test untouched.


### HEART-008 training-budget diagnostic — aggregate reporting refinement — 2026-12-14

- **Branch:** `experiments/heart-007-gru`; no main edits, merge, PR, promotion, or final-test access.
- **Updated:** `experiments/heart-008/examples/training_budget_study.rs` now emits task means grouped by split (six initialization runs) and by initialization seed (three data splits), separately for the 30k and 45k checkpoint selections. Added unit tests for arithmetic aggregation and seed-index mapping.
- **Protocol sync:** `TRAINING_BUDGET_STUDY.md` now names the summary record types emitted by the executable.
- **Latest implementation commit:** `bc9a90e45ef20430447aab2c32f9014cd4281217`; protocol sync commit follows.
- **Verification:** GitHub fetch-back confirms the source and protocol are persisted. This environment has no `cargo` or `rustfmt`; GitHub Actions run lookup for the implementation commit returned no workflow runs and commit status returned no checks. Therefore formatting, compilation, tests, and the 18-run experiment remain **PENDING / NOT VERIFIED**. Do not claim CI success or interpret model metrics until the workflow artifact exists.
- **Next:** obtain CI execution for the branch workflow, fix any compiler/lint/test errors, inspect the complete artifact, and preserve HEART-008 **NOT ACCEPTED / NOT PROMOTED** unless every preregistered gate passes. Final-test stays untouched.


- **Follow-up test commit:** `3d06ee88a6a809ead85cfb8a1cf43446a64d3c69` adds a unit test proving that a split's minibatch order is reproducible and that different split seeds produce different orders. Fetch-back is pending; executable verification remains blocked on CI availability.


### HEART-009 — Persian/English reversible tokenizer specification — 2026-12-14

- **Status:** Design frozen; implementation not started.
- **Branch:** experiments/heart-007-gru. No main edits, PR, merge, or promotion.
- **File added:** experiments/heart-009/README.md.
- **Design:** pure-Rust byte-level BPE with all 256 byte IDs reserved, deterministic merge ranking and tie-breaking, no implicit Unicode normalization, exact preservation of ZWNJ/ZWJ and Arabic/Persian code-point distinctions, UTF-8-validated decoding, and deterministic versioned serialization.
- **Acceptance tests specified:** byte fallback, multilingual exact round-trip, deterministic training under corpus-order permutation, tie-break stability, vocabulary/config bounds, serialization round-trip and corruption rejection, invalid token handling, and long-input safety.
- **Scope boundary:** this tokenizer does not establish language understanding. HEART-008 remains NOT ACCEPTED / NOT PROMOTED; its final-test partition remains untouched. The extended 45k training-budget diagnostic is a separate validation-only diagnostic and remains pending CI/artifact inspection.
- **Verification:** GitHub accepted the specification commit e6e1f103cfe5d83fb9bfac008a8a6dcc2bb95f7a. This is documentation persistence only; no Rust code, tests, formatting, Clippy, or build verification has occurred.
- **Next:** add the isolated HEART-009 crate and write tests before implementation (TDD); wire a dedicated workflow and inspect its run.


### HEART-009 — tokenizer contract tests and isolated CI scaffold — 2026-12-14

- **Status:** TDD RED stage prepared; implementation intentionally absent.
- **Files added:** experiments/heart-009/Cargo.toml; experiments/heart-009/tests/tokenizer_contract.rs; .github/workflows/heart-009-tokenizer.yml.
- **Tests specify:** exact Persian/English/Unicode round-trip (including ZWNJ/ZWJ, combining marks, emoji, Arabic/Persian letter distinctions, CRLF and tabs), deterministic training under corpus-order permutation, vocabulary bounds, invalid configuration, deterministic serialization/load, malformed model rejection, unknown IDs/invalid UTF-8 rejection, and long-input safety.
- **CI:** isolated workflow checks rustfmt, Clippy with warnings denied, and all crate targets. Workflow-run lookup for commit 5a9f992ba64c949f621570c115bc5d1d169413c7 returned no run. The test crate has no implementation yet, so it is expected to fail to compile until the GREEN stage; no passing test or build is claimed.
- **Commits:** design e6e1f103cfe5d83fb9bfac008a8a6dcc2bb95f7a; worklog/spec sync a58f38e5519ab760d426db8c0f78524ef369b1cc; crate scaffold 58b240c3de931ae5e862991f3c96fee13cbe9ae0; contract tests 20430a516fd345cfa9ceb317781d949abe8a7d6a; workflow 5a9f992ba64c949f621570c115bc5d1d169413c7.
- **Next:** implement the smallest byte-fallback encode/decode core, then deterministic merge training and serialization; run CI and fetch back the evidence before claiming completion.


### HEART-009 — byte-level BPE implementation — 2026-12-14

- **Status:** Initial implementation committed; executable verification pending.
- **File added:** experiments/heart-009/src/lib.rs.
- **Implementation:** dependency-free byte-level BPE; fixed 256-byte base vocabulary; deterministic frequency selection with lexicographically stable ties; rank-ordered left-to-right encoding; exact UTF-8 decode validation; versioned binary serialization; loader validation for header/version/length/future references/duplicate merges; token-size and aggregate-vocabulary memory bounds.
- **Tests:** contract tests now explicitly cover equal-frequency tie-breaking, unsupported format version, truncated payload, future-token references, duplicate merges, invalid UTF-8, unknown IDs, multilingual round-trip, corpus-order determinism, and 20,000-repeat long input.
- **Commits:** implementation a0e33fedec9f91f08d8d754da49cd3ac5bf53db3; tie-break test 65a43743048392f5b08f9dcb1af3fd60f13afadc; aggregate memory bound 7b31d9dbe80d9f891cdf05bbfc0a0a877e122e2b; malformed-payload tests 5da89c6216c6acf73d0f1c3aeef0075f24fdbafe.
- **Verification:** Source and tests were fetched back from GitHub. No local cargo/rustc/rustfmt is installed. GitHub workflow-run lookup for the latest test commit returned no runs. Therefore compilation, rustfmt, Clippy, and test results are **NOT VERIFIED**; do not mark HEART-009 complete.
- **Next:** obtain CI execution or another Rust toolchain, fix any compile/format/lint/test failures, then add stronger tests for tokenizer merge correctness and serialized-model bounds.

### HEART-008 status clarification — 2026-12-14

- The six-initialization × three-split (18-run) **30,000-update robustness study** completed in CI run #83 and failed one predeclared split/task gate: split 77 AlternatingChecksum8 = 33.93% (<35%). HEART-008 remains NOT ACCEPTED / NOT PROMOTED; final-test untouched.
- The separate **45,000-update training-budget diagnostic** is only preregistered/implemented in this branch's worklog and remains pending a workflow run plus artifact inspection. Do not conflate the completed 18-run robustness study with the unverified extended-budget diagnostic.


### HEART-009 — first green tokenizer CI and expanded contract coverage — 2026-12-14

- **Branch:** experiments/heart-007-gru. No main edits, PR, merge, or promotion.
- **Implementation:** dependency-free byte-level BPE, 256-byte fallback alphabet, deterministic merge ranking/tie-breaking, rank-ordered encoding, exact UTF-8 decode, versioned binary persistence, validated loader, and explicit token/vocabulary memory caps.
- **Additional tests:** added explicit merge-rank behavior and empty-corpus / maximum-vocabulary rejection. The contract suite now has 10 integration tests.
- **Verified CI:** dedicated HEART-009 Tokenizer CI run #11, run ID 49197520573, commit a7e619057eae51b4c539527fa0354627460b6c2f — rustfmt PASS, Clippy with -D warnings PASS, cargo test --all-targets PASS; 10 passed, 0 failed.
- **CI fixes made:** corrected Rust formatting in tokenizer and the adjacent core API files; fixed a malformed line-break edit in model_backend_contract.rs; replaced chunks_exact(8) with as_chunks::<8>() to satisfy Clippy 1.100.
- **Scope:** tokenizer is now green in its isolated crate. It is not yet integrated with a language model, and does not imply natural-language understanding. HEART-008 remains NOT ACCEPTED / NOT PROMOTED; final-test untouched.
- **Root CI:** Rust CI run #835 (run ID 49197520563), commit a7e619057eae51b4c539527fa0354627460b6c2f — rustfmt PASS, Clippy PASS, full root test suite PASS. This validates the repository state containing the tokenizer changes and adjacent formatting corrections.
- **Next:** inspect root Rust CI; then strengthen loader validation and benchmark tokenizer training/encode/decode costs on representative Persian/English corpora before connecting it to the model backend.


### HEART-009 — release microbenchmark harness — 2026-12-14

- **Status:** Benchmark harness added; CI execution pending.
- **File added:** experiments/heart-009/examples/tokenizer_bench.rs.
- **Workflow updated:** .github/workflows/heart-009-tokenizer.yml now runs the microbenchmark in release mode after formatting, Clippy, and tests.
- **Workload:** fixed Persian/English mixed-script fixture with ZWNJ, punctuation, Arabic/Persian letter variants, and emoji; reports vocabulary size, input bytes, encoded token count, training time, aggregate encode/decode time, and MiB/s. It checks exact round-trip before reporting.
- **Methodology:** diagnostic only; no timing threshold or natural-language quality claim. Results depend on GitHub runner hardware and are not mobile-device performance estimates.
- **Next:** inspect CI benchmark output, then add explicit corpus/input size limits and a benchmark on larger synthetic text to identify training complexity before model integration.


### HEART-009 — hybrid BPE encoder optimization and benchmark comparison — 2026-12-14

- **Status:** Hybrid encoder implemented; isolated CI and root Rust CI green.
- **Implementation:** vocabularies with at most 128 merges use in-place rank-ordered scans (avoids heap overhead and repeated allocations); larger vocabularies use a binary min-heap ordered by merge rank and original byte position, with linked-node adjacency updates. A precomputed pair-to-rank lookup is built on training/load and is not serialized.
- **Correctness:** Added an 8 KiB deterministic synthetic corpus that trains beyond 384 vocabulary entries and compares priority-queue token IDs against an independent rank-order reference encoder over ASCII, Persian, English, repeated/overlapping patterns, and the generated corpus.
- **Verified CI:** HEART-009 run #29 (run ID 49198381411), commit d8ef76fe603d6dcac07776860d0e7582907d7bd0 — rustfmt PASS, Clippy PASS, all tokenizer tests PASS, release microbenchmark PASS. Root Rust CI run #854 (run ID 49198381381) also passed formatting, Clippy, and full repository tests.
- **Benchmark results on the same GitHub runner:** small mixed-script fixture, vocabulary 320, 64.5 KiB input: encode 24.48 MiB/s, decode 447.19 MiB/s, training 0.919 ms. Larger synthetic fixture, vocabulary 775, 32 KiB input: priority encoder 10.20 MiB/s; rank-scan reference 3.32 MiB/s; measured per-call speedup 3.07x. Larger fixture training 56.74 ms and decode 719.92 MiB/s.
- **Interpretation:** priority queue is materially faster for the larger vocabulary workload; small-vocabulary scan avoids heap overhead. These are CI-host diagnostics, not mobile performance claims.
- **Commits:** reference test ae971ea18857a22c938b226edfc54ed5c5590746; hybrid small-vocabulary path 685669c2dca5a4bba00432468550164a8998b29c; benchmark/reference comparison d81e9a4ac93740355b13cbd632e0313388fc9d89; in-place merge optimization d8ef76fe603d6dcac07776860d0e7582907d7bd0.
- **Next:** inspect malformed-model invariants, improve BPE training complexity and memory behavior, and specify tokenizer vocabulary/context handshake before integration.


### HEART-009 — bounded corpus, encode, and decode inputs — 2026-12-14

- **Status:** Resource limits implemented and verified.
- **Limits:** training corpus total <= 1 MiB; one encode input <= 4 MiB; decoded UTF-8 output <= 4 MiB. The checks run before large sequence allocation or before extending the decoded byte buffer.
- **Errors:** added typed TrainingCorpusTooLarge, InputTooLarge, and DecodedOutputTooLarge errors carrying both limit and actual byte count (overflow reports usize::MAX).
- **Tests:** added three resource-limit regression tests; contract suite now has 14 integration tests, including a 16 MiB ID-buffer test for decode output rejection.
- **Verified CI:** HEART-009 run #35 (run ID 49198705836), commit 9b07c2a82d5a10d24ef33dc2ed780b112a822aba — rustfmt PASS, Clippy PASS, 14 tests PASS, release benchmark PASS. Root Rust CI run #861 (run ID 49198705841) also passed full repository formatting, Clippy, and tests.
- **Latest benchmark (runner-dependent):** 320-token fixture encode 28.33 MiB/s and decode 577.22 MiB/s; 775-token synthetic fixture priority encode 10.54 MiB/s versus rank-scan reference 4.69 MiB/s (2.25x per-call speedup); synthetic training 53.29 ms.
- **Next:** inspect malformed-model invariants, improve BPE training complexity and memory behavior, and specify tokenizer vocabulary/context handshake before integration. No language-model capability is implied.


### HEART-009 — final resource cap adjustment and documentation sync — 2026-12-14

- **Resource adjustment:** tightened maximum encode input from 4 MiB to 1 MiB to bound the priority encoder's per-byte node and candidate-heap allocations. Training corpus remains capped at 1 MiB; decoded output remains capped at 4 MiB.
- **Documentation:** experiments/heart-009/README.md now reflects the hybrid encoder, the actual resource caps, the 14-test acceptance suite, and the latest benchmark/CI evidence.
- **Verification:** HEART-009 run #38 (run ID 49198889133) passed rustfmt, Clippy, 14 tests, and release benchmark. Root Rust CI run #865 (run ID 49198889075) passed formatting, Clippy, and full repository tests.
- **No integration claim:** HEART-009 remains a tokenizer component only. No natural-language model training, model promotion, main-branch change, or HEART-008 acceptance occurred.


### HEART-009 — tokenizer/model vocabulary handshake specification — 2026-12-14

- **File added:** experiments/heart-009/VOCABULARY_HANDSHAKE.md.
- **Contract:** model checkpoints bind to the exact serialized tokenizer artifact via SHA-256 digest, format version, vocabulary size, and preprocessing profile. Context length is measured in token IDs. IDs 0–255 are byte values, not special tokens; HEART-009 defines no BOS/EOS/PAD/UNK.
- **Boundary:** ModelRunner already validates context length, vocabulary bounds, and logits width. A future package loader must validate tokenizer digest/profile before inference. HEART-009 remains independent of sakura-core; no adapter or model integration is claimed.
- **Next:** add malformed-artifact invariants and training complexity/memory profiling before any model adapter is implemented.


### HEART-009 — serialized-artifact adversarial limits — 2026-12-14

- **Tests added:** crafted serialized BPE artifacts now exercise the 1 MiB per-token cap using a 21-step doubling chain, the 64 MiB aggregate vocabulary cap using 32 independent valid chains, merge-count overflow rejection, invalid base-vocabulary size, and trailing-byte rejection.
- **Coverage:** tokenizer integration suite increases from 14 to 17 tests. The crafted aggregate-limit artifact is only 5 KiB on disk but forces the loader to build token data until the aggregate cap rejects it; this checks the bound independently of serialized payload size.
- **Commit:** fdaa89750c7d8da8d80829b084a0dd40655bbaf0.
- **Verification:** workflow lookup currently reports no Actions run for this commit; compile, formatting, Clippy, and tests are **PENDING / NOT VERIFIED**. Do not mark HEART-009 accepted based on test source alone.
- **Scope:** tests only; tokenizer implementation behavior is unchanged. No runtime integration, HEART-008 acceptance, model promotion, or main-branch changes.
- **Next:** obtain the dedicated tokenizer CI result; if green, profile and improve deterministic BPE training complexity before designing the model-package loader.


### HEART-009 — training allocation reuse — 2026-12-14

- **TDD coverage:** extended deterministic-training coverage to a 512-token synthetic training fixture; repeated runs must serialize byte-identically.
- **Optimization:** moved the adjacent-pair count map outside the BPE merge loop and clear/reuse it each round. This preserves the existing frequency and lexicographic tie-break algorithm while retaining allocated map capacity instead of allocating a fresh map on every merge.
- **Complexity:** asymptotic pair recounting remains O(merge rounds × corpus tokens); this is a low-risk allocation-churn reduction, not a claim of asymptotic improvement. A more advanced incremental pair-count algorithm is deferred until profiling establishes the dominant cost and an equivalence test can protect merge order.
- **Scope:** HEART-009 tokenizer only; no runtime integration or model promotion.
- **Verification:** awaiting GitHub Actions for the current branch head; no passing result claimed.


### HEART-009 — formatting correction after CI — 2026-12-14

- **CI finding:** dedicated run #46 (run ID 49246767935) stopped at rustfmt before Clippy/tests because the newly extended deterministic-training test had two overlong lines and an extra blank line before the adversarial artifact helper.
- **Action:** apply rustfmt-equivalent line wrapping and whitespace cleanup, then rerun the dedicated tokenizer workflow. No runtime logic issue was reported; test and Clippy outcomes remain unknown until rerun.


### HEART-009 — pair-count reuse ownership fix — 2026-12-14

- **CI finding:** run #47 (run ID 49246862998) passed rustfmt but Clippy/build stopped with E0382: iterating over the pair-count HashMap by value moved it, conflicting with reuse on the next merge round.
- **Fix:** iterate over borrowed map entries (for (&pair, &count) in &counts) so the map remains allocated and reusable after selection.
- **Verification:** rerun dedicated tokenizer CI after this correction. Tests were skipped in run #47 due to the compile error; no test pass is claimed yet.


### HEART-009 — verified 17-test baseline and training scaling probe — 2026-12-14

- **CI verification:** dedicated tokenizer workflow run #48 (run ID `49246964418`) on implementation commit `7cabe67b929eff170f7e2ae69e7ef2e33904e8a4` passed rustfmt, Clippy with warnings denied, all 17 integration tests, and the Release benchmark. Root Rust CI run #891 (run ID `49246964492`) on the same implementation commit passed formatting, Clippy, and the full repository test suite.
- **Test detail:** all 17 tokenizer contract tests passed, including exact multilingual round-trip, deterministic training, priority-vs-rank reference equivalence, and adversarial serialized artifact/resource-bound tests.
- **Verified Release benchmark:** 320-token mixed-script fixture: 25.071 MiB/s encode, 362.209 MiB/s decode. 775-token synthetic fixture: priority encoder 8.689 MiB/s vs rank-scan reference 2.482 MiB/s (3.501x); training 33.794 ms. These are hosted x86_64 runner diagnostics, not mobile performance claims.
- **Benchmark extension:** added a deterministic corpus-scaling probe to `experiments/heart-009/examples/tokenizer_bench.rs`: 8/16/32/64 KiB corpus prefixes, fixed vocabulary ceiling 512, minimum pair frequency 2, three training samples per size. It reports mean training time and realized vocabulary size. This isolates corpus-size scaling under a fixed merge budget; it does not yet measure peak memory.
- **Verification state:** the scaling probe and associated README update were committed after the green implementation CI. A fresh dedicated and root CI run is required before claiming the new benchmark builds or produces measurements.
- **Documentation:** `experiments/heart-009/README.md` now records the verified 17-test CI and latest benchmark numbers; it explicitly marks the scaling probe as pending verification.
- **Scope:** tokenizer experiment and its benchmark/docs only. No HEART-008 acceptance, language-model capability claim, runtime integration, model promotion, main-branch change, or protected data-governance module changes.
- **Next:** verify the scaling probe in CI, inspect the 8–64 KiB timing curve, then decide whether incremental pair-count maintenance is justified. Preserve an independent rank-order reference test before changing merge selection.


### HEART-010 — Python GRU-24 parity and performance port — 2026-12-14

- **Branch:** `experiments/heart-007-gru`; no main edits, PR, merge, or promotion.
- **Model target:** exact HEART-008 GRU-24 architecture: 16×4 token embeddings, 3×2 task embeddings, one alternating position feature, 24 hidden units, 8 output classes, 2,574 parameters.
- **Python implementation:** added `experiments/heart-010/gru24.py`, dependency-free pure Python implementation of deterministic SplitMix64/Xavier initialization, GRU forward pass, softmax cross-entropy, BPTT, global gradient clipping, and Adam with weight decay. Defaults match Rust HEART-008 (LR 3e-3, WD 1e-3).
- **Rust comparator:** added a release-mode Rust benchmark crate under `experiments/heart-010`. Both implementations use seed 42, the same deterministic 24-example synthetic workload, 2,000 inference calls, and 12 training updates with batch size 8. Both print inference checksum and post-training probability as numerical parity probes.
- **Tests:** added Python unittest coverage for parameter count, deterministic initialization, normalized finite probabilities, a finite training update, reference task outputs, and invalid input rejection.
- **Workflow:** added `.github/workflows/heart-010-gru24.yml` to run optimized Rust benchmark, Python contract tests, and pure-Python benchmark sequentially on one hosted Ubuntu runner.
- **Verification:** source files were persisted through GitHub. No workflow result or benchmark numbers have been verified yet. Numerical parity must be checked from the same run's checksums/probe probability before comparing speed. Local Python/Rust execution has not yet been performed in this environment.
- **Scope:** benchmark-only; does not alter HEART-008 model implementation, training data, acceptance status, or final_test. HEART-008 remains NOT ACCEPTED / NOT PROMOTED. Hosted-runner results must not be presented as Redmi 13C/mobile performance.
- **Next:** obtain green CI, inspect Rust/Python output parity, fix any numerical or test discrepancy, then report inference throughput and training updates/sec with same-run speed ratios.


### HEART-010 — CI formatting gate correction — 2026-12-14

- **CI finding:** HEART-010 workflow run #6 (run ID `49381390553`) failed at the newly added Rust formatting gate before Clippy, Rust execution, Python tests, or benchmarks ran.
- **Root cause:** `experiments/heart-010/src/main.rs` had not been formatted with rustfmt. This was a formatting-only failure; it provides no evidence yet about compilation, model parity, tests, or performance.
- **Fix:** applied rustfmt-equivalent formatting to the Rust comparator in commit `9d7d2e1d23a8ab8dec090cfd545b540752a10234`.
- **Verification:** a fresh HEART-010 push workflow is required. All execution, numerical parity, and benchmark results remain pending.


### HEART-010 — first successful Python/Rust parity benchmark — 2026-12-14

- **Verified workflow:** HEART-010 run #8, run ID `49382594524`, completed successfully on the shared hosted Ubuntu runner. Rust formatting, Clippy (`-D warnings`), release build/benchmark, all 6 Python unit tests, and Python benchmark passed.
- **Numerical parity:** both implementations report 2,574 parameters, inference checksum `241.945754711855`, and post-training class-0 probe probability `0.120072843554` after the same seed-42 initialization, 2,000 inference calls, and 12 updates × batch size 8. The printed probes match to 12 decimal places.
- **Single-run performance:** Rust release inference 118,241.07 calls/s vs pure Python 945.86 calls/s (~125.0×); training 6,909.97 updates/s vs 34.22 updates/s (~201.9×). Timings: Rust inference 0.016915 s / Python 2.114483 s; Rust training 0.001737 s / Python 0.350633 s.
- **Interpretation:** this supports numerical equivalence on the fixed benchmark workload and shows a large interpreter overhead for the dependency-free Python implementation. It is a single hosted-run microbenchmark, not a statistically sampled result or an Android/mobile estimate. README explicitly marks this limitation.
- **Scope:** benchmark-only; HEART-008 training/acceptance/final_test are unchanged. HEART-008 remains NOT ACCEPTED / NOT PROMOTED.
- **Next:** add repeated timed trials with median reporting and strengthen cross-runtime parity assertions; do not infer general model quality or mobile performance from this result.


### HEART-011 — decoder-only Transformer forward prototype — 2026-12-15

- **Branch:** `experiments/heart-007-gru`. GRU-24/HEART-008 and HEART-010 are preserved; no main edits, merge, or promotion.
- **Architecture:** isolated dependency-free Rust crate `experiments/heart-011`; one pre-LayerNorm decoder block, hidden width 64, four 16-wide heads, FFN width 128, configurable context (default 64), byte-vocabulary output (256 logits per position).
- **Tokenizer boundary:** input IDs 0..=255 intentionally match HEART-009's byte-level base vocabulary. No special tokens or normalization are silently assumed.
- **Correctness contract:** deterministic seeded initialization; output shape and finite logits; causal-mask invariant (future tokens cannot affect earlier-position logits); rejection of empty, too-long, and out-of-vocabulary inputs.
- **CI:** dedicated formatting, Clippy, and release contract-test workflow added. Execution is pending; no passing test or compile claim yet.
- **Scope:** forward/inference prototype only. No loss, backpropagation, optimizer, training, language capability, tokenizer artifact binding, or Runtime integration is implemented. It is not a replacement/promoted model.
- **Next:** obtain green CI; then add next-byte cross-entropy and analytical gradients with finite-difference checks before implementing training. Benchmark only after correctness and a minimal training loop exist.


### HEART-011 — CI diagnosis and next training gate — 2026-12-15

- **CI finding:** dedicated HEART-011 run #3 (run ID `49386300367`) failed at `cargo fmt -- --check`. The job log confirms formatting differences in `src/lib.rs` and `tests/decoder_contract.rs`; Clippy and contract tests were skipped. This is not a compile/test failure because those stages did not run.
- **Other workflows:** the same commit's root Rust CI passed, and HEART-010 passed; neither result verifies HEART-011 because its crate is isolated from those workflows.
- **Next action:** apply rustfmt to the entire HEART-011 crate, rerun formatting, Clippy, and contract tests, then add stable next-byte cross-entropy and gradient checks. Do not start full-model training until the gradient implementation is verified against finite differences.
- **Current scope remains:** forward-only inference prototype; no training or language capability claim.


### HEART-011 — rustfmt correction — 2026-12-15

- **CI diagnosis:** dedicated HEART-011 run #3 (run ID `49386300367`) stopped at `cargo fmt -- --check`; Clippy and tests did not execute.
- **Correction:** reformatted `experiments/heart-011/src/lib.rs` and `experiments/heart-011/tests/decoder_contract.rs` without changing model behavior or test intent.
- **Commits:** source formatting `99f433aa940e1b86ab7b36b9627c62648c4c0a3d`; test formatting `65e565b1d129a441de7f33c929aaa9eb32f8dfc5`.
- **Verification:** no workflow run was returned for the test-formatting commit at inspection time. HEART-011 formatting, compilation, Clippy, and contract tests remain **PENDING / NOT VERIFIED** until a fresh dedicated workflow result is available.
- **Scope:** formatting-only; no loss, gradients, optimizer, training, runtime integration, model promotion, or main-branch changes.
- **Next:** obtain green dedicated CI, then add stable next-byte cross-entropy and test numerical edge cases before any gradient implementation.


### HEART-011 — second rustfmt correction — 2026-12-15

- **CI finding:** dedicated run #4 (run ID `49391451534`) still failed only at rustfmt. The log identified three exact formatting differences in `src/lib.rs`: closure collection wrapping, a compact token-range predicate, and LayerNorm variance expression wrapping. The test file had no reported formatting diff.
- **Correction:** matched those three expressions to the stable rustfmt output; no logic or test behavior changed.
- **Commit:** `e615f97e7d56149f6c8f41b5c378377aba343ea9`.
- **Verification:** a fresh dedicated HEART-011 workflow is required. Clippy, compilation, and contract tests remain unverified until that run completes.
- **Next:** obtain a green formatting/Clippy/test run before adding the loss function.


### HEART-011 — Clippy iterator fixes — 2026-12-15

- **CI finding:** dedicated run #5 (run ID `49391574234`) passed rustfmt, then Clippy rejected two index-only loops (`prior` over the causal key prefix and `position` over feed-forward residual rows). Contract tests were skipped after the Clippy failure.
- **Fix:** iterate directly over the causal key prefix and mutable hidden-state rows. This preserves causal attention ordering and the feed-forward residual calculation while satisfying Clippy's iterator guidance.
- **Commit:** `9f6d758aa7991a20942759ecab28d571a387c873`.
- **Verification:** a fresh dedicated HEART-011 run is pending; no Clippy or test pass is claimed yet.
- **Next:** inspect the next dedicated CI result; only after format, Clippy, and contract tests pass will the loss-function work begin.


### HEART-011 — next-byte loss foundation — 2026-12-15

- **TDD tests first:** added tests for shifted next-byte targets, short-sequence rejection, stable cross-entropy with extreme finite logits, uniform-logit loss, empty/mismatched batches, malformed row width, invalid target IDs, and NaN rejection.
- **RED-stage CI:** test-only commit `5c6bedce29567740a0a7a1692d2a838f71165172` reached the dedicated workflow but stopped at rustfmt because three new test lines needed wrapping. Compilation/tests did not run at that commit; therefore the missing-API failure was not observed in CI.
- **Implementation:** added `next_byte_targets` and mean stable softmax cross-entropy `next_byte_cross_entropy`, plus typed errors for insufficient sequence, shape mismatch, invalid target, and invalid logits. The implementation uses max-subtracted log-sum-exp and rejects non-finite results.
- **Commits:** loss implementation `cc50ba8f5295513734fe761844060ad8694732c0`; test formatting `62da35b1153f0f136209b4496b0f23a70906b652`.
- **Verification:** formatting, Clippy, compilation, and the expanded 11-test suite are pending a fresh dedicated CI run. No training or gradient implementation is claimed.
- **Next:** verify the complete loss contract; then add a separate analytical softmax-gradient function and finite-difference tests before integrating gradients into Transformer backpropagation.


### HEART-011 — loss API formatting follow-up — 2026-12-15

- **CI finding:** dedicated run #7 (run ID `49392061695`) reported one remaining rustfmt difference: the new `next_byte_cross_entropy` function signature was wrapped across lines but stable rustfmt keeps it on one line. The contract test file passed formatting in this run.
- **Correction:** adjusted only the function signature layout; no behavior changed.
- **Commit:** `9e423ee0ef04e3d04b283de850c4bc042802f5ba`.
- **Verification:** the latest full dedicated workflow is pending. Cross-entropy and target-construction tests have not yet executed successfully.


### HEART-011 — verified next-byte loss foundation — 2026-12-15

- **Verified CI:** dedicated HEART-011 run #10 (run ID `49392180961`) on implementation commit `9e423ee0ef04e3d04b283de850c4bc042802f5ba` passed rustfmt, Clippy with warnings denied, and all 11 release contract tests.
- **New coverage:** shifted next-byte targets; empty/single-byte rejection; stable cross-entropy for logits at ±10,000; uniform distribution loss equals ln(256); empty/mismatched batches; wrong row width; out-of-range target; NaN rejection.
- **Implementation:** mean cross-entropy uses max-subtracted log-sum-exp; typed errors reject invalid inputs and non-finite loss. This is a loss/label foundation only, not a training loop or model gradient implementation.
- **Documentation:** HEART-011 README updated to reflect completed loss foundation and revised gradient-first next steps.
- **Scope:** no weights updated, no optimizer, no model training, no Runtime integration, no promotion, and no main-branch changes. The model remains untrained and not language-capable.
- **Next:** add analytical softmax gradient and finite-difference checks; then proceed component-by-component through full Transformer backpropagation.


### HEART-011 — softmax output-gradient foundation — 2026-12-15

- **TDD tests added:** central finite-difference comparison at four selected vocabulary indices; gradient finiteness and zero-sum invariant; invalid row width, target ID, and infinite-logit rejection.
- **Implementation:** added `softmax_cross_entropy_gradient`, computing the derivative of one softmax cross-entropy row as `softmax(logits) - one_hot(target)` with max-subtracted exponentials.
- **Commits:** tests `a3689a1b48a25562e3392e66e43fa2b45d24519b` and import correction `f85ef95c3afd262555193c93078400af8e070dac`; implementation `049376492dd668bc1aae14ecc9d4989521e0d156`.
- **Verification:** the 14-test dedicated HEART-011 workflow is pending. No successful gradient verification is claimed until finite-difference tests pass in CI.
- **Scope:** output-logit gradient only. No gradient propagation through the Transformer body, optimizer, or parameter updates yet.


### HEART-011 — gradient test formatting correction — 2026-12-15

- **CI finding:** dedicated run #12 (run ID `49392372217`) stopped at rustfmt because the appended gradient test block had one extra blank line. No compile or test result was produced for that commit.
- **Correction:** removed the extra blank line only; gradient logic and assertions are unchanged.
- **Commit:** `1930702582db73a704695d162d638754d8375821`.
- **Verification:** the latest dedicated workflow must still validate formatting, Clippy, and all 14 tests.


### HEART-011 — gradient implementation formatting follow-up — 2026-12-15

- **CI finding:** dedicated run #14 (run ID `49392532241`) stopped at rustfmt. The two remaining differences were the public gradient function signature and the gradient-vector collection chain; the test block spacing was corrected.
- **Correction:** matched both expressions to stable rustfmt output without changing calculations.
- **Commit:** `8feb1d9e5f02dbd04e1ff7a7dd442493c971b4b5`.
- **Verification:** formatting, Clippy, and 14 contract tests remain pending on the corrected source.


### HEART-011 — verified softmax output gradient — 2026-12-15

- **Verified CI:** dedicated HEART-011 run #16 (run ID `49392609531`) on implementation commit `8feb1d9e5f02dbd04e1ff7a7dd442493c971b4b5` passed rustfmt, Clippy with warnings denied, and all 14 release contract tests.
- **Gradient validation:** central finite differences (epsilon 1e-5) matched the analytical derivative at vocabulary indices 0, 5, 17, and 255 within 1e-7. The test also checks finite values and near-zero gradient sum; invalid width, out-of-range target, and infinite logits are rejected.
- **Documentation:** HEART-011 README now records the verified output-logit gradient and the next backpropagation gates.
- **Scope:** only the softmax-cross-entropy derivative with respect to logits is implemented. No derivative through final LayerNorm/output projection, Transformer body, optimizer, or parameter update exists yet. The model remains untrained and not language-capable.
- **Next:** derive and finite-difference-test the final LayerNorm backward pass, then connect it to output-projection gradients before expanding to the feed-forward and attention blocks.


### HEART-011 — LayerNorm backward foundation — 2026-12-15

- **TDD tests first:** added central finite-difference tests for every input dimension of a non-affine LayerNorm vector, plus constant-input stability and invalid shape/NaN/infinity rejection.
- **RED-stage evidence:** test-only commit `77c72522e857557e5690c10831facf82188ae1c7` first hit a rustfmt-only failure. After formatting, CI on `a29a95f3236e4f9557d928db147fce8cbf42ff51` passed rustfmt and then failed compilation as expected because `layer_norm_backward` was not yet implemented/exported and the reference `layer_norm` was private. This confirmed the new tests exposed the missing API.
- **Implementation:** made the current non-affine `layer_norm` helper public for contract testing and added `layer_norm_backward` using the closed-form input derivative for normalized vectors with epsilon 1e-5. It rejects empty/mismatched/non-finite inputs and non-finite gradients.
- **Formatting correction:** dedicated CI on implementation commit `e66a353b05aed138b9c14ffdcb879978ad2e8669` reported three rustfmt layout differences; applied the exact formatter layout in commit `b2a4c3e6af8c75bf8d3cd45fcd630b142b6d27f4`.
- **Documentation:** README records the new gradient foundation and finite-difference validation plan.
- **Verification:** the corrected implementation still requires a fresh dedicated CI run. Do not claim LayerNorm gradient correctness until all tests pass.
- **Scope:** no output projection gradients, Transformer-body backpropagation, optimizer, parameter updates, or training loop yet.


### HEART-011 — output projection backward foundation — 2026-12-15

- **TDD tests first:** added finite-difference checks for every input and row-major weight parameter in a small linear projection; bias gradient is checked against the upstream gradient. Added empty input, shape mismatch, zero output-width, and non-finite input rejection tests.
- **Implementation:** added `linear_projection_backward`, returning input, weight, and bias gradients for one row-major projection. Shape multiplication is checked for overflow and all input/output gradients are validated as finite.
- **Commits:** tests `193fb60f57e54d72868f65e4324a1227655fd4c0`; implementation `25b3ea95ebae682475f237cc9ca89e4d21be7b7a`; test formatting correction `7586df55179f8f4e0c373337fe57c72118625eb2`.
- **CI:** implementation commit workflow initially stopped at rustfmt due to test formatting; the test formatting correction triggered dedicated run #38 (run ID `49399320206`). Verification is pending; no gradient test pass is claimed yet.
- **Documentation:** README records the new linear-projection gradient helper and the next output-head integration step.
- **Scope:** this is a tested building block, not yet wired to model parameters or the cross-entropy output gradient. No optimizer or training loop exists.


### HEART-011 — output projection rustfmt correction — 2026-12-15

- **CI finding:** dedicated run #38 (run ID `49399320206`) stopped at rustfmt with one formatting difference in the row-major projection-backward iterator chain. Clippy and tests did not execute.
- **Correction:** matched the iterator chain to stable rustfmt output; no computation changed.
- **Commit:** `bde65209ff092c2199502f5362dc32dc34f6fd81`.
- **Verification:** a fresh dedicated CI run is required; output projection gradient tests remain unverified.


### HEART-011 — projection-gradient API cleanup — 2026-12-15

- **CI finding:** dedicated run #39 (run ID `49399444059`) passed rustfmt but Clippy rejected the three-vector tuple return from `linear_projection_backward` under `clippy::type_complexity`; contract tests were skipped.
- **Correction:** replaced the tuple with a public `ProjectionGradients` struct exposing named `input`, `weights`, and `bias` fields. Updated the finite-difference contract test and README; no lint suppression was added.
- **Verification:** a fresh dedicated HEART-011 workflow must pass formatting, Clippy, and all 19 release contract tests before this gradient helper is considered verified.
- **Scope:** API clarity only. No Transformer output-head integration, optimizer, training loop, or model capability claim.


### HEART-011 — verified projection-gradient API and output-head composition tests — 2026-12-15

- **Verified CI:** dedicated HEART-011 run #45 (run ID `49400650468`) on the named-gradient API commit passed rustfmt, Clippy (`-D warnings`), and all 19 release contract tests. The test log confirms the output-projection finite-difference and invalid-input tests passed.
- **Next TDD step:** added finite-difference contract tests for composing final LayerNorm backward with output-projection backward across multiple sequence positions, including hidden-state, weight, and bias gradients; added invalid-shape/value cases.
- **RED gate:** the new tests intentionally reference `output_head_backward`, which is not implemented yet. A dedicated CI compile failure is expected before adding the implementation.
- **Scope:** no optimizer, model parameter update, training loop, or natural-language capability claim.


### HEART-011 — output-head test formatting correction — 2026-12-15

- **CI finding:** test-only run #46 (run ID `49400810615`) stopped at rustfmt due to three formatting differences in the new output-head finite-difference tests. Clippy and compilation/tests were skipped; the intended missing-API RED result was therefore not reached.
- **Correction:** applied the exact stable rustfmt layout to the test helpers; no assertions or test semantics changed.
- **Next:** rerun the dedicated workflow to reach the expected missing-`output_head_backward` compile error, then implement the composed gradient path.


### HEART-011 — output-head test whitespace follow-up — 2026-12-15

- **CI finding:** dedicated run #47 (run ID `49400935594`) passed through toolchain setup but rustfmt still found one extra blank line before the new output-head test. Clippy and compilation/tests remained skipped.
- **Correction:** removed the single extra blank line only. Test logic is unchanged.
- **Next:** obtain a run that reaches Clippy and contract tests; the missing output-head API is still expected until implementation.


### HEART-011 — composed output-head backpropagation — 2026-12-15

- **RED evidence:** test-only commit `c45110c51da79705214e9878f5cbfcf5b91e1a2d` passed rustfmt and failed Clippy compilation exactly because `output_head_backward` did not exist. This confirms the new tests exposed the missing API.
- **Implementation:** added `OutputHeadGradients` and `output_head_backward`, composing final non-affine LayerNorm input gradients with row-major vocabulary projection gradients. Weight and bias gradients are accumulated across all sequence positions; hidden-state gradients are returned per position.
- **Validation:** the new contract compares every hidden-state coordinate, every output weight, and every bias coordinate against central finite differences across a two-position sequence. Invalid empty input, shape, zero output width, and non-finite hidden values are rejected.
- **Verification:** pending dedicated HEART-011 CI for rustfmt, Clippy, and all 21 release contract tests. No training or full-model backpropagation is claimed.
- **Boundary:** this output head is a standalone composition; it is not yet wired into `DecoderModel::forward` caches or parameter updates.


### HEART-011 — output-head implementation formatting correction — 2026-12-15

- **CI finding:** dedicated run #48 (run ID `49401163012`) stopped at rustfmt on one wrapped `linear_projection_backward` call in the new output-head composition. Clippy and tests were skipped; no behavioral failure was observed.
- **Correction:** matched the formatter's single-line call layout. No computation changed.
- **Next:** rerun the dedicated workflow; inspect Clippy and all 21 finite-difference/contract tests before marking the output-head path verified.


### HEART-011 — verified composed output-head backward path — 2026-12-15

- **Verified CI:** dedicated HEART-011 run #49 (run ID `49401228812`) passed rustfmt, Clippy (`-D warnings`), and all 21 release contract tests.
- **Numerical validation:** the composed output-head gradient matched central finite differences for every coordinate of two hidden-state rows, every output-projection weight, and each bias element. Invalid shapes, zero output width, empty input, and non-finite hidden values are rejected.
- **Implementation boundary:** `output_head_backward` composes final LayerNorm and output projection and accumulates parameter gradients over sequence positions. It remains a standalone helper; it is not wired to a `DecoderModel` forward cache and does not provide gradients through the Transformer body.
- **Scope:** no optimizer, parameter updates, training loop, language-capability claim, Runtime integration, or model promotion.
- **Next:** add finite-difference-tested backpropagation through the residual feed-forward block, then causal self-attention and embeddings before attempting end-to-end training.


### HEART-011 — feed-forward backward TDD tests — 2026-12-15

- **TDD tests first:** added finite-difference coverage for the residual feed-forward block across two sequence positions, checking every input coordinate and all W1/b1/W2/b2 parameters with a small 3-wide hidden / 2-wide FFN fixture. Added invalid empty input, shape, and non-finite value cases.
- **RED gate:** tests reference the not-yet-implemented `feed_forward_backward` API. A dedicated compile failure is expected before implementation.
- **Previous gate:** output-head backward remains verified by dedicated run #49 (`49401228812`), 21/21 tests.
- **Scope:** no optimizer, full attention backpropagation, parameter updates, or training loop yet.


### HEART-011 — feed-forward test formatting correction — 2026-12-15

- **CI finding:** test-only run #50 (run ID `49401456631`) stopped at rustfmt on spacing, match-arm layout, long validation calls, and the objective helper. Clippy and compilation/tests were skipped; no behavioral test result exists yet.
- **Correction:** applied the stable formatter's layout to the new tests only. Test values and finite-difference assertions are unchanged.
- **Next:** rerun formatting and reach the expected missing-`feed_forward_backward` compile error before implementation.


### HEART-011 — feed-forward test spacing follow-up — 2026-12-15

- **CI finding:** dedicated run #51 (run ID `49401556659`) still stopped at rustfmt because three blank lines remained before the feed-forward test; the formatter expects one blank line. No compilation or behavioral test result was produced.
- **Correction:** reduced that separator to one blank line only.
- **Next:** rerun the dedicated gate to reach the expected missing-API compile failure before implementing feed-forward gradients.


### HEART-011 — feed-forward backward implementation — 2026-12-15

- **RED evidence:** test-only commit `ec12327773c645a0db18cf3021bd6b7ae3e67e7a` passed rustfmt and failed Clippy compilation exactly because `feed_forward_backward` did not exist.
- **Implementation:** added `FeedForwardGradients` and generic `feed_forward_backward` for pre-LayerNorm → W1/b1 → tanh-approximate GELU → W2/b2 plus residual. Includes the analytical derivative of the exact GELU approximation used by the forward path, LayerNorm input backpropagation, residual identity gradient, and sequence-accumulated parameter gradients.
- **Validation:** tests compare every input coordinate and every W1/b1/W2/b2 parameter against central finite differences on a two-position, 3-hidden × 2-FFN fixture. Invalid shapes, empty input, and non-finite inputs are covered.
- **Verification:** pending dedicated CI for formatting, Clippy, and all 23 release contract tests.
- **Boundary:** standalone FFN component only; no attention/embedding gradients, forward-cache integration, optimizer, or training loop yet.


### HEART-011 — feed-forward API lint correction — 2026-12-15

- **CI finding:** dedicated run #53 (run ID `49401811548`) passed rustfmt, then Clippy rejected `feed_forward_backward` for eight parameters (`too_many_arguments`). Contract tests were skipped.
- **Correction:** grouped the hidden and FFN dimensions in a typed `FeedForwardConfig`, reducing the function's argument count without suppressing the lint. Updated call sites.
- **Verification:** a fresh dedicated CI run must pass Clippy and all 23 release tests before FFN gradients are considered verified.


### HEART-011 — feed-forward config test formatting correction — 2026-12-15

- **CI finding:** dedicated run #54 (run ID `49401977662`) passed source formatting but stopped at rustfmt on three new `FeedForwardConfig` test literals and the chained unwrap layout. Clippy and tests were skipped.
- **Correction:** matched stable rustfmt output in the test call sites; no assertions or logic changed.
- **Next:** rerun the dedicated gate to validate Clippy and the full 23-test suite.


### HEART-011 — feed-forward config call-site correction — 2026-12-15

- **CI finding:** dedicated run #56 (run ID `49402100977`) passed rustfmt but Clippy compilation found the invalid-input test still used the old two-dimension arguments and omitted the `FeedForwardConfig` import. The main finite-difference test used the new API correctly.
- **Correction:** updated the invalid-input test to import and pass the typed config; the validation expectations are unchanged.
- **Verification:** rerun dedicated CI; no FFN gradient correctness claim until all tests pass.


### HEART-011 — feed-forward invalid-case formatting correction — 2026-12-15

- **CI finding:** dedicated run #57 (run ID `49402210713`) stopped at rustfmt on the compact `FeedForwardConfig` literal in the final non-finite-input test. No Clippy or test result was produced.
- **Correction:** expanded that literal to the formatter's required multi-line form; test behavior is unchanged.


### HEART-011 — feed-forward finite-difference helper lint correction — 2026-12-15

- **CI finding:** dedicated run #58 (run ID `49402289923`) passed source and test formatting, then Clippy rejected the test-only `feed_forward_objective` helper for eight parameters. Production API was already reduced to seven parameters via `FeedForwardConfig`.
- **Correction:** derive hidden width from the test input and FFN width from the first bias vector, removing redundant helper arguments. Finite-difference calculations and fixtures remain unchanged.
- **Verification:** rerun dedicated CI; no FFN correctness claim until all tests pass.


### HEART-011 — feed-forward objective call-site follow-up — 2026-12-15

- **Code review finding:** after simplifying the test objective helper, two multiline parameter-gradient calls still passed the removed hidden/FFN width arguments. Updated those call sites to the helper's six-argument signature; numerical fixture unchanged.
- **Verification:** dedicated CI is required to confirm formatting, Clippy, and all 23 tests.


### HEART-011 — feed-forward finite-difference formatting follow-up — 2026-12-15

- **CI finding:** dedicated run #60 (run ID `49402449681`) stopped at rustfmt on one wrapped `loss_plus` objective call; the paired `loss_minus` call already matched the formatter. No Clippy/tests ran.
- **Correction:** matched the formatter's compact assignment layout; no logic changed.


### HEART-011 — verified feed-forward backward component — 2026-12-15

- **Verified CI:** dedicated HEART-011 run #? (run ID `49402630314`) passed rustfmt, Clippy (`-D warnings`), and all 23 release contract tests.
- **Numerical validation:** finite differences passed for every input coordinate and all W1/b1/W2/b2 parameters across a two-position sequence using the exact tanh-approximate GELU used by the forward path. The backward pass includes LayerNorm and the residual identity path.
- **Implementation:** `feed_forward_backward` uses typed `FeedForwardConfig`; matrix shapes and finite values are validated; gradients accumulate across sequence positions.
- **Boundary:** standalone FFN component; no attention/embedding gradients, forward-cache integration, optimizer, or training loop. HEART-011 remains an untrained prototype.
- **Next:** implement causal self-attention backward with finite-difference tests, then embedding gradients and a unified per-layer forward cache before end-to-end optimization.


### HEART-011 — attention, embedding and optimizer TDD contracts — 2026-12-15

- **Tests-first batch:** added finite-difference tests for causal multi-head attention input and Wq/Wk/Wv/Wo gradients on a 3-token, 4-wide, 2-head fixture, plus invalid-shape/config/non-finite cases.
- Added embedding-gradient scatter-add tests for repeated token IDs, positional rows, invalid IDs/shapes, and non-finite upstream gradients.
- Added deterministic AdamW update/state tests and malformed-gradient rejection tests.
- **RED gate:** these tests reference not-yet-implemented APIs. The expected compile failure is the proof gate before implementation.
- **Scope:** no claims of integrated model training; all new APIs are isolated components until a unified forward cache and trainer are implemented.


### HEART-011 — causal attention backprop, embedding scatter, and AdamW components — 2026-12-15

- **Attention implementation:** extracted the model's existing causal multi-head attention forward operation into `causal_attention_forward` and made `DecoderModel::forward` use the shared function. Added `causal_attention_backward` for Q/K/V and output projections, softmax score gradients, causal-only key/value accumulation, pre-LayerNorm propagation, and the residual identity path.
- **Attention validation:** a 3-position, hidden-width-4, 2-head finite-difference fixture checks all input coordinates and every element of Wq/Wk/Wv/Wo. Invalid dimensions, shapes, and non-finite values are rejected.
- **Embedding implementation:** added `embedding_backward` to scatter-add repeated token gradients and positional gradients into dense tables, with vocabulary/context/shape validation.
- **Optimizer implementation:** added transactional AdamW state/update with bias correction, decoupled weight decay, config validation, finite-value checks, and deterministic state tests.
- **Verification:** pending dedicated CI for formatting, Clippy, and all 29 contract tests. These are isolated gradient/optimizer components, not yet connected to a full model training loop.
- **Next integration batch:** create a per-layer forward cache and compose output-head → FFN → attention → embedding gradients; then add a small deterministic trainer and prove tiny-corpus overfit before larger benchmarks.


### HEART-011 — attention/embedding/AdamW test formatting correction — 2026-12-15

- **CI finding:** dedicated run `49404340133` stopped at rustfmt on the newly added test block; production source formatting passed. Clippy and contract tests were skipped.
- **Correction:** applied the formatter's required line wrapping to attention fixtures, match arms, long assertions, embedding config literals, and the attention objective helper. No numerical values or assertions changed.
- **Test count:** 28 total contract tests after this batch (23 previous + 5 new).


### HEART-011 — final attention test separator correction — 2026-12-15

- **CI finding:** dedicated run `49404679550` found only one remaining rustfmt issue: an extra blank line before the first attention test. Production source and all other test formatting passed.
- **Correction:** removed the single extra blank line; no logic or assertions changed.


### HEART-011 — attention forward extraction integration fix — 2026-12-15

- **CI finding:** dedicated run `49404770598` reached Rust parsing and found a malformed leftover fragment from the old inline attention implementation. The extraction replacement had matched the first inner `for position` loop instead of the residual-addition loop.
- **Correction:** removed the stale inline Q/K/V attention fragment and retained the intended residual addition using the new shared `causal_attention_forward` output.
- **Verification:** rerun dedicated HEART-011 CI; attention finite-difference and optimizer tests remain unverified until the complete gate passes.


### HEART-011 — Rustfmt alignment for attention, embeddings, and AdamW — 2026-12-15

- **CI finding:** dedicated run `49404908405` parsed the repaired module and reported formatting-only differences in attention conditionals/projection accumulation, embedding validation/checked sizes, and AdamW validation/update checks.
- **Correction:** applied the exact stable-rustfmt layouts from the runner. No formulas, tensor layouts, or test behavior changed.
- **Next:** CI must pass formatting, Clippy, and all 28 contract tests before these three components are accepted.


### HEART-011 — final source formatting cleanup — 2026-12-15

- **CI finding:** dedicated run `49405131142` reduced formatting differences to two: one long softmax-weight expression in the backward attention path and one extra blank line before embedding declarations.
- **Correction:** applied the exact stable-rustfmt output to both locations. No behavior changed.
- **Verification:** next dedicated run is expected to proceed to Clippy and the 28 contract tests.


### HEART-011 — Clippy corrections for attention gradient implementation — 2026-12-15

- **CI finding:** dedicated run `49405241239` passed rustfmt and reported four Clippy issues: an unused fixed-head-dimension constant, manual divisibility checking, and two head-index range loops over attention-weight storage.
- **Correction:** removed the unused constant, used the standard integer divisibility API, and rewrote attention cache construction/consumption to iterate directly over each position's per-head weight rows. Mathematical operations and tensor ordering are unchanged.
- **Verification:** rerun dedicated CI; no attention/embedding/AdamW acceptance until all contract tests pass.


### HEART-011 — simplify attention head iteration — 2026-12-15

- **Code review correction:** simplified the forward head loop to a direct range iteration; it does not index a collection and does not need `enumerate()`. This avoids introducing a needless-enumerate Clippy warning while preserving the previous head ordering.


### HEART-011 — attention finite-difference objective and causal invariant correction — 2026-12-15

- **Code review finding:** the attention backward function includes its pre-LayerNorm step, while the public attention forward helper intentionally accepts already-normalized inputs. The finite-difference objective initially passed raw inputs to the forward helper, so it did not yet represent the same composition as the backward function.
- **Correction:** the test objective now applies the exact same LayerNorm before calling the shared attention forward helper. Added an explicit invariant that changing a future input row leaves earlier attention outputs unchanged.
- **Verification:** this test correction must be included in the final 28-test CI pass; no gradient acceptance is claimed until then.


### HEART-011 — attention configuration formatting follow-up — 2026-12-15

- **CI finding:** run `49405461306` reached formatting and reported one final wrapping difference for the combined attention-dimension validity condition. The new `is_multiple_of` API itself is retained for Clippy.
- **Correction:** expanded the condition to the exact rustfmt multiline form.


### HEART-011 — causal attention invariant test formatting — 2026-12-15

- **CI finding:** dedicated run `49405671009` passed source formatting but stopped on two line-wrapping differences in the added future-token invariance test.
- **Correction:** matched rustfmt output for the normalized input collection and the original attention output assignment. The new causal assertions are unchanged.


### HEART-011 — attention gradient numerical mismatch investigation — 2026-12-15

- **CI finding:** rustfmt and Clippy passed in run `49405811334`; 27/28 tests passed. The attention finite-difference test exposed an input-gradient mismatch, so attention backpropagation is not accepted yet.
- **Diagnostic step:** enriched the failing input-coordinate assertion with analytic and numerical values to identify the incorrect gradient path. No tolerance was relaxed.


### HEART-011 — attention finite-difference objective correction — 2026-12-15

- **CI finding:** run `49405824071` passed rustfmt and Clippy; 27/28 tests passed. The attention finite-difference input-gradient test failed because its scalar test objective omitted the attention block's residual identity contribution, while `causal_attention_backward` correctly includes that path.
- **Correction:** updated the independent scalar objective to evaluate `input + attention(LayerNorm(input))`, matching the pre-LN residual block contract. This changes only the test objective, not production gradients.
- **Verification:** rerun the full dedicated suite; no attention-backprop acceptance until finite differences pass.


### HEART-011 — end-to-end single-sequence trainer TDD — 2026-12-15

- Added RED contract for a complete one-block decoder training step: next-byte targets, full-model gradient flow, AdamW update, finite loss, and decreasing loss on a deterministic repeated-byte corpus.
- Added invalid-sequence tests to ensure short/OOV input is rejected without advancing optimizer state.
- The trainer must compose output head → FFN → attention → token/position embedding gradients; standalone component tests remain in place.
- No training capability is claimed until the end-to-end test passes on CI.


### HEART-011 — complete decoder training path implemented — 2026-12-15

- Added a training forward cache for embedding states, post-attention residual states, final hidden states, and next-byte logits.
- Added a single-sequence `DecoderTrainer` that composes the already finite-difference-tested output head, FFN, causal attention, and embedding backward components.
- Added one flattened AdamW parameter transaction spanning token/position embeddings, Q/K/V/O, FFN weights/biases, and vocabulary projection weights/biases. Parameter application occurs only after the optimizer accepts the full update.
- Added `loss` and `train_step` APIs with next-byte shifting, mean-loss gradient scaling, and optimizer step tracking.
- **Verification pending:** the new tiny-corpus overfit and invalid-sequence tests must pass dedicated CI before describing the trainer as verified.
- **Scope:** single sequence / single example update; no batching, checkpointing, gradient accumulation, learned LayerNorm affine parameters, tokenizer merge-vocabulary integration, or runtime adapter yet.


### HEART-011 — trainer CI formatting correction — 2026-12-15

- **CI finding:** trainer implementation run `49406434145` stopped at rustfmt; no Clippy or contract tests ran. All reported diffs were formatting-only in the new cache/trainer code and two new test separators.
- **Correction:** applied the stable formatter's wrapping and spacing; no algorithmic changes.
- **Next gate:** Clippy plus the 30-test contract suite, especially tiny-corpus loss reduction.


### HEART-011 — complete decoder trainer implementation — 2026-12-15

- **Forward cache:** split the model forward path into a shared internal method with optional activation capture. Ordinary inference does not clone cache tensors; training captures embedding inputs, post-attention residual states, and final hidden states.
- **Gradient composition:** `DecoderTrainer::train_step` now composes next-byte softmax gradients → output head → residual FFN → causal attention → token/position embedding scatter.
- **Optimizer integration:** added model parameter-group AdamW states for token/position embeddings, Q/K/V/output attention projections, FFN weights/biases, and vocabulary projection weights/biases.
- **Transactional update:** computes gradients first, applies updates to cloned model/optimizer state, and commits both only if every parameter group update succeeds.
- **Trainer API:** `new(model, AdamConfig)`, `loss(model, tokens)`, `train_step(model, tokens)`, and `step()`.
- **Verification:** pending dedicated CI for formatting, Clippy, invalid-input state preservation, and deterministic tiny-corpus loss reduction. No training capability is claimed until this gate passes.


### HEART-011 — consolidate concurrent trainer implementations — 2026-12-15

- **Code review finding:** a parallel implementation added a second `DecoderForwardCache` and a second `DecoderTrainer` using flattened parameter vectors, while the active implementation already had an optional cache and per-parameter-group AdamW states. Keeping both created duplicate type/function definitions.
- **Correction:** removed the duplicate flattened-vector cache/trainer block and retained one implementation: the shared `DecoderModel::forward_internal` cache plus per-parameter-group AdamW trainer with cloned-state transactional commit. The public trainer API remains compatible with the new contract tests.
- **Next:** format, Clippy, and run all 30 HEART-011 contract tests; the tiny-corpus loss-reduction test is the critical acceptance gate.


### HEART-011 — trainer integration CI formatting follow-up — 2026-12-15

- **CI finding:** the latest trainer implementation (`759fae5`) reached rustfmt but failed on formatting-only differences in `forward_internal`, cache/optimizer section separators, and AdamW update wrapping. Clippy and tests were skipped.
- **Correction:** matched stable rustfmt output in the current forward-cache/per-parameter optimizer implementation; also removed the extra test separator.
- **Architecture note:** the current trainer uses one AdamW state per parameter group and applies updates transactionally by updating cloned model/optimizer state before committing both.
- **Verification:** rerun dedicated CI; 30 contract tests, including tiny-corpus loss reduction, remain the acceptance gate.


### HEART-011 — verified end-to-end decoder training step — 2026-12-15

- **Verified dedicated CI:** run `49406865632` passed rustfmt, Clippy (`-D warnings`), and all 30 release contract tests. [Workflow](https://github.com/ahora8019/Sakura-Ai/actions/runs/49406865632)
- **Verified repository CI:** root Rust CI run `49406865396` passed formatting, Clippy, and repository tests. [Workflow](https://github.com/ahora8019/Sakura-Ai/actions/runs/49406865396)
- **End-to-end path:** training-only forward cache → next-byte CE/logit gradients → final LayerNorm/output projection → residual FFN → causal multi-head attention → token/position embedding scatter → per-parameter-group AdamW.
- **Synthetic overfit proof:** `decoder_trainer_reduces_loss_on_a_tiny_repeated_byte_corpus` passed; after 12 training updates on a deterministic alternating two-byte sequence, final loss was finite and lower than initial loss.
- **Failure safety:** `decoder_trainer_rejects_invalid_sequences_without_advancing_optimizer` passed for too-short and out-of-vocabulary sequences; optimizer step remained zero.
- **Efficiency:** regular inference calls the shared `forward_internal` with cache capture disabled, avoiding activation-cache clones. Training enables cache capture only for the current sequence.
- **Boundary:** this proves the one-block model can optimize a tiny synthetic next-byte task. It does not establish language understanding/generation, broad-corpus learning, runtime integration, or mobile performance. No checkpoint persistence, mini-batching, gradient clipping, or validation split is implemented yet.
- **Next batch:** add mini-batch/window sampling, gradient clipping, checkpoint serialization/load validation, then run a held-out byte-corpus experiment and compare against GRU-24.


### HEART-011 — integrated trainer verification and benchmark gate — 2026-12-15

- **Verified CI:** dedicated run `49406848847` completed successfully: Rust formatting, Clippy (`-D warnings`), and all 30 release contract tests passed.
- **Training proof:** the full one-block decoder trainer reduced next-byte loss on the deterministic repeated-byte fixture in 12 AdamW steps. Invalid sequences are rejected without advancing optimizer state.
- **Composed gradient path:** final output head → residual FFN → causal attention → token/position embeddings, with one AdamW state per parameter group. Model and optimizer updates are committed transactionally using cloned state.
- **Architecture accounting:** exposed `DecoderModel::parameter_count()`; default architecture has exactly 70,080 scalar parameters.
- **Benchmark gate:** added a release example measuring inference throughput and single-sequence training throughput on the CI host; workflow runs it after formatting, Clippy, and contract tests. Hosted figures are not mobile-device claims.
- **Next:** add true mini-batch gradient accumulation, versioned checkpoint save/load, then identical-hardware comparison with GRU-24. No natural-language competence or Runtime integration claim.


### HEART-011 — parameter-count test formatting correction — 2026-12-15

- **CI finding:** benchmark-gate run `49407211921` passed source/example formatting but stopped at one extra blank line before the parameter-count test. Clippy, tests, and benchmark were skipped.
- **Correction:** removed the extra test separator; no test logic changed.


### HEART-011 — first integrated trainer benchmark verified — 2026-12-15

- **Dedicated CI run:** `49407343297` succeeded end-to-end: rustfmt, Clippy (`-D warnings`), all 31 release contract tests, and release benchmark.
- **Verified contract:** default model parameter count is 70,080; tiny repeated-byte corpus loss decreases over 12 training updates; invalid sequences do not advance optimizer state.
- **Hosted-runner benchmark sample:** 256 inference calls over 32-byte input in 499.260 ms (512.76 calls/s); 32 training updates on a 33-byte sequence in 233.825 ms (136.85 updates/s). This is one hosted-runner measurement, not mobile performance and not yet a same-workload GRU comparison.
- **Next development batch:** add mini-batch gradient accumulation, then versioned checkpoint save/load with corruption/round-trip tests. After that, run an identical workload comparison against GRU-24 before considering runtime integration.


### HEART-011-PARITY — Independent NumPy forward oracle (partial)
- **Status:** Forward parity fixture implemented; gradient parity remains OPEN. This does not close or accept HEART-011-PARITY.
- **Branch:** `experiments/heart-007-gru`; no `main` changes and no merge.
- **Files added/updated:** `experiments/heart-011/oracle/transformer_reference.py`, `experiments/heart-011/tests/decoder_contract.rs`, `.github/workflows/heart-011-transformer.yml`, `experiments/heart-011/README.md`, `AGENT_WORKLOG.md`.
- **Reference design:** Independent NumPy implementation mirrors the documented SplitMix64 initialization stream and computes the full one-block decoder forward path (embeddings, LayerNorm, causal multi-head attention with one (1/\sqrt{d_k}) scale, residual, GELU FFN, final LayerNorm, vocabulary projection).
- **Fixed fixture:** seed `0x53414B555241`, 32 byte IDs generated by `32 + (i % 90)`, default context 64.
- **Oracle checksums (Python):** logit sum = 107.57818105101273; vocabulary-index-weighted sum = 12151.238180120423; squared-logit sum = 3265.25148247833; logits[0][0] = -0.22532565696006115; logits[31][255] = -0.7228856823133238.
- **Local reference verification:** Both committed Python oracle scripts were executed locally in this session: full-model forward oracle (1 test) and attention-gradient/mask oracle (2 tests) passed. Their golden values match the independently computed fixtures. Rust parity remains pending hosted CI; no Rust toolchain is available in this execution environment.
- **Acceptance boundary:** Rust contract test uses absolute tolerance 1e-5. The CI workflow now installs NumPy and runs the Python oracle before Rust formatting, Clippy, tests, and benchmark.
- **Additional independent gradient fixture:** added `experiments/heart-011/oracle/attention_reference.py`, which computes causal attention and its input/Q/K/V/O gradients independently in NumPy. Rust contract assertions compare squared norms and selected endpoint values at 1e-5 tolerance. The Python oracle also constructs a full causal probability matrix and asserts that every upper-triangle masked entry is exactly `0.0`.
- **Masked-gradient isolation:** strengthened the Rust attention contract so that, with the final query's upstream loss set to zero, its input row receives zero gradient; earlier causal queries cannot use that row as a key/value.
- **Remaining work:** Verify CI; extend independent gradient parity through the composed FFN, output head, and embedding path. Current parity is substantial but partial. Do not start HEART-012 before parity review.

### INT-001–INT-004 — Integration rebased onto current research baseline — 2026-12-15

- Created integration/int-003-current-base from the latest inspected experiments/heart-007-gru baseline (base SHA 0d6c3199993f9e05a4f4441ebbf771e0c28c4106), avoiding the earlier integration branch that had become substantially diverged.
- Ported the Core integration contracts, artifact-bound tokenizer contract, model-package verifier, bounded generation runner, HEART-009 adapter, HEART-011 model adapter, tokenizer artifact manifest, package docs, roadmap, ADR, and contract/integration tests onto the current baseline.
- Added HEART-009 and HEART-011 to the root Cargo workspace and removed their nested workspace declarations so root CI compiles and tests the actual integration packages.
- Added versioned HEART-011 checkpoint persistence to the current model source (SKH01101, context length, deterministic parameter order, little-endian f64 values, exact-size and finite-value checks), with round-trip, truncation/trailing-data, and non-finite-parameter tests.
- Verified the current baseline already contains the corrected pre-LayerNorm + residual attention-gradient finite-difference objective and the independent NumPy attention oracle; those newer research changes were preserved rather than overwritten by the older integration snapshot.
- CI run 49410122667: rustfmt passed; Clippy was running at the last check. Full workspace tests and all acceptance claims remain pending this run.
- The research branch continued to advance after the integration branch point; no rebase, merge, or force push was attempted. PR creation is deferred until the latest base comparison and CI status are reviewed.
- No changes to main or protected governance/publication/dataset modules. HEART-011 remains research-stage and unaccepted; deterministic checkpoints and forward logits do not establish trained language capability.


### INT-003 — Clean current-base PR branch — 2026-12-15

- The initial integration/int-003-current-base branch became conflicted after three upstream research commits landed during integration. No merge or rebase was attempted.
- Created integration/int-003-current-base-v2 directly from the latest experiments/heart-007-gru HEAD 5a833227ceb9aa2d628bf2ba90f61a93399c2961 and ported the reviewed integration files onto it.
- Preserved the latest upstream HEART-011 independent NumPy attention-parity tests and current worklog history; added the checkpoint persistence tests on top.
- Branch comparison is cleanly ahead 26 / behind 0 relative to the current research baseline. The first complete CI run on the prior branch passed formatting, Clippy, and workspace tests; CI for this clean branch is running.
- No merge, force push, or main-branch change. The earlier conflicted Draft PR is superseded; use the v2 branch for review.


### INT-001–INT-004 — Clean-base integration CI verified — 2026-12-15

- GitHub Actions run 49411234699 passed all repository gates on the clean-base integration branch: cargo fmt, Clippy with warnings denied, and the complete root Cargo workspace test suite.
- The branch is a clean fast-forward candidate relative to experiments/heart-007-gru at the checked base SHA; it is 28 commits ahead and 0 behind before this documentation-only verification entry.
- Draft PR #7 is the active review target. PR #5 was closed as superseded and was not merged. Neither branch was force-pushed or rebased.
- No merge or model promotion occurred. INT-003/INT-004 are implementation-verified, not model-quality accepted; HEART-011 remains research-stage pending independent training/evaluation and approval.


### INT-005 — Bounded volatile session context — 2026-12-15

- **TDD RED:** added nine contract tests before implementation. The first workspace Clippy run failed as expected because sakura_core::session_context did not yet exist; formatting passed.
- **Implementation:** added Core SessionContext, SessionTurn, TurnRole, TokenizedTurn, and TokenizedSessionContext. Each context has a stable session ID, monotonic sequence numbers, bounded turn count/content bytes, deterministic oldest-turn eviction, and explicit clear behavior.
- **Tokenizer bridge:** tokenize_recent selects newest complete turns within a caller-supplied token budget. It rejects zero budgets and budgets above the tokenizer context, and returns structured per-turn token IDs without inventing role markers or a prompt template.
- **Safety:** session context is volatile and bounded; no durable memory, semantic retrieval, user-profile memory, or EventStore reuse is claimed. Byte accounting avoids usize overflow; clearing does not reuse sequence numbers.
- **Verification:** GitHub Actions run 49412038867 passed rustfmt, Clippy with warnings denied, and the full workspace tests. The new session_context_contract suite passed 9/9.
- **Next:** add an explicit prompt-formatting contract before flattening role-separated turns into a model input; design durable user-approved memory separately with retention, deletion, provenance, and privacy rules.


### SAKURA-DELIVERY-001 — Five-stage readiness and Core hardening — 2026-12-15

- **Status:** Five-stage audit performed; two focused Core hardening changes implemented on `delivery/five-stage-readiness`; new-branch CI pending.
- **Integration baseline:** `integration/int-003-current-base-v2` at `04af4dcfa2522670610ccf711fb4cca7b4531f60`; PR #7 remains Draft and its pre-change GitHub Actions run `49412384410` passed.
- **Stage 1:** Confirmed PR #7 is 37 commits ahead / 0 behind the inspected HEART-007 base. PR #6 is an older overlapping integration line and should not be merged in parallel.
- **Stage 2 (TDD):** Added regression tests first, then implemented a configurable 1 MiB default combined request-byte cap in ProcessWorker before hex encoding/process spawn. Added portable checkpoint path validation for Windows drive/ADS syntax, invalid filename characters, controls, trailing dot/space, traversal, and reserved device names. Added tests for those cases.
- **Stage 3:** Compared the integration delivery line to `main`: 1,252 commits ahead and 3 behind. A direct PR to main would import unsuitable research history. Recommended a clean snapshot commit parented on the current main SHA after PR #7 is reviewed and accepted.
- **Stage 4:** Reconfirmed HEART-011 is untrained and not accepted as a production language model. Mini-batch training, full composed gradient parity, representative rights-cleared corpus, reproducible held-out evaluation, same-workload GRU comparison, and target-device measurements remain open.
- **Stage 5:** Process input bounds improved. Cancellation propagation, process-tree termination, OS sandboxing, typed inter-step output binding, prompt formatting, durable user-controlled memory, hardware discovery, and end-to-end execution remain open.
- **Files changed:** `crates/sakura-core/src/process_worker.rs`, `crates/sakura-core/tests/process_worker.rs`, `crates/sakura-core/src/model_package.rs`, `crates/sakura-model-adapter/tests/model_package_contract.rs`, `docs/FIVE_STAGE_DELIVERY_PLAN.md`.
- **Verification:** Existing PR #7 run `49412384410` passed before these changes. No local Cargo command was run. Do not claim new changes pass until CI on the hardening branch reports success.
- **Scope:** No merge, force-push, model promotion, or main-branch change. Product Owner approval remains required for merge/release.


### SAKURA-CORE-SESSION-001 — Bounded session identity — 2026-12-15

- **Status:** Implemented on `delivery/five-stage-readiness`; CI verification pending.
- **Test-first:** Added a regression test requiring session identifiers over 128 UTF-8 bytes to be rejected, then added the matching Core validation.
- **Reason:** Session identifiers crossing component boundaries are limited to 128 bytes by RequestEnvelope/ComponentId conventions; SessionContext previously accepted unbounded identifiers.
- **Files:** `crates/sakura-core/tests/session_context_contract.rs`, `crates/sakura-core/src/session_context.rs`, `docs/FIVE_STAGE_DELIVERY_PLAN.md`.
- **Verification:** No local Cargo run. Await hosted GitHub Actions on PR #8 before claiming the new test passes.


### SAKURA-RUNTIME-CANCEL-001 — Cooperative active-worker cancellation — 2026-12-15

- Working branch: integration/runtime-cancellation-hardening, based on the verified Core-hardening branch.
- Added a cloneable thread-safe cancellation token, Executor cancellation-aware entry point, cancellation-aware Worker extension point, and active ProcessWorker polling.
- ProcessWorker kills and waits for the direct child on cancellation. It detaches writer/reader thread handles on cancellation, timeout, and output-overflow exits so inherited pipes held by descendants cannot block the caller while waiting for EOF.
- Executor records the task as Cancelled and emits a dedicated TaskCancelled event.
- Regression coverage includes cancellation during a sleeping child process, cancellation before worker dispatch, and TaskCancelled event-store round trips.
- Latest head: 93271486228565972c868ef9ecc1773696059215.
- Verification: GitHub Actions push run 49438202217 and pull_request run 49438210772 passed formatting, Clippy with warnings denied, and full workspace tests on the exact head. No local Cargo run was performed.
- Not implemented: descendant process-tree termination, OS sandboxing, or forced interruption of arbitrary non-cooperative workers. Detached reader threads can remain until inherited pipe handles close.


### SAKURA-RUNTIME-OUTPUT-001 — Bounded text outputs between agent steps — 2026-12-15

- Working branch: integration/runtime-step-output-binding, stacked on integration/runtime-cancellation-hardening.
- Introduced StepOutput, StepOutputBinding, and Agent::output_bindings with an empty default for compatibility. Dependency edges remain scheduling constraints only; data moves only when an agent explicitly binds a producer output to a consumer input.
- Bindings are validated atomically: both step IDs must exist in the plan, producer and consumer must differ, the consumer must explicitly depend on the producer, and only one whole-input text binding is allowed per consumer.
- WorkerExecutor resolves the bound input before policy evaluation. Scheduler retains the UTF-8 output only while declared consumers need it.
- Limits: 32 KiB per bound output, 1 MiB aggregate retained output. Oversized outputs fail the producer; dependent steps fail closed through normal dependency propagation. Output references are released on consumer dispatch or when a consumer fails/cancels.
- Tests cover successful two-step dataflow, output overflow and downstream blocking, and invalid binding rejection without queue mutation.
- Verification pending: exact-head GitHub Actions format, Clippy, and full-workspace tests. No local Cargo run was performed.
- Scope boundary: bounded inter-step text only. It does not limit memory allocated by arbitrary custom workers before returning, and it does not define JSON, binary, streaming, or model-specific prompt formats.


### SAKURA-RUNTIME-OUTPUT-001 — Bounded text outputs between agent steps — 2026-12-15

- Working branch: integration/runtime-step-output-binding, stacked on integration/runtime-cancellation-hardening.
- Introduced StepOutput, StepOutputBinding, and Agent::output_bindings with an empty default for compatibility. Dependency edges remain scheduling constraints only; data moves only when an agent explicitly binds a producer output to a consumer input.
- Bindings are validated atomically: both step IDs must exist in the plan, producer and consumer must differ, the consumer must explicitly depend on the producer, and only one whole-input text binding is allowed per consumer.
- WorkerExecutor resolves the bound input before policy evaluation. Scheduler retains the UTF-8 output only while declared consumers need it.
- Limits: 32 KiB per bound output, 1 MiB aggregate retained output. Oversized outputs fail the producer; dependent steps fail closed through normal dependency propagation. Output references are released on consumer dispatch or when a consumer fails/cancels.
- Tests cover successful two-step dataflow, output overflow and downstream blocking, and invalid binding rejection without queue mutation.
- Verification pending: exact-head GitHub Actions format, Clippy, and full-workspace tests. No local Cargo run was performed.
- Scope boundary: bounded inter-step text only. It does not limit memory allocated by arbitrary custom workers before returning, and it does not define JSON, binary, streaming, or model-specific prompt formats.


### SAKURA-RUNTIME-PROMPT-001 — Explicit role-aware prompt formatting — 2026-12-15

- Added RoleMarkers and PromptTemplate as an explicit model integration contract. System, user, assistant, and tool roles each require their own non-empty marker; templates also define a turn separator and non-empty assistant generation prefix.
- PromptTemplate formats TokenizedSessionContext, encodes markers/separators/prefix with the same verified TokenizerRunner, and preserves session ID plus source sequence numbers in FormattedPrompt.
- Final token count is bounded by the requested prompt budget and tokenizer context; caller-supplied body token IDs are checked against the tokenizer vocabulary.
- Regression tests cover role distinction and order, generation-prefix placement, invalid templates, prompt-budget overflow, and zero/over-context budgets.
- No default template is asserted for HEART-011 or any other model. The selected model adapter must supply its reviewed template.
- Verification pending on the exact PR #13 head; no local Cargo run is claimed.


### HEART-011 — token-weighted mini-batch gradient accumulation — 2026-12-15

- Added `DecoderTrainer::train_batch`; all sequences are forward/backward evaluated against the same model parameters before any optimizer update.
- Gradients are weighted by the total number of predicted bytes across the batch. The optimizer is applied exactly once, and the model plus optimizer state are committed transactionally only after the full batch succeeds.
- Preserved `train_step` as the one-sequence compatibility API.
- Added tests for token-weighted loss, exactly one update, duplicate-sequence parity with `train_step`, empty input, and rollback after a later over-context sequence.
- The first CI attempts exposed formatting and one duplicate optimizer-state declaration; both were corrected before the successful verification below.
- This closes the mini-batch implementation task, not the Stage 4 model-promotion gates. The model remains untrained and still requires a rights-cleared corpus, held-out evaluation, baselines, and target-device measurements.

### HEART-011 — composed gradient parity — 2026-12-15

- Added `composed_embedding_feed_forward_and_output_gradients_match_finite_differences` to validate the complete embedding lookup → FFN → normalized output-head path.
- The numerical comparison covers all token-embedding and positional-embedding entries, FFN W1/b1/W2/b2, and output-head weights/biases.
- The HEART-011 decoder contract suite passed 40/40 tests, including the new composed parity test.
- GitHub Actions run 49442711062 passed Format, Clippy (`-D warnings`), and `cargo test --workspace` on code commit `1393e526cfc027465907646e7c1dbb1085382184`. No local Cargo run is claimed.
- Stage 4 research gates still open: rights-cleared Persian/English corpus, reproducible held-out next-token evaluation, HEART-011 vs GRU-24 baseline comparison, and target-device RAM/latency/throughput/thermal measurements.

### HEART-011 — resumable training checkpoint — 2026-12-15

- Added `DecoderTrainer::to_training_checkpoint_bytes` and `DecoderTrainer::from_training_checkpoint_bytes`.
- The versioned container stores the model-weight checkpoint, optimizer hyperparameters, both AdamW moments for all 12 parameter groups, and the shared trainer/optimizer step.
- Restore verifies the model payload, exact group lengths, finite moment values, matching per-group steps, zero-state consistency, truncation, and trailing bytes before returning a model/trainer pair.
- Added tests proving that a restored trainer produces the same next-batch loss, model parameters, step counter, and complete serialized optimizer state as uninterrupted training. Truncated, trailing, bad-magic, and non-finite-moment containers are rejected.
- GitHub Actions run 49443700508 passed Format, Clippy (`-D warnings`), and `cargo test --workspace` on code commit `cad7525cb990446727a0977035bfcce012140448`. The HEART-011 decoder contract suite passed 42/42 tests. No local Cargo run is claimed.
- Remaining persistence work is run metadata: corpus identity/license, split hashes, shuffle seed, and data-loader position. The checkpoint preserves model/optimizer state but does not independently record or reconstruct a caller-owned dataset iterator.

### HEART-011 — full decoder composed gradient parity — 2026-12-15

- Added `full_decoder_embedding_attention_ffn_and_output_gradients_match_finite_differences`.
- The independent test objective composes embedding lookup, pre-attention LayerNorm, causal multi-head attention, attention residual, FFN, final LayerNorm, and the output projection.
- Numerical gradients are compared against analytic gradients for all 12 trainable groups: token/position embeddings, WQ/WK/WV/WO, FFN W1/b1/W2/b2, and output weights/bias.
- GitHub Actions run 49444661936 passed Format, Clippy (`-D warnings`), and `cargo test --workspace` on code commit `33711ed0cf0d43f291cc8dbed65e5ce326f70c75`. The HEART-011 decoder contract suite passed 43/43 tests. No local Cargo run is claimed.
- This closes the composed backward-gradient verification gate for the current one-block architecture. It does not establish language quality; the rights-cleared corpus, data/run manifest, held-out evaluation, GRU-24 comparison, and target-device measurements remain open.


### HEART-011 — trainer-path attention gradient check — 2026-12-15

- PR #15's full composed finite-difference contract now checks all 12 trainable parameter groups, and CI run `49444661936` passed Format, Clippy, and the full workspace on code commit `33711ed0cf0d43f291cc8dbed65e5ce326f70c75`. The HEART-011 decoder contract suite passed 43/43 tests.
- PR #16 retains a focused complementary test against the shared `decoder_sequence_gradients` helper actually used by `DecoderTrainer::train_batch`, checking selected Q/K/V/O entries through the full next-byte loss.
- PR #16 also refactors `train_batch` to use that shared helper; resumable optimizer/model checkpoint support from PR #15 remains intact.
- Exact-head CI is pending for the combined PR #16 branch. No local Cargo run is claimed.
- The full numerical parity gate is covered by PR #15. Remaining Stage 4 work is real-corpus training/evaluation, a deterministic run manifest, baselines, and target-device measurements.


### HEART-011 — reproducible run manifest and combined resume checkpoint — 2026-12-15

- Added a versioned TrainingRunManifest for immutable corpus identity, license reference, corpus and ordered split SHA-256 digests, shuffle algorithm/seed, data-loader version, batch policy, epoch/cursor, and completed optimizer updates.
- Added strict validation for bounded non-empty identifiers, loader/batch versions, sample-count bounds, invalid UTF-8, unknown format versions, truncation, and trailing bytes.
- Added a combined SKR01101 run-checkpoint container that stores the existing model/AdamW checkpoint and the SKM01101 manifest together. Encoding and restore reject a mismatch between manifest.completed_steps and DecoderTrainer::step().
- Added deterministic-resume tests that restore the combined artifact and prove the next batch yields the same loss and byte-identical model/optimizer checkpoint as uninterrupted training.
- The manifest stores caller-supplied SHA-256 digests; it does not compute corpus hashes, validate license grants, or reconstruct an external data loader. Resume still requires the caller to verify the data and rebuild the declared shuffle/batch order.
- Verification: GitHub Actions run `49456933841` passed formatting, Clippy with `-D warnings`, and `cargo test --workspace` on exact code commit `e637f84bb6f685ae28b89e223a541c7fe327403f`. No local Cargo run is claimed.
- Branch: model/heart-011-run-manifest, stacked on model/heart-011-composed-gradient-parity (PR #16). No merge or main update was performed.


### HEART-011 — repeatable inference/training benchmark protocol — 2026-12-15

- Replaced the single timing sample with fixed-seed inference trials at 16/32/64 byte-token lengths: 8 warm-up requests, seven timed trials, 64 requests per trial, median/min/max latency, requests/second, and input tokens/second.
- Added training trials for 16/32/64 token sequences at batch sizes 1 and 8: one warm-up update, five independent timed trials, four updates per trial, median/min/max latency, updates/second, examples/second, and predicted target bytes/second. Initialization and warm-up are excluded from timed intervals.
- Extended the dedicated HEART-011 workflow to run for model branches and model-targeted pull requests; the benchmark output is uploaded with the workflow run.
- Documented the measurement protocol and explicitly deferred a direct HEART-011/GRU-24 comparison: HEART-011 currently performs 256-way next-byte prediction while GRU-24 performs 8-class algorithmic classification. Their current objectives are not directly comparable.
- Verification: exact-head root workspace run `49462615514` and dedicated HEART-011 release run `49462615545` both passed on `527652460fd63f796b3d02fc1d63c525368e6fc5`. This includes Format, Clippy with `-D warnings`, workspace tests, both NumPy oracles, HEART-011 contract tests, release benchmark execution, and artifact upload `16842533306`. No local Cargo run is claimed.
- Branch: model/heart-011-benchmark-protocol, based on model/heart-011-run-manifest. No merge or main update was performed.


### HEART-011 — deterministic corpus preparation and dataset-bound resume — 2026-12-15

- Added an in-memory UTF-8 corpus builder for caller-supplied documents with unique IDs and explicit corpus/license references.
- Added deterministic whole-document train/validation/test assignment using fnv1a-seeded-splitmix64-key-sort-v1; canonical corpus and split SHA-256 digests are computed from length-prefixed IDs and exact UTF-8 text bytes.
- Added bounded byte-level next-token chunks with one-byte overlap. Samples never cross document boundaries; for each document, all within-document next-byte targets are retained.
- Added dataset-bound EpochBatcher with deterministic epoch-specific shuffle, batch size/drop-last handling, cursor restoration, and rejection when corpus IDs, license references, corpus/split hashes, split algorithm/seed, loader version, or train sample count do not match the manifest.
- Upgraded run-manifest and combined run-checkpoint formats to SKM01102 and SKR01102; version 2 records both split assignment algorithm/seed and mini-batch shuffle algorithm/seed.
- Added data-pipeline tests for deterministic/order-independent splits, group isolation, byte-window coverage, manifest digests, within-epoch resume parity, epoch transition parity, drop-last/cursor validation, seed sensitivity, and same-size different-corpus rejection.
- Scope: the builder accepts documents already loaded in memory. File-backed/streaming ingestion, source provenance verification, license validation, real corpus selection/download, and actual model training remain open.
- Verification: root workspace GitHub Actions run `49464611970` and dedicated HEART-011 run `49464611929` both passed on exact code commit `35d9c4fc82ef3db2a9e2f7fdb1f95d2cef32cf3a`. Root Format/Clippy/workspace tests passed. Dedicated Format, Clippy, both NumPy oracles, 43 decoder tests, 6 manifest tests, 10 data-pipeline tests, 1 dataset-to-trainer integration test, release benchmark, and artifact upload `16844715933` all passed. No local Cargo run is claimed.
- Branch: model/heart-011-benchmark-protocol, stacked on model/heart-011-run-manifest. No merge or main update was performed.


### HEART-011 — bounded corpus ingestion and source-manifest-bound checkpoints — 2026-12-15

- Bounded local file ingestion to 2,048 documents, 16 MiB per file, and 32 MiB total corpus bytes. The loader checks all declared sizes before reading, holds the verified file handle, caps each read at one byte beyond the per-file limit, and re-checks actual aggregate bytes.
- Added a canonical SHA-256 fingerprint for the full source manifest, covering corpus ID/license and sorted records containing document ID, relative path, source URI, per-document license reference, and expected file SHA-256.
- Upgraded the run-manifest/combined-checkpoint schema to v3 (SKM01103 / SKR01103) with source_manifest_sha256. All-zero explicitly means that an in-memory dataset had no external source manifest.
- Added TrainingDataset::build_with_source_manifest_sha256; the dataset-bound batcher and progress writer now reject a checkpoint whose source-manifest fingerprint differs, even when corpus bytes and sample counts are identical.
- Updated the file-backed smoke example to compute and persist the source-manifest fingerprint through the training checkpoint.
- Added tests for canonical source-manifest hashing, sensitivity to URI/license/file digest changes, document-count and aggregate-byte limits, per-file limit, and source-manifest mismatch on resume.
- Scope remains bounded local ingestion, not streaming or remote download. Source URI/license declarations are curator assertions and are not legal verification.
- Verification: pending exact-head root workspace and dedicated HEART-011 CI. No local Cargo run is claimed.
- Branch: model/heart-011-benchmark-protocol, stacked on model/heart-011-run-manifest. No merge or main update was performed.


### HEART-011 — source-bound dataset API, split leakage defense, and held-out smoke metrics — 2026-12-15

- Added load_training_dataset(root, source_manifest, config) as the preferred file-backed entry point. It requires the dataset corpus ID/license to match the curator source manifest, computes the canonical source-manifest SHA-256, verifies source files, and builds a TrainingDataset already bound to that provenance digest.
- Added CorpusDatasetError to preserve typed source, dataset, and identity-mismatch failures across the combined loader API. Updated the smoke example to use this single entry point instead of calculating and passing a digest manually.
- Added exact duplicate UTF-8 content rejection independent of document IDs. Two identical files under different paths or IDs can no longer be assigned across train/validation/test. Near-duplicates and paraphrases are not detected and remain corpus-curation work.
- Added regression tests for source-manifest-bound dataset construction, corpus ID/license mismatch, exact duplicate-content rejection, and symlink path rejection.
- Extended the synthetic smoke run to report held-out test loss after training only; the test split is never used by the optimizer. The synthetic fixture produced 81 train samples, 9 validation samples, 18 test samples, and 21 optimizer updates. Validation loss moved from 5.815130 before training to 3.497476 after; held-out test loss after training was 3.586322. The combined model/AdamW/run-manifest checkpoint was 1,633,410 bytes.
- Verification on exact code commit cc6836d6bd7b7e9b27440e35ff8e71b892b631d8: root workspace run 49467387052 passed Format, Clippy (-D warnings), and the full workspace tests. Dedicated HEART-011 run 49467387040 passed both NumPy oracles, Format, Clippy, 13 corpus-I/O tests, 12 data-pipeline tests, 1 dataset-to-trainer integration test, 43 decoder tests, 6 run-manifest tests, end-to-end smoke training, release benchmark, and artifact upload 16845546843. No local Cargo run is claimed.
- Scope remains synthetic training only. No real rights-cleared corpus has been selected or trained on; source URI/license records are curator assertions, not independent legal verification. Streaming/remote ingestion, near-duplicate filtering, held-out real-corpus evaluation, same-task GRU-24 comparison, and target-device performance qualification remain open.
- Branch: model/heart-011-benchmark-protocol, stacked on model/heart-011-run-manifest; Draft PR #18. No merge or main update was performed.


### HEART-011 — bounded corpus file-descriptor usage — 2026-12-15

- Changed file-backed corpus preflight to inspect canonical paths and file sizes without retaining open file handles for the full manifest.
- The content pass rechecks each source path and opens one file at a time, preventing a valid manifest near the 2,048-document cap from exhausting the process file-descriptor limit.
- Existing per-file and aggregate byte caps, SHA-256 verification, UTF-8 decoding, and symlink checks remain in place.
- Verification: exact-head root workspace and dedicated HEART-011 CI pending on the updated loader. No local Cargo run is claimed.
- Branch: model/heart-011-benchmark-protocol, stacked on model/heart-011-run-manifest; Draft PR #18. No merge or main update was performed.


### HEART-011 — batch-to-optimizer progress coupling — 2026-12-15

- Added a pending-batch counter to EpochBatcher. Each batch returned by next_batch must correspond to exactly one successful DecoderTrainer optimizer update before write_progress can persist the cursor.
- write_progress now rejects a step delta that does not equal the number of pending returned batches, stale/tampered manifest state, cursor/epoch rollback, skipped epochs, and decreasing optimizer-step counters.
- A batch tail discarded by drop_last is consumed in the cursor but is not counted as a returned batch, so an epoch transition does not fabricate an optimizer update.
- Added regression coverage for step rollback, a returned batch without a matching optimizer update, stale manifest state, and drop_last epoch transition.
- Verification on exact code commit ff98b4bcd7dd2562c0c23496ab11dc76e6a3ff70: root workspace run 49469039245 passed Format, Clippy (-D warnings), and full workspace tests. Dedicated HEART-011 run 49469039222 passed both NumPy oracles, Format, Clippy, 13 corpus-I/O tests, 16 data-pipeline tests, 1 data-to-trainer integration test, 43 decoder tests, 6 run-manifest tests, synthetic file-backed smoke training, release benchmark, and artifact upload 16846501034. No local Cargo run is claimed.
- Scope remains synthetic training only; rights-cleared corpus training, streaming/remote ingestion, near-duplicate filtering, target-device qualification, and runtime integration remain open.
- Branch: model/heart-011-benchmark-protocol, stacked on model/heart-011-run-manifest; Draft PR #18. No merge or main update was performed.


### HEART-011 — canonical HEART-009 byte-tokenizer compatibility gate — 2026-12-15

- Added HEART-009 as a HEART-011 dev dependency and loaded the canonical artifact at artifacts/tokenizers/heart009-byte-only-v1.json in a dedicated integration test.
- Verified exact artifact metadata and SHA-256 c6b6937129e72e5cca1469357744139c91dd96205a0d922fd810dd3c1d7fa99c: format v1, vocabulary 256, zero merges, no special tokens, utf8-byte-bpe-v1 profile.
- Tested exact raw UTF-8 byte IDs and lossless round-trip with NUL, Persian, English, emoji, and a combining mark; sent the resulting byte IDs into DecoderModel and verified the 256-logit output shape.
- Added a real merged-BPE test: the HEART-009 tokenizer emits an ID >=256, and HEART-011 rejects that token with TokenOutOfRange.
- Verification on exact code commit 46dbdbac21f34751a1554ffdc6d5fb3b6d257c26: root workspace run 49470289244 passed Format, Clippy (-D warnings), and full workspace tests. Dedicated HEART-011 run 49470289265 passed both NumPy oracles, Format, Clippy, all contract tests, synthetic file-backed smoke training, release benchmark, and artifact upload 16846267201. Dedicated suites include 13 corpus-I/O tests, 16 data-pipeline tests, 1 dataset-to-trainer integration test, 43 decoder tests, 6 run-manifest tests, and 2 tokenizer-compatibility tests. No local Cargo run is claimed.
- This pins the existing byte-only tokenizer contract only. Merged BPE vocabularies are incompatible with the current decoder. No real corpus or language-quality claim is included.
- Branch: model/heart-011-benchmark-protocol, stacked on model/heart-011-run-manifest; Draft PR #18. No merge or main update was performed.


### HEART-011 — tokenizer identity pinned in run manifest v4 — 2026-12-15

- Added mandatory tokenizer_id, tokenizer_profile, and tokenizer_sha256 fields to the run manifest. The exact canonical HEART-009 byte-only artifact identity is heart009.byte-only.v1 / utf8-byte-bpe-v1 / c6b6937129e72e5cca1469357744139c91dd96205a0d922fd810dd3c1d7fa99c.
- Upgraded the run-manifest and combined run-checkpoint magic to SKM01104 / SKR01104. The decoder rejects blank tokenizer ID/profile and zero tokenizer digests; v3 checkpoints are not silently interpreted as v4.
- TrainingDataset::run_manifest writes the pinned tokenizer identity, and dataset-bound batcher creation/progress writes reject identity mismatches. A regression test mutates the artifact digest and verifies resume is rejected.
- Extended the canonical artifact compatibility test to compare actual serialized bytes against the model's pinned tokenizer SHA-256.
- Verification on exact code commit daa42b10941e49d4acd3cef8568553729c21b4ad: root workspace run 49471746727 passed Format, Clippy (-D warnings), and full workspace tests. Dedicated HEART-011 run 49471746574 passed NumPy oracles, Format, Clippy, contract tests, synthetic file-backed smoke training, release benchmark, and artifact upload 16847900768. Dedicated suites include 13 corpus-I/O tests, 17 data-pipeline tests, 1 dataset-to-trainer integration test, 43 decoder tests, 6 run-manifest tests, and 2 tokenizer-compatibility tests. No local Cargo run is claimed.
- This binds the current byte-only tokenizer implementation; no real rights-cleared corpus or natural-language quality claim is made.
- Branch: model/heart-011-benchmark-protocol, stacked on model/heart-011-run-manifest; Draft PR #18. No merge or main update was performed.


### HEART-011 — canonical tokenizer identity enforced by run manifest v4 — 2026-12-15

- Strengthened TrainingRunManifest::validate to require the exact canonical HEART-009 byte-only tokenizer ID, preprocessing profile, and SHA-256, not merely non-empty tokenizer fields. This prevents direct checkpoint encoding with a different tokenizer, even when a caller bypasses the dataset batcher.
- Added regression cases for a noncanonical but non-empty tokenizer ID, profile, and non-matching non-zero digest.
- Verification on exact PR head 54784c264ae3de34275fb233274c9d1534502dca: root workspace run 49472522236 passed Format, Clippy (-D warnings), and the full workspace test suite. Dedicated HEART-011 run 49472522234 passed both NumPy oracles, Format, Clippy, all contract tests, file-backed synthetic smoke training, release benchmark, and artifact upload 16846533988. Suites: 13 corpus-I/O, 17 data-pipeline, 1 dataset-to-trainer integration, 43 decoder, 6 run-manifest, and 2 tokenizer-compatibility tests.
- Synthetic smoke result on that exact head: 21 optimizer updates; validation loss 5.815130 -> 3.497476; post-training held-out test loss 3.586322; combined checkpoint 1,633,487 bytes. No real-corpus language-quality conclusion is drawn.
- Draft PR #18 remains stacked on model/heart-011-run-manifest. No merge or main update was performed.


### HEART-011 — deterministic curator overlap review — 2026-12-15

- **Status:** Implemented and CI-verified on `model/heart-011-corpus-review`; a follow-up pair-comparison budget hardening is in progress.
- **Test-first:** Added `tests/corpus_review.rs` before the implementation, covering Arabic/Persian character normalization, copied passages embedded in longer documents, stable input-order-independent output, unrelated text, high-frequency boilerplate, invalid settings, and explicit budget rejection.
- **Implementation:** Added `audit_near_duplicate_documents` to `experiments/heart-011/src/data.rs`. It uses deterministic SHA-256 word-shingle fingerprints, a Jaccard score plus smaller-side coverage to catch embedded passages, stable ID ordering, and a document-frequency cap to suppress corpus-wide boilerplate.
- **Normalization:** Lowercase, common Arabic-to-Persian letter mappings, selected combining-mark removal, and punctuation/whitespace token boundaries. Source document contents remain unchanged.
- **Resource bounds:** 2,048 documents, 32 MiB total text, 8,192 distinct shingles per document, 250,000 total distinct shingles, and 2,000,000 document-pair updates. Exceeding a bound returns a typed error.
- **Review boundary:** Candidate generation only. It does not prove licensing/provenance, detect semantic paraphrases or translations, or automatically reject/quarantine documents. A human curator must review candidates before dataset construction.
- **Files:** `experiments/heart-011/src/data.rs`, `experiments/heart-011/tests/corpus_review.rs`, `docs/HEART_011_DATA_PIPELINE.md`, `experiments/heart-011/README.md`, and this worklog.
- **Branch:** `model/heart-011-corpus-review`, based on `model/heart-011-benchmark-protocol` at `807dcc8fd6d14bba168515d758f4a02e9be165fe`. No merge, model promotion, or `main` change.
- **Verification:** Exact branch head `2fc214138a66bb800c7968f76d745a1d9fac527c` passed root CI run `49557319323` (formatting, Clippy, full workspace tests) and dedicated HEART-011 run `49557319185` (both NumPy oracles, formatting, Clippy, all contract suites including 7 corpus-review tests, synthetic file-backed smoke training, release benchmark, and artifact upload). No local Cargo run is claimed.


### HEART-011 — bounded corpus audit pair-comparison work — 2026-12-15

- Added `MAX_REVIEW_PAIR_UPDATES = 2,000,000` to cap the total inverted-index pair increments, complementing the existing document, input-byte, per-document-shingle, and total-shingle bounds.
- Added a regression test with 64 documents sharing many shingles; the audit must return `SimilarityBudgetExceeded` rather than perform unbounded pairwise work.
- **Status:** Implemented and CI-verified on `model/heart-011-corpus-review`.
- **Verification:** Exact branch head `2fc214138a66bb800c7968f76d745a1d9fac527c` passed root run `49557319323` and dedicated HEART-011 run `49557319185`. The 64-document stress test confirms the pair-update cap returns `SimilarityBudgetExceeded` at its configured budget.


### HEART-011 — reviewed corpus path and group-aware held-out splits — 2026-12-15

- **Curator record:** Added strict, deterministic `SKV01101` review serialization with checksum verification, bounded fields/decision count, canonical candidate-pair ordering, and explicit `KeepBoth` or `QuarantineDocument` decisions. The review is bound to the exact similarity-audit digest.
- **Stale-review protection:** `CuratedCorpus::apply_near_duplicate_review` reruns the audit against current source documents, rejects stale source/audit hashes, requires one decision per candidate, rejects decisions outside a reported pair, and rejects cross-pair KeepBoth/quarantine contradictions. Quarantine is applied before split construction; post-review document mutation is rejected.
- **File-backed reviewed loader:** Added `corpus_io::load_reviewed_training_dataset`. It validates source-manifest identity and exact file checksums, reloads the files, reruns the audit, applies the matching decision artifact, and then builds the training dataset. The version-5 `SKM01105`/`SKR01105` manifest/checkpoint keeps `source_manifest_sha256` and `curation_review_sha256` independently bound.
- **Leakage protection:** A failing regression test reproduced the prior leak (one KeepBoth candidate in train and its partner in test). KeepBoth decisions now form undirected connected components; every transitive component is assigned indivisibly to train, validation, or test. Quarantined documents are removed before grouping. Reviewed corpora with fewer than three independent split groups are rejected.
- **Compatibility:** Bumped `SPLIT_ALGORITHM` to `fnv1a-seeded-splitmix64-group-key-sort-v2` and `DATA_LOADER_VERSION` to 2. Unreviewed documents are singleton groups and retain the prior deterministic assignment. Version-1 loader/split state is rejected by the dataset-bound batcher.
- **Regression coverage:** Added review serialization/corruption, stale input, complete-decision, quarantine, conflict, post-review mutation, KeepBoth same-split, transitive grouping, insufficient independent groups, and file-backed reviewed train/resume checks.
- **Synthetic reviewed smoke result:** One near-duplicate candidate was identified and `b-near-copy` was quarantined; train/validation/test contained 6/3/3 byte samples; the fixture completed 3 optimizer updates; validation loss changed from 5.98827987 to 5.54123915 nats/byte; held-out test loss was 5.25171587 nats/byte; combined checkpoint resume was verified. These are pipeline diagnostics on synthetic data, not language-quality evidence.
- **Verification on exact branch head `85b1b3cc36e2634a70208530d465703ad8952fcf`:**
  - Root `Rust CI` run `49565968215` passed formatting, Clippy, and full workspace tests.
  - Dedicated `HEART-011 Decoder Transformer` run `49565968448` passed both NumPy oracles, formatting, Clippy, all contract tests, baseline and reviewed-corpus training smoke runs, release benchmark, and benchmark artifact upload.
  - HEART-011 suite counts: 18 corpus-I/O, 12 curator-corpus, 7 lexical-audit, 17 data-pipeline, 1 data-training integration, 43 decoder, 1 reviewed-training integration, 6 run-manifest, and 2 tokenizer compatibility tests (107 total).
- **Remaining boundaries:** No rights-cleared real corpus was added or evaluated. Reviewer ID remains attribution metadata, not authenticated identity/signature. Source URIs and license strings remain caller assertions; legal rights, consent, and provenance authentication are not proved here. Semantic paraphrase/translation detection and natural-language capability evaluation remain open.
- **Branch/PR:** `model/heart-011-corpus-review`, Draft PR #19 stacked on Draft PR #18 (`model/heart-011-benchmark-protocol`). No merge, model promotion, or change to `main`.


### HEART-011 — seeded top-k decoding and bounded generation — 2026-12-15

- Added `GenerationConfig` and `DecoderModel::generate_sampled` with finite-positive temperature validation, bounded top-k selection, stable softmax, deterministic tie-breaking, and seeded SplitMix64 sampling.
- Preserved greedy decoding; top-k=1 is tested to match greedy output exactly.
- Added a shared `MAX_GENERATION_TOKENS = 1024` limit. Oversized requests return typed `GenerationLimitExceeded` before output allocation.
- Both decoding paths initialize from only the final configured context window and keep the working sequence bounded to that window as bytes are generated.
- Added regression tests for replay, invalid settings/prompts, vocabulary bounds, zero-token prompts, and output-cap enforcement.
- Verification: exact code head `7233bf356898530dbf13727f5715d797bfb0ad3b` passed root Rust CI run `49565876204` and dedicated HEART-011 run `49565874057`.
- Branch: `model/heart-011-sampling`, stacked on PR #19. No merge, model promotion, or change to `main`.


### HEART-011 — safe UTF-8 text-facing generation — 2026-12-15

- Added `generate_text_greedy` and `generate_text_sampled` wrappers that encode Rust string prompts as the exact UTF-8 byte IDs used by HEART-011 and return only the generated suffix.
- The combined prompt and continuation are validated through Rust's UTF-8 decoder; malformed generated bytes return the typed `InvalidUtf8Output` error, with no lossy replacement.
- Kept the raw byte-token APIs intact for lower-level callers.
- Added deterministic internal tests for Persian/emoji and Japanese prompts, valid ASCII continuations, sampled top-k=1 output, and invalid-byte rejection.
- Corrected the Forward non-finite output error classification to `InvalidLogits` and added a regression test with a corrupted output projection.
- The text API encodes only the active context window and validates the generated UTF-8 suffix without duplicating the full prompt.
- Verification on exact code head `c11a20d2701b2de48e69928c99634df24571b02f`: root Rust CI run `49568506959` and dedicated HEART-011 run `49568506902` both passed. The dedicated workflow includes both NumPy oracles, Format, Clippy, all contract/integration suites, synthetic and reviewed-corpus smoke training/checkpoint verification, release benchmark, and artifact upload.


### HEART-011 — bounded text prompt encoding — 2026-12-15

- Refined `generate_text_greedy` and `generate_text_sampled` to copy only the final `context_length` bytes of the caller's valid `&str` into the model token buffer.
- Decode only the generated byte suffix as UTF-8. This is equivalent to validating the concatenated prompt/continuation because a valid Rust `&str` always ends at a Unicode code-point boundary.
- Added a long-prompt regression test (10,000 repeated multibyte characters) to exercise text inference beyond the model context window.
- Verification on exact code head `c11a20d2701b2de48e69928c99634df24571b02f`: root Rust CI run `49568506959` and dedicated HEART-011 run `49568506902` both passed. The long-prompt regression is included in the HEART-011 contract-test step.


### HEART-011 — top-p nucleus sampling — 2026-12-15

- Extended `GenerationConfig` with `top_p`, a finite cumulative-probability threshold in (0, 1], defaulting to 1.0 so top-k behavior remains the default.
- Added deterministic nucleus filtering after temperature scaling and top-k truncation. The shortest high-probability prefix reaching the threshold is retained, including the crossing token.
- Preserved seeded SplitMix64 generation, stable-softmax weights, deterministic lower-token-ID tie-breaking, UTF-8 output helpers, the 1,024-token generation cap, and active-context memory bound.
- Added tests for invalid top-p values, deterministic output, top-p=1 retaining the complete top-k candidate mass, and a tiny nucleus collapsing to greedy output.
- Updated generation API, README, and benchmark protocol documentation. This is decoding-only functionality, not model training or a language-quality claim.
- Verification: pending on `model/heart-011-nucleus-sampling-v2`.


### HEART-011 — UTF-8-constrained text generation — 2026-12-15

- Reworked `generate_text_greedy` and `generate_text_sampled` to enforce valid UTF-8 during token selection instead of generating arbitrary bytes and rejecting the completed suffix afterward.
- Added a bounded prefix-state validator for UTF-8 lead bytes, continuation bytes, overlong encodings, surrogate ranges, maximum code point, and incomplete sequences.
- A partial code point is accepted only when the remaining token budget is sufficient to complete it; this prevents a final truncated character.
- Greedy decoding masks invalid candidates before argmax. Sampled decoding masks invalid candidates before top-k/top-p so candidate probabilities are normalized over valid UTF-8 transitions.
- Preserved unrestricted raw-byte APIs, deterministic tie-breaking, seeded sampling, and generation/context bounds.
- Added regression coverage for invalid lead/continuation bytes, multibyte completion, insufficient output budget, raw-byte compatibility, greedy fallback, and sampled validity.
- Verification: pending on `model/heart-011-utf8-constrained-generation`.


### HEART-011 — UTF-8-constrained text generation — verified — 2026-12-15

- String-facing greedy and sampled generation now mask invalid UTF-8 transitions before selecting each byte. The raw byte-token APIs remain unrestricted and unchanged.
- The incremental validator holds at most the unfinished suffix of one Unicode scalar value, rejects malformed lead/continuation combinations (including overlong, surrogate, and out-of-range forms), and permits a partial character only when the remaining output-token budget can complete it.
- Sampled decoding filters candidates before top-k and top-p, so the probability mass is renormalized over valid next-byte choices.
- Regression tests cover UTF-8 prefix state/budget handling, greedy fallback from a high-scoring invalid byte, sampled masking before top-k, complete four-byte scalar generation, insufficient final budget, raw-byte compatibility, and long prompts.
- **Verification on exact code commit `f144d82f2ded9ffd1147d4f81e33759738abed4b`:** root Rust CI run `49574729940` passed formatting, Clippy, and the full workspace test suite. Dedicated HEART-011 run `49574729842` passed both NumPy oracles, formatting, Clippy, all contract suites, synthetic training, reviewed-corpus training/checkpoint smoke run, release benchmark, and artifact upload.
- Scope: text-facing inference only. No model weights, training data, or `main` branch changes.
- Branch/PR: `model/heart-011-utf8-constrained-generation`, Draft PR #22, stacked on Draft PR #21. No merge or model promotion.
