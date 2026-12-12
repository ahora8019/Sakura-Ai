# Sakura AI — Agent Worklog

This file preserves concise, factual project continuity across agents and sessions. New entries are appended; do not erase prior history.

## Current project state

- Repository: `ahora8019/Sakura-Ai`
- Default branch: `main`
- Active foundation branch: `foundation/architecture-v0.1`
- Visibility: Private
- Current milestone: F2 — Rust foundation (in progress; runtime and worker integration are being built ahead of model training).
- Implementation status: Rust core includes policy, Tool/Agent contracts, validated runtime config, task lifecycle, bounded scheduler, synchronous worker executor, structured event-sink interfaces, fail-closed trajectory eligibility, deterministic/incremental dataset pipelines, trusted publication adapter, and persisted dataset quality decisions. No tokenizer, model, or training loop exists yet.
- Provisional backend candidate: Burn 0.22.x + Flex CPU; Candle remains the principal alternative; no production backend decision is approved.
- Product direction: Rust-first, Linux primary, Windows secondary, project-owned model weights trained from random initialization.
- Specialist scope: software engineering, project management, cybersecurity, digital art, animation, Blender/3D production, video editing, game intelligence, and modality-specific creative media generation.
- Autonomy direction: owner-governed product preferences; no hidden third-party provider policy veto; execute allowed and feasible requests and report actual blockers accurately.
- Adult-oriented creative profile: requested as a future, adult-only capability; not implemented or approved for release. Age assurance, adult fictional subjects, consent/rights protections, and applicable-law review are prerequisites.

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
- **Files added:** crates/sakura-core/src/dataset.rs, crates/sakura-core/tests/dataset_builder.rs.
- **Files updated:** crates/sakura-core/Cargo.toml, crates/sakura-core/src/lib.rs, README.md, docs/ROADMAP.md, docs/LEARNING_ARCHITECTURE.md, docs/ARCHITECTURE.md, AGENT_WORKLOG.md.
- **Dependencies:** serde (derive), serde_json, and sha2 0.10. No ML framework or training backend was added.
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


### SAKURA-RESEARCH-002 — F1 mobile feasibility update
- **Status:** Research update committed; hardware-specific validation remains blocked.
- **Branch:** `research/f1-feasibility`, cut from `9813ecc86ac33f79839db4a84492daaebab7fd72`.
- **Files:** Updated `docs/research/RUST_ML_BACKEND_RESEARCH.md`; updated this worklog.
- **Findings:** No confirmed desktop/laptop, discrete GPU, or training server is available in the current project context. The reported development environment is mobile-first with Termux, but the exact device-to-runtime mapping and hardware inventory are not verified. A previously discussed PC specification was hypothetical; the earlier Redmi 13C reference is not treated as a confirmed training target.
- **Backend direction:** Burn 0.22.x + Flex remains the first candidate for a CPU-only smoke test. Candle remains the alternative. Candle's Metal build path is macOS-only; it is not an option for a Linux/Android Termux process.
- **Compute envelope:** Added first-order FP32 Adam state estimates (16 bytes/parameter, excluding activations and runtime overhead) and a conservative first-run target of 100k–1M parameters, sequence 64–128, batch 1–4. These are planning figures, not measured memory or speed.
- **Data:** First training-loop proof uses deterministic Sakura-generated toy text. External sources remain gated by item-level license and provenance review; Project Gutenberg rights can vary by item and jurisdiction.
- **Checks:** Documentation reviewed against current Burn, Candle, and Project Gutenberg primary sources. No build/test/benchmark was run because no verified target machine is available.
- **Roadmap:** F1 remains open. Hardware inventory and target-specific compute validation are not complete; the framework comparison and first experiment specification are documented.
- **Next action:** Confirm the exact Termux device/OS/ABI and capture CPU, RAM-available, and free-storage measurements. Then run a Burn Flex compile/tensor/autodiff smoke test before selecting a backend or estimating training time.


### SAKURA-RESEARCH-003 — Redmi 13C 8 GB target confirmation
- **Status:** Target device nominated; device-specific validation remains pending.
- **Branch:** `research/f1-feasibility`
- **Product Owner confirmation:** Xiaomi Redmi 13C with 8 GB RAM is the intended first mobile test target.
- **Still unknown:** 4G vs 5G variant, exact SoC, Android version, whether Termux is installed and usable on this device, ABI, process-available RAM, free storage, and Rust/Cargo toolchain availability.
- **Technical boundary:** 8 GB installed RAM is not 8 GB available to the training process. Android, background apps, native build tools, compiler/linker, and framework allocations consume additional memory and storage. No training-size or speed guarantee is made from installed RAM alone.
- **Plan:** Confirm the 4G/5G variant and collect device diagnostics from Termux before choosing build features or running Burn Flex. Keep the first test CPU-only, short, and disposable; monitor temperature, battery, peak memory, build artifact size, and execution time.
- **No execution claim:** No on-device build, benchmark, or training run has been performed yet.
- **Next action:** Ask the Product Owner to confirm whether the phone is Redmi 13C 4G or 5G; then provide a read-only Termux inventory command and use its output to validate the Rust target/toolchain.


### SAKURA-RESEARCH-004 — Redmi 13C 4G hardware profile
- **Status:** 4G variant confirmed by Product Owner; runtime inventory pending.
- **Branch:** `research/f1-feasibility`
- **Confirmed device:** Xiaomi Redmi 13C 4G, 8 GB RAM.
- **Vendor specifications checked:** MediaTek Helio G85; 2× Cortex-A75 up to 2.0 GHz + 6× Cortex-A55 up to 1.8 GHz; Mali-G52 MC2 GPU; LPDDR4X RAM; eMMC 5.1 storage. Source: Xiaomi official Redmi 13C specifications and support FAQ.
- **Engineering implication:** First experiment remains CPU-only using Burn Flex. The presence of Mali-G52 does not establish that a supported Burn GPU backend is usable from this Android/Termux environment.
- **Still unknown:** Exact Android/MIUI/HyperOS version, Termux installation/state, runtime ABI, free RAM, free storage, Rust/Cargo versions, and build tools.
- **Next action:** Obtain a read-only Termux diagnostic snapshot before installing dependencies or compiling. Do not assume the environment is already available on this phone.
- **Verification:** Research and worklog changes fetched back from GitHub. Documentation only; no device build, benchmark, or training run.


### SAKURA-PLAN-001 — Post-foundation implementation sequence
- **Status:** Plan documented; implementation milestones not started by this entry.
- **Branch:** `research/f1-feasibility`
- **Files added:** `docs/IMPLEMENTATION_SEQUENCE.md`.
- **Files updated:** `docs/ROADMAP.md`, `AGENT_WORKLOG.md`.
- **Audit basis:** Read `AGENTS.md`, `docs/MASTER_SPEC.md`, `docs/ARCHITECTURE.md`, `docs/ROADMAP.md`, `docs/LEARNING_ARCHITECTURE.md`, `docs/research/RUST_ML_BACKEND_RESEARCH.md`, and current workspace manifests from this branch.
- **Findings:** F2 still has open shared error/logging/versioning conventions and an unresolved Windows support scope. L0 still trusts callers to supply reviewed/redacted content and production ingestion remains blocked on host identity/key/time/security controls. F3 tokenizer, F3.5 model/training contracts, model implementation, training loop, checkpointing, and inference remain future work.
- **Sequencing decision:** Close portable F2/L0 contracts, specify and test the multilingual tokenizer, and define backend-neutral tiny-model/checkpoint contracts before the first Redmi 13C 4G validation. Run the short Android Rust + CPU tensor/autodiff compatibility gate before framework-specific neural implementation or training.
- **Safety boundary:** No main changes, merge, PR, production ingestion, external training corpus, paid infrastructure, or model-weight adoption. No device build or benchmark was run.
- **Verification:** Documentation changes are to be fetched back from GitHub. No executable tests are applicable to this documentation-only plan.
- **Next task:** SAKURA-F2-C-001 — audit Core error, logging, and artifact-versioning conventions; propose the smallest tested implementation plan before changing behavior.

### SAKURA-F2-C-001 — Core error contract (initial batch)
- **Status:** In progress; foundational error contract implemented and CI-verified. Remaining Core error types, logging/redaction, and artifact-versioning conventions are still open.
- **Branch:** `research/f1-feasibility`
- **Files changed:** `.github/workflows/ci.yml`; `crates/sakura-core/src/config.rs`; `task.rs`; `event_store.rs`; `dataset_store.rs`; `dataset.rs`; `scheduler.rs`; `executor.rs`; `learning.rs`; `crates/sakura-core/tests/core_error_contract.rs`; `crates/sakura-core/tests/process_worker.rs`; `docs/ARCHITECTURE.md`.
- **Decision:** Do not add a custom error trait or dependency. Keep each existing stable `code()` and standardize the first foundational error batch with `Display` and `std::error::Error`. Public `Display` emits only the stable code. `SchedulerError::source()` exposes its retained `ConfigError` and `TaskError` causes. Do not invent source chaining when the underlying I/O error has not been retained.
- **TDD:** Added `core_error_contract.rs` first. The initial compile gate failed because the selected types lacked `Display`/`Error` and SchedulerError lacked source chaining (expected RED evidence). Implemented the minimal traits. Clippy then identified that two implementations were placed after test modules; moved them before the test modules.
- **Regression fixture correction:** The full suite exposed an existing malformed-process-worker fixture that exited without reading stdin, racing the parent writer and producing `worker_process.stdin_failed` instead of testing malformed response decoding. The fixture now consumes its request before emitting malformed output; production ProcessWorker behavior was not changed.
- **CI:** Enabled push checks for `research/**` so this working branch is actually covered. GitHub Actions run #419 (ID `49018340808`) on commit `9c64b476b635a05ab6b55380d0dd5cd4f7d9edd6` passed formatting, Clippy with warnings denied, and the full workspace suite: **162 passed, 0 failed**.
- **Verification boundary:** Checks ran in GitHub Actions; no local Rust toolchain or on-device build was used. No dependencies were added. `main` was not modified; no merge or PR was created.
- **Next action:** Finish the audit and standardize remaining public Core error types and nested causes; then specify structured logging/redaction and artifact schema/version compatibility.

### SAKURA-F2-C-001 — Core error contract closeout
- **Status:** Completed and CI-verified on `research/f1-feasibility`.
- **Scope completed:** Audited all public Core error types and standardized all 19 with stable `code()`, `Display`, and `std::error::Error`. Added stable codes to previously uncoded `LearningError`, `ReviewerAuthError`, `ProvenanceResolutionError`, and `SourceAuthorityError`; added the `ToolError` code contract and standard error traits to `WorkerFailure`.
- **Source chaining:** Added typed `Error::source()` for `SchedulerError`, `AuthorityStoreError`, `DatasetImportError`, `DatasetQualityError`, and `TrustedPublicationError`, only where nested typed causes are retained.
- **Security/display rule:** Generic `Display` output is the stable error code. Diagnostic accessors remain explicit; arbitrary error messages, filesystem paths, prompt/tool payloads, and secrets are not folded into generic display text.
- **Verification:** GitHub Actions run #424 (ID `49018816406`) on implementation commit `344038f9b65c11e893ef62aa9d5a67cc5ce1c3c7` passed `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, and `cargo test --workspace`: **163 passed, 0 failed** across 20 test targets. The dedicated `core_error_contract` integration tests cover standard traits, stable display codes, and nested source chains.
- **Dependencies:** No new crates or custom error abstraction added.
- **Repository boundary:** All work remained on `research/f1-feasibility`; `main` was not modified. No merge or PR was created.
- **Next task:** `SAKURA-F2-C-002` — define structured logging/tracing and redaction rules, then implement the smallest backend-neutral contract with tests. Artifact/schema versioning and Windows support scope remain open for F2-C.


### SAKURA-F2-C-002 — Structured logging and redaction (TDD start)
- **Status:** In progress; test-first contract committed, implementation and CI verification pending.
- **Branch:** `research/f1-feasibility`
- **Test-first commit:** `2b9e06535e256858a7fa974ea56c07dbcaa457b7` adds `crates/sakura-core/tests/structured_logging.rs`.
- **Design direction:** Keep logging backend-neutral and dependency-free. Structured records will contain a stable event code and typed numeric/boolean fields only; free-form strings, prompts, tool inputs/outputs, secrets, and arbitrary diagnostic messages are not valid field values. Apply the configured `LogLevel` threshold before forwarding records to a sink.
- **TDD:** The new integration tests specify typed-field construction, in-memory sink delivery, configured severity filtering, and deterministic level ordering. The tests are expected to fail to compile until the public logging contract is implemented; no implementation has been added yet.
- **Verification boundary:** No local Cargo toolchain is available in this workflow. GitHub Actions status for the test-first commit has not yet been returned; do not claim a RED CI run until a failed run is observed.
- **Next action:** Implement the smallest safe contract in a dedicated Core module, export it, run formatting/Clippy/full workspace tests through GitHub Actions, and document the distinction between sanitized telemetry and the existing payload-bearing RuntimeEvent audit stream.


- **Implementation:** Added `crates/sakura-core/src/structured_logging.rs` with `StructuredLogRecord`, scalar-only `StructuredLogValue`, `StructuredLogSink`, `InMemoryStructuredLogSink`, stable severity ordering, and threshold-filtered emission. Exported the contract from `sakura-core`. No dependency or exporter was added.
- **Privacy boundary:** The new telemetry record cannot hold arbitrary string values, prompt/tool payloads, secrets, or free-form diagnostics. Documented that existing `RuntimeEvent`/`FileEventStore` still retain free-form detail and are a separate audit stream; they are not automatically redacted and must not be forwarded to general-purpose logs without a reviewed adapter.
- **Files changed:** `crates/sakura-core/src/structured_logging.rs`; `crates/sakura-core/src/lib.rs`; `crates/sakura-core/tests/structured_logging.rs`; `docs/ARCHITECTURE.md`; `AGENT_WORKLOG.md`.
- **Verification:** Test-first commit `2b9e06535e256858a7fa974ea56c07dbcaa457b7` triggered GitHub Actions run #426 (ID `49019474810`), which failed at the formatting gate before Clippy/tests; this is not valid behavioral RED evidence. A formatting correction and implementation were then committed. CI for implementation commit `a3384f93ef9a1be12374e6a721ca05c59ab7a7c7` has not yet been returned by the workflow API; formatting, Clippy, and tests are therefore **not yet verified**.
- **Next action:** Obtain the implementation commit's CI result; fix any formatter/lint/test failures, then verify all updated files by fetching them back. Keep the existing payload-bearing event store out of generic telemetry until a separately reviewed migration/redaction design exists.


- **SAKURA-F2-C-002 CI update:** The initial test-first run #426 (ID `49019474810`) and subsequent runs #429–#432 failed only at `cargo fmt --all -- --check`; the workflow logs identified import ordering and one assertion line-wrap mismatch in `structured_logging.rs`. Both formatting issues were corrected. GitHub Actions run #433 (ID `49019676376`) on formatting-fix commit `c53d1546fc325a5b5cceb4c247f95d4e0cb036d7` has passed formatting and Clippy with warnings denied; `cargo test --workspace` is still running. No test-pass claim is made until the run completes.


- **SAKURA-F2-C-002 final verification:** GitHub Actions run #433 (ID `49019676376`) completed successfully on implementation/test commit `c53d1546fc325a5b5cceb4c247f95d4e0cb036d7`: `cargo fmt --all -- --check` passed; `cargo clippy --workspace --all-targets -- -D warnings` passed; `cargo test --workspace` passed **167 tests, 0 failed, across 21 test targets** (including doc-tests). The four `structured_logging` integration tests passed. No local Cargo run or Android build was performed.
- **Milestone status:** The backend-neutral scalar-only telemetry contract is implemented and CI-verified. This does not yet retrofit/redact `RuntimeEvent` or `FileEventStore`, add a tracing exporter, or define the persisted artifact versioning policy. Those remain explicit follow-up work.


### SAKURA-F2-C-003 — Persisted event-log versioning (TDD start)
- **Status:** In progress; compatibility tests committed before implementation.
- **Branch:** `research/f1-feasibility`
- **Test-first commit:** `b8311191f4ae9b64692a8132be5d16d4095d2da3` extends `crates/sakura-core/tests/event_store.rs`.
- **Format decision under test:** Use an explicit per-record version prefix for new writes: `1|sequence|kind|hex(task_id)|hex(detail)`. Continue reading the existing four-field versionless legacy records as version 0. Permit mixed legacy/v1 files so opening an existing log and appending does not require an unsafe in-place rewrite. Reject unknown future versions with a stable `event_store.unsupported_version` error.
- **TDD cases:** New writes are versioned and recoverable; legacy records remain readable; a legacy log can accept a new versioned record and reopen correctly; unknown future versions fail closed.
- **Verification:** CI for the test-first commit has not yet been returned. No implementation or test-pass claim is made at this point.
- **Next action:** Implement the minimal backward-compatible decoder/writer, add the unsupported-version error code, run formatting/Clippy/full workspace tests, and document the persisted format contract.


- **Implementation update — SAKURA-F2-C-003:** Updated `FileEventStore` so all new appends use explicit record version 1 (`1|sequence|kind|hex(task_id)|hex(detail)`). The decoder continues accepting legacy four-field version-0 records and supports mixed legacy/v1 files; unknown explicit versions return `event_store.unsupported_version`. Added no automatic rewrite/migration, preserving existing event files. Updated the architecture document with the compatibility contract.
- **Files changed:** `crates/sakura-core/src/event_store.rs`; `crates/sakura-core/tests/event_store.rs`; `docs/ARCHITECTURE.md`; `AGENT_WORKLOG.md`.
- **Verification update:** Test-first run #436 and implementation run #438 stopped at formatting only; formatter corrections were applied. Run #442 (ID `49019951888`) on test-format correction commit `36f731c36bfdb89f24e5d34577b0b3f7bf68e71c` has passed formatting and is currently in Clippy; tests have not started yet. Do not mark this task complete until the full suite passes.


- **SAKURA-F2-C-003 regression diagnosis:** Run #442 (ID `49019951888`) passed formatting and Clippy but exposed two test-fixture defects: the newly added legacy fixtures contained a literal backslash-plus-`n` instead of a newline terminator, so the event store correctly rejected them as incomplete records before reaching version parsing. Corrected the fixtures in commit `79ebd771373add77b0ed6b5777b21637b80debd0`. Run #445 (ID `49020079084`) is the verification run for this correction; formatting has passed, Clippy is in progress, and tests are pending.


### SAKURA-F2-C — Foundation conventions and platform scope review
- **Status:** Documentation and implementation scope closed; final branch CI verification pending for the documentation-only updates.
- **Branch:** `research/f1-feasibility`; no main changes, merge, or PR.
- **SAKURA-F2-C-003 verification:** GitHub Actions run #445 (ID `49020079084`) completed successfully on event-store fixture correction commit `79ebd771373add77b0ed6b5777b21637b80debd0`: formatting passed, Clippy passed with warnings denied, and the full workspace suite passed **170 tests across 21 test targets, 0 failures**.
- **Platform decision:** Added ADR-0002. F2's verified CI baseline is Linux on `ubuntu-latest`; Windows/macOS are unvalidated, not declared unsupported. This is not a Linux-only product decision. Dedicated platform CI and process/filesystem coverage are required before claiming Windows/macOS support. Android remains separately gated by the planned device compatibility test.
- **Error/logging/versioning conventions:** Consolidated the Core contract in `docs/ARCHITECTURE.md`: stable `code()`, safe `Display` output, typed `Error::source()` chaining where appropriate, scalar-only structured telemetry, and explicit event-record compatibility (legacy v0 read + v1 writes).
- **Process-worker review:** Documented that timeout kills only the direct child; descendants may survive; scheduler cancellation is not propagated to a running child; process separation is not a sandbox. OS sandboxing, process-tree cleanup, and resource restrictions remain F7 work.
- **Files updated:** `docs/decisions/ADR-0002-platform-support-scope.md`, `docs/ARCHITECTURE.md`, `docs/ROADMAP.md`, `docs/IMPLEMENTATION_SEQUENCE.md`, `AGENT_WORKLOG.md`.
- **Next:** Verify final docs/worklog fetch-back and CI. Then proceed to SAKURA-L0-C review/redaction boundary; production ingestion remains disabled.


### SAKURA-L0-C-001 — Payload-bound redaction review gate (TDD start)
- **Status:** In progress; failing contract tests committed before implementation.
- **Test-first commit:** `aa98cd978adf6d655c19a7e261951b7691cb1e00` adds `crates/sakura-core/tests/redaction_boundary.rs`.
- **Gap confirmed:** `TrajectoryCandidate::mark_redacted()` is only a lifecycle transition; `TrustedPublicationService` currently checks general governance approval but does not bind that approval to the exact input/target payload or a named redaction policy. `TrainingExample::from_published` also still accepts caller-supplied strings directly; this direct builder path remains a separate bypass to close before L0-C can exit.
- **Contract under test:** Publication must resolve a separate redaction-review receipt by opaque reference, require explicit approval, bind it to trajectory/task/source/group/reviewer and redaction policy ID/version, and compare its payload SHA-256 against the service's independently recomputed digest of the exact redacted input/target. Missing, denied, mismatched, or unavailable receipts must fail closed before provenance registration.
- **Trust boundary:** The receipt resolver is a trusted host authority interface. Durable persistence and HMAC-authenticated reviewer recording will be implemented in the authority store; no caller-provided boolean or non-empty string alone is sufficient proof.
- **Next:** Implement the Core contract and regression tests, then add an append-only SQLite receipt table with a schema migration and reviewer-proof binding. Production ingestion remains disabled.


- **L0-C-001 implementation update:** Added `RedactionReviewEvidence` and `RedactionReviewResolver`, plus `TrustedPublicationService::with_redaction_review_resolver`. The publication service now refuses missing resolver/receipt, denied review, or mismatches in reviewer, trajectory, task, source, isolation group, policy ID/version, or the independently recomputed payload SHA-256. Added stable error codes and exported the contract. Recorded the trust boundary and non-goals in ADR-0003 and `docs/ARCHITECTURE.md`.
- **TDD evidence:** The test-first commit's corrected CI run #457 failed compilation because the new API did not exist, confirming RED. After implementation, CI run #465 passed formatting and Clippy but found one regression fixture whose first payload did not match its receipt; corrected the fixture in commit `f95f975c2012b93596f43b6e1ae02f2f188aff90`.
- **Current verification:** CI run #468 (ID `49021468980`) is queued/in progress for the corrected tests. The durable SQLite receipt store/HMAC integration and direct `TrainingExample::from_published` bypass are still open; do not mark L0-C complete.


- **L0-C-001 verification:** GitHub Actions run #468 (ID `49021468980`) completed successfully on code/test commit `f95f975c2012b93596f43b6e1ae02f2f188aff90`: formatting passed, Clippy passed with warnings denied, and the full workspace suite passed **172 tests across 22 test targets, 0 failures**. The two new redaction-boundary tests passed; the existing trusted-publication and trusted-authority integration suites also passed with the required receipt resolver.
- **Scope remains intentionally partial:** this green result verifies the Core interface and publication-time digest/scope checks using test resolvers. It does **not** verify a durable authenticated redaction receipt store, reviewer-key/HMAC lifecycle for those receipts, receipt revocation, or removal of the direct dataset-builder bypass. L0-C remains open and production ingestion remains disabled.


### SAKURA-L0-C-002 — Durable authenticated redaction authority (TDD start)
- **Status:** Test-first contract committed; implementation pending.
- **Branch:** `research/f1-feasibility`
- **Test-first commit:** `884a4726b9e405069d647c2b44023a326d475798` adds `crates/sakura-core/tests/redaction_authority.rs`.
- **Contract under test:** Persist payload-bound redaction receipt metadata in SQLite; require reviewer HMAC proofs for registration and revocation; consume operation-specific nonces transactionally; resolve receipts only while active; never persist raw input/target content.
- **Expected API additions:** `ReviewerProof::redaction_review_scope_sha256`, `ReviewerProof::redaction_revocation_scope_sha256`, `SqliteAuthorityStore::register_redaction_review_authenticated`, `SqliteAuthorityStore::revoke_redaction_review_authenticated`, and `RedactionReviewResolver` implementation for `SqliteAuthorityStore`.
- **Migration requirement:** schema v2 to v3; existing v2 governance/evidence rows are not redaction receipts and cannot satisfy the new resolver. Expand the reviewer nonce operation constraint without weakening replay protection.
- **Tests added:** durable receipt round-trip, invalid HMAC rejection, nonce replay rejection, and revocation hiding the receipt from resolver lookups.
- **Verification:** Test-first commit created. Workflow run lookup has not yet returned a run; no RED/CI failure or test-pass claim is made. No implementation or production ingestion activation.
- **Next action:** Obtain the test-first CI result, then implement the smallest migration and receipt-store contract. Keep `main` untouched; no merge or PR.


- **L0-C-002 RED verification:** GitHub Actions run #475 (ID `49023648455`) completed with formatting passing and Clippy failing at compile time, as expected for the test-first phase. The compiler confirms the new receipt API is absent: redaction scope helpers, authenticated registration/revocation methods, and the `RedactionReviewResolver` implementation are not yet present. Tests did not execute because compilation stopped. This is a deliberate RED result, not a regression in the previously green baseline.
- **Next:** Implement schema v3 migration plus append-only authenticated receipt/revocation persistence, then rerun the complete CI suite. No production ingestion, merge, PR, or main-branch change.


- **L0-C-002 implementation update:** Added schema v3 redaction receipt and revocation tables with immutable triggers; expanded reviewer nonce operations; added v2→v3 migration preserving existing nonce audit rows; added HMAC-authenticated receipt registration/revocation, domain-separated scope digests, replay-protected transactional nonce consumption, and a resolver that hides unknown/revoked receipts. Receipt storage contains metadata/digests only, never raw training text.
- **Implementation commit:** `17617ca288c8fae7ae7d6360cc5d6950d5dbc934` on `research/f1-feasibility`.
- **Verification:** CI run #484 (ID `49024451001`) has passed formatting and is currently running Clippy; tests have not started yet. No green CI claim is made.
- **Remaining L0-C-002 checks:** Add/verify migration-specific regression coverage and publication fail-closed coverage for revoked/unknown receipts; inspect Clippy and test output and fix any issues. L0-C remains open until the dataset-builder bypass is also closed. Production ingestion remains disabled.


- **L0-C-002 regression follow-up:** Added a v2→v3 migration test that seeds a legacy reviewer nonce, reconstructs the v2 nonce constraint, opens the store, and checks the audit row survives while no legacy record becomes a redaction receipt. The first implementation CI exposed two concrete issues: schema integrity validation still counted only v2 objects (fixed in `19a1c6f`), and the invalid-HMAC test initially supplied a mismatched resource reference, so it exercised proof-scope rejection instead of signature verification (fixture corrected in `9fad671`).
- **Verification state:** CI run #488 (ID `49024603445`) is still running against the migration-regression test commit; formatting has passed and Clippy is running. The latest HMAC-fixture correction has its own CI run pending discovery. Do not mark L0-C-002 complete until all checks pass and publication-level fail-closed regressions are added.


- **L0-C-002 migration-fixture correction:** CI run #489 (ID `49024680185`) passed formatting and Clippy; the full test suite exposed a failure in the legacy v1 migration regression. Investigation showed the test created a v1-shaped database by dropping v2 reviewer tables but accidentally left the v3 redaction tables/triggers in place. The v1→v3 migration correctly attempted to create those v3 objects and rejected the inconsistent fixture. Updated the test setup to remove all v3 redaction objects before setting `user_version=1`; production migration logic was not changed.
- **Correction commit:** `a8220de4c843c1f605b9da721b111b5cc18bb74c` on `research/f1-feasibility`.
- **Verification:** Awaiting GitHub Actions for the corrected migration fixture. The v2→v3 migration test and all four redaction-authority tests passed in run #489; the single failure was the malformed v1 fixture. No green full-suite claim yet. L0-C remains open pending publication-level fail-closed coverage and closure of the dataset-builder bypass. Production ingestion remains disabled; main, PR, and merge untouched.
