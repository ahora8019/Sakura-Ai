# Sakura AI — Agent Worklog

This file preserves concise, factual project continuity across agents and sessions. New entries are appended; do not erase prior history.

## Current project state

- Repository: `ahora8019/Sakura-Ai`
- Default branch: `main`
- Active foundation branch: `foundation/architecture-v0.1`
- Visibility: Private
- Current milestone: F2 — Rust foundation (in progress; runtime and worker integration are being built ahead of model training).
- Implementation status: Rust core includes policy, Tool/Agent contracts, validated runtime config, task lifecycle, bounded scheduler, synchronous worker executor, structured event-sink interfaces, fail-closed trajectory eligibility, deterministic in-memory JSONL dataset building, a versioned tokenizer/model compatibility contract, and a deterministic byte-fallback BPE tokenizer with an explicit Unicode text policy and versioned artifact persistence. No neural model backend or production training loop exists yet.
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

### SAKURA-CORE-TOKENIZER-001 — Tokenizer/model compatibility contract
- **Status:** Implemented and CI-verified (Rust CI run 49196374303 passed Format, Clippy, and full workspace tests).
- **Branch:** `foundation/architecture-v0.1`; kept separate from concurrent HEART research commits on `experiments/heart-007-gru`.
- **Files added:** `crates/sakura-core/src/tokenizer.rs`, `crates/sakura-core/tests/tokenizer_model_contract.rs`.
- **Files updated:** `crates/sakura-core/src/lib.rs`, `docs/ARCHITECTURE.md`, `docs/ROADMAP.md`.
- **Contract:** Added `TokenizerBackend`, `TokenizerDescriptor`, `TokenizerBinding`, `ModelTokenContract`, `TokenizerRunner`, and stable `TokenizerError` codes. Initialization fails closed on vocabulary-size, context-limit, tokenizer ID/version, or vocabulary-fingerprint mismatch. Encode/decode enforce byte, token-count, and vocabulary bounds.
- **TDD:** Added integration tests before implementation. Coverage includes UTF-8 round trip, vocab/context mismatch, tokenizer identity/fingerprint mismatch, byte/token limits, out-of-range token IDs, and invalid UTF-8 output.
- **Scope boundary:** No concrete Persian/English tokenizer, normalization policy, vocabulary artifact, special-token scheme, or training-time tokenizer has been selected or implemented. F3 remains open. This branch is intentionally separate because the experiment branch received concurrent HEART-008 commits during this task; no cherry-pick or merge was performed.
- **Verification:** CI run `49196182457` identified formatting differences; CI run `49196285527` passed Format/Clippy but exposed two ProcessWorker regressions. Fixed error precedence in `process_worker.rs`; final CI run `49196374303` passed Format, Clippy, and the full workspace test suite.
- **Latest code commit:** `9fbaba8ac513c3d009e3b37cdb0aed63ce76f0f4`.
- **Next:** Obtain green CI evidence, then select a multilingual tokenizer design and define normalization/special-token policy with the Research & ML owner before implementing vocabulary training or persistence.

### SAKURA-CORE-TOKENIZER-002 — Deterministic byte-fallback BPE prototype
- **Status:** Implemented; CI verification pending.
- **Branch:** foundation/architecture-v0.1; no merges/cherry-picks from Research or main.
- **Files added:** crates/sakura-core/src/byte_bpe.rs, crates/sakura-core/tests/byte_bpe_tokenizer.rs.
- **Files updated:** crates/sakura-core/src/lib.rs, docs/ARCHITECTURE.md, docs/ROADMAP.md.
- **Algorithm:** UTF-8 byte fallback (IDs 0–255) plus deterministic learned BPE merges. Highest-frequency pair is selected; ties resolve lexicographically. Training and encode/decode are deterministic. Vocabulary fingerprint is SHA-256-bound to tokenizer identity/version and the model contract.
- **Language coverage:** Lossless UTF-8 round trips are designed for Persian, English, unseen scripts, and emoji; this is representation coverage, not proof of linguistic understanding or good compression.
- **Resource bounds:** Configurable vocabulary size, minimum pair frequency, input/output byte limits, token count, and an 8 MiB default total training-corpus byte budget.
- **Tests added:** Persian/English/unseen Unicode round trips; deterministic training/fingerprint; merge compression; vocabulary and runtime input bounds; empty/invalid training configuration; total training-corpus byte limit.
- **Limitations:** No normalization, linguistic pre-tokenization, special/control tokens, unknown-token policy beyond byte fallback, persisted vocabulary artifact, streaming training, representative governed corpus, or large-corpus performance evidence. The trainer repeatedly scans in-memory sequences and remains a bounded research prototype. F3 is not complete.
- **TDD sequence:** Contract tests were committed before implementation (6ebfc3941bf5f835865b88a5f3b4f2184a092ef5); implementation and exports followed. Additional corpus-budget regression test preceded its implementation.
- **Prior milestone verification:** Tokenizer/Core contract and ProcessWorker correction passed CI run 49196374303 (Rust CI, conclusion success) on 9fbaba8ac513c3d009e3b37cdb0aed63ce76f0f4. The new BPE commits have not yet received a confirmed green CI run.
- **Latest code commit:** 087bc4910fd4469ea884518657498cc051de0bfb.
- **Next:** Add stable vocabulary artifact serialization and reload tests before considering corpus training.

### SAKURA-CORE-TOKENIZER-003 — Versioned BPE artifact persistence
- **Status:** Implemented and CI-verified; Rust CI run 49197268497 passed Format, Clippy, and the full workspace suite.
- **Branch:** foundation/architecture-v0.1.
- **Files updated:** crates/sakura-core/src/byte_bpe.rs, crates/sakura-core/src/tokenizer.rs, crates/sakura-core/tests/byte_bpe_tokenizer.rs, docs/ARCHITECTURE.md, docs/ROADMAP.md.
- **Artifact API:** to_artifact_bytes() writes a schema-v1 JSON envelope; from_artifact_bytes() validates and reconstructs the tokenizer.
- **Integrity/validation:** SHA-256 over the serialized payload; strict unknown-field rejection; schema/id/version checks; 16 MiB artifact limit; 65,536 vocabulary limit; positive resource limits; ordered merge-reference validation; checked expansion lengths bounded by max_output_bytes.
- **Stability:** Persisted merge order and vocabulary fingerprint reconstruct the same token IDs and model binding after reload. Tests cover round-trip multilingual encode/decode, modified payload, unknown schema, and trailing data.
- **Security note:** SHA-256 checksum detects accidental corruption, not malicious tampering by an actor able to rewrite both payload and checksum; no publisher signature/authentication is claimed.
- **TDD:** Three persistence regression tests were committed before implementation (b8643f69c548f13e4ec5a307defd1dd34f825c0e).
- **Resource guard:** Training now caps vocabulary at 65,536 and skips merges whose expanded token would exceed max_output_bytes, ensuring a tokenizer cannot produce an artifact rejected by its own loader.
- **Verification:** Rust CI run 49197268497 passed Format, Clippy, and the full workspace suite. The BPE integration suite passed 10/10 tests, including reload round-trip, modified-payload rejection, unknown-schema rejection, and trailing-data rejection.
- **Next:** Define and test Unicode normalization, pre-tokenization, and reserved/special-token policy; then train/evaluate on a governed Persian/English corpus. Do not mark F3 complete.


### SAKURA-CORE-TOKENIZER-004 — Explicit multilingual text policy
- **Status:** Implementation committed; CI verification pending.
- **Branch:** foundation/architecture-v0.1; no changes to main, protected learning-governance paths, or Research & ML experiment branches.
- **Goal:** Make Unicode handling, segmentation, special-token behavior, and compatibility versioning explicit without silently corrupting source text.
- **Tests-first:** Added tests for Arabic/Persian Yeh and Kaf distinction, ZWNJ versus space, diacritics, English casing, compatibility characters, lossless round-trip, and artifact/policy fingerprint stability before implementation (test commit `d1763406fd60a9fb39587063973a9034bd414a0e`).
- **Policy:** No Unicode normalization; whole-input byte BPE with no pre-tokenization boundaries; special/reserved tokens disabled; unknown input remains covered by the 256-byte fallback. This preserves exact caller input but does not provide linguistic normalization or word-aware segmentation.
- **Compatibility:** Added `ByteBpeTextPolicy` and explicit policy enums; persisted policy in artifact schema v2; bumped tokenizer identity to 0.2.0; included policy identifiers in the SHA-256 vocabulary fingerprint. Unsupported policies fail artifact loading rather than being silently interpreted.
- **Files updated:** `crates/sakura-core/src/byte_bpe.rs`, `crates/sakura-core/src/lib.rs`, `crates/sakura-core/tests/byte_bpe_tokenizer.rs`, `docs/ARCHITECTURE.md`, `docs/ROADMAP.md`, `AGENT_WORKLOG.md`.
- **Limitations:** No Unicode normalization, linguistic pre-tokenization, or special tokens are implemented by design in this version. Adding any later requires an explicit policy and tokenizer-version/fingerprint change. No governed representative corpus or performance benchmark has been run; F3 remains open.
- **Verification:** Test-first commit exists; implementation and documentation commits are present. GitHub Actions verification is pending and must pass Format, Clippy, and full workspace tests before this milestone is called verified.
- **Next:** Verify the schema-v2 round-trip and exact Unicode preservation in CI; then prepare a small, governed Persian/English evaluation corpus and measure token compression, peak memory, and throughput without claiming language understanding from round-trip tests.

- **Follow-up tests:** Added a fail-closed regression for unsupported normalization policy values in schema-v2 artifacts. Latest test commit: `1b89b296442913da99ce475cf21e3248936fcc7f`.
- **CI status update:** Queried GitHub Actions for the latest test commit using the push event; no workflow run is currently returned. The latest commit has no reported status checks. Do not interpret this as a pass; execution remains unverified because this environment has no local Rust toolchain and the repository connector exposes no workflow-dispatch action.

- **CI attempt:** Rust CI run `49246821064` (run #885) checked out the latest branch commit and failed only at `cargo fmt --all -- --check`; Clippy and tests were skipped by the workflow's fail-fast sequence. The formatter diff was limited to the public export wrapping and the three new policy tests. Applied those exact rustfmt changes in commits `a57b3cd1f260972cef09832b15996e5d7401a660` and `676c7d2f8be95686870f3c09511df4c8d3e7c311`. A fresh full CI run is required; no pass is claimed yet.

- **Second formatting correction:** CI run `49246885909` (run #888) again stopped at formatting, identifying one remaining alignment difference in the Persian diacritics test comment. Corrected it in `5caa272394ac7cd3530f6373525062b5e67b92a6`. No Clippy or test result is available from run #888 because those steps were skipped. Awaiting a new workflow run for the corrected test commit.

- **Final verification:** Rust CI run `49246941140` (run #890) on code/test commit `5caa272394ac7cd3530f6373525062b5e67b92a6` passed all steps: `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, and `cargo test --workspace`. The BPE tokenizer integration suite passed **13/13** tests, including exact Unicode preservation, policy/fingerprint reload stability, and rejection of unsupported text-policy artifacts. This verifies the code commit; the subsequent worklog-only commit does not change source or tests.
- **Current status:** SAKURA-CORE-TOKENIZER-004 is implemented and CI-verified. F3 remains open: no governed representative Persian/English corpus has been used for vocabulary training/evaluation, and no meaningful compression, peak-memory, or throughput benchmark has been recorded.
- **Next action:** Design a small governed corpus protocol (source/licensing/provenance, Persian/English balance, held-out split, deduplication) and a reproducible tokenizer evaluation harness. Do not mix this tokenizer-only evaluation with downstream language-model quality claims.

- **Unicode assertion hardening:** Added direct checks that Arabic/Persian Yeh, Arabic/Persian Kaf, and ZWNJ/space produce distinct token sequences, and that a control-looking string remains ordinary text because special tokens are disabled. Test commit: `61fc4971de4cd0f5712627589b9374f84dd83922`. A fresh CI run for this added coverage is pending.

- **Unicode assertion CI formatting:** Run `49247099972` (run #894) stopped at one rustfmt-only line wrap in the control-looking text round-trip assertion. Corrected in `9fa43e4f55f93add355d82aa843590125ffe278d`; no Clippy/test result was produced by run #894. Awaiting the rerun for the corrected test commit.

- **Latest CI state:** Rust CI run `49247163712` (run #896) completed successfully against corrected source/test commit `9fa43e4f55f93add355d82aa843590125ffe278d`: Format, Clippy, and full workspace tests passed. The BPE tokenizer integration suite passed 13/13, including direct Arabic/Persian Yeh and Kaf distinctions, ZWNJ/space distinctions, and control-looking text round trips.


### SAKURA-CORE-TOKENIZER-005 — Evaluation harness and synthetic corpus protocol
- **Status:** Implemented and CI-verified on the tested code revision.
- **Branch:** `foundation/architecture-v0.1`; no changes to `main`, protected learning-governance paths, or Research & ML experiment branches.
- **TDD:** Added evaluation API tests before implementation in `crates/sakura-core/tests/tokenizer_evaluation.rs` (commit `5aff14e52bf758f91c4e9f23a09df5cb3e600404`). The first CI attempt stopped at rustfmt before compiling the tests; it did not provide a RED compile result. The API was then implemented and tests remain awaiting a green full CI run.
- **API:** `TokenizerEvaluationReport::evaluate` checks unique IDs, non-empty sample metadata, exact encode/decode round trips, byte-baseline token count, BPE token count, signed token reduction in basis points, and per-language aggregates. Errors fail closed on invalid samples, duplicate IDs, tokenizer errors, round-trip mismatch, or metric overflow.
- **Fixture:** Added 14 synthetic train samples and 8 disjoint held-out samples across Persian, English, and mixed text under `data/tokenizer_eval/v0.1/`. The README and manifest record provenance, no third-party source use, split protocol, and internal-only rights status. The fixture is not representative and is not approved as a general model-training corpus.
- **Harness:** Added `cargo run -p sakura-core --example tokenizer_eval`, which trains only on train.jsonl, evaluates only heldout.jsonl, emits both corpus SHA-256 values, per-language metrics, and an environment-dependent encode-throughput smoke measurement. Peak memory is explicitly not measured.
- **Tests:** Added `tokenizer_corpus_eval.rs` to validate sample counts, global ID uniqueness, disjoint splits, language counts, and exact held-out round trips.
- **CI verification:** Rust CI run #923 passed Format, Clippy, all workspace tests, and the tokenizer evaluation example. The evaluation API suite passed 4/4 and the corpus fixture integration test passed 1/1. The BPE suite remained 13/13.
- **Measured smoke result:** 14 train / 8 held-out samples; vocabulary 373; held-out 425 UTF-8 bytes vs 244 BPE tokens (42.58% reduction); 8/8 exact round trips. Per-language reduction: Persian 50.92%, English 31.91%, mixed 38.23%. A 100-iteration CI encode smoke yielded approximately 1.63 MB/s and 30,738 samples/s. These are fixture/runner-specific observations, not production metrics. Peak memory was not measured. Full details and corpus hashes are in `data/tokenizer_eval/v0.1/RESULTS.md`.
- **Next:** Obtain Product Owner approval for a representative, rights-cleared corpus; then run deduplication/contamination checks and target-device memory/throughput measurements. Do not mark F3 complete from this synthetic smoke fixture.

- **CI follow-up details:** Rust CI run `49378465274` (run #919) passed formatting but failed while Clippy compiled integration tests: the expected byte-count sum in `tokenizer_evaluation.rs` needed an explicit `usize` type. Added the annotation in commit `3279be1ea7515c47900bf04ea670503a919fc619`. Run `49378663458` (run #922) then stopped at a rustfmt-only line wrap for that expression. Applied the formatter's exact layout in `9968111b8b2de180e230cb69edacf39c601242f7`. This pending state was superseded by successful Rust CI run #923, documented below.


- **Final verification update:** Rust CI run `49378732767` (run #923) completed successfully on code revision `9968111b8b2de180e230cb69edacf39c601242f7`. Format, Clippy, `cargo test --workspace`, and `cargo run -p sakura-core --example tokenizer_eval` all passed. The run is linked from `data/tokenizer_eval/v0.1/RESULTS.md`. This supersedes the earlier pending status above.


### SAKURA-CORE-TOKENIZER-006 — Corpus governance and benchmark groundwork
- **Status:** Governance and benchmark protocols documented; no external corpus admitted; executable manifest validation and target-device measurements remain pending.
- **Branch:** `foundation/architecture-v0.1`; no changes to `main`, protected learning-governance paths, or Research & ML experiment branches.
- **Branch head before work:** `cd02b6111808bf7e0bbcd8ab38c91bafd3a96704`.
- **Files added:** `docs/TOKENIZER_CORPUS_GOVERNANCE.md`, `docs/TOKENIZER_BENCHMARK_PROTOCOL.md`.
- **Files updated:** `docs/ROADMAP.md`, `AGENT_WORKLOG.md`.
- **Governance protocol:** Requires source identity/revision, exact license evidence and permitted-use scope, purpose limitation, privacy/safety screening, provenance/checksums, language distribution, exact and near-duplicate review, group-aware splits, and explicit human/Product Owner approval. Approval for tokenizer evaluation does not grant model-training or redistribution rights.
- **Benchmark protocol:** Separates training, encoding, decoding, correctness, and compression metrics; requires release builds, frozen corpus/configuration, device/build metadata, fresh-process repetitions, median/range reporting, and peak RSS measurement (Linux/Android `VmHWM` or verified equivalent). GitHub CI timing is explicitly not target-device evidence.
- **Data decision:** No external corpus was downloaded or imported. The existing synthetic v0.1 fixture remains an internal harness smoke fixture and is not approved as representative or for general model training. No external dataset is approved by this milestone.
- **Verification:** Documentation files were committed and fetched from the target branch. No Rust source or tests changed; no build/test/benchmark run was performed. Documentation persistence is not executable verification.
- **Remaining work:** Implement a strict machine-readable corpus-manifest validator; implement near-duplicate/group leakage audit; obtain approval for a specific rights-cleared corpus; then add a repeatable benchmark runner and measure on a confirmed target device. F3 remains OPEN.


### SAKURA-CORE-TOKENIZER-007 — Strict corpus manifest admission
- **Status:** Implemented; Rust CI verified. This is a manifest admission and file-integrity boundary, not a representative corpus approval.
- **Branch:** `foundation/architecture-v0.1`; Research & ML experiment branches, `main`, and protected learning-governance paths were not modified.
- **Implementation:** Added `crates/sakura-core/src/corpus_manifest.rs` and exported the schema/API from `crates/sakura-core/src/lib.rs`.
- **API:** `CorpusManifest::parse_and_validate(&str)`, `CorpusManifest::validate()`, `CorpusManifest::verify_partition_files(root)`, stable `CorpusManifestError::code()`, schema version constant, and typed source/pipeline/partition/language/deduplication/split/privacy/approval records.
- **Fail-closed checks:** Strict unknown-field rejection; supported schema version; non-empty identity/purpose/retention; explicit approved status; source provenance and license-text SHA-256; timestamp shape; explicit permitted tokenizer uses; train/validation/test metadata; lowercase SHA-256 format; safe unique relative paths; nonzero partition counts; language distributions; dedup/group policy; split algorithm; passed privacy review; and reviewer/Product Owner approval whose scope matches purpose.
- **File integrity:** Partition verification hashes files incrementally with a 64 KiB buffer, checks path components for symlinks and regular-file/directory types, canonicalizes paths under the declared root, and rejects missing files or checksum mismatches.
- **Tests:** Added `crates/sakura-core/tests/corpus_manifest_validation.rs`; 13/13 tests passed, including accepted complete manifest, unapproved status, missing owner approval, malformed checksums, traversal/absolute paths, empty rights/sources, unknown fields, rejection of the old synthetic fixture as an approved manifest, malformed timestamps, matching/mismatching partition checksums, missing files, and symlinked files.
- **CI:** Run #960 — https://github.com/ahora8019/Sakura-Ai/actions/runs/49385016414 — passed Format, Clippy, full workspace tests, and tokenizer evaluation smoke harness. Tested tree is the code/test state at commit `2b3a8b68992a836ebd65e94ca853fb4f5671cfe0`; subsequent commits in this milestone are documentation-only.
- **Limitations:** The validator records approval and rights claims but cannot prove legal truth or reviewer identity. It does not authenticate signatures, independently inspect license text, verify record counts/language totals against file contents, run near-duplicate detection, or prove group isolation. SHA-256 verifies bytes against the manifest, not authenticity or rights.
- **Next:** Implement executable duplicate/group-leakage audit and content-derived record/language count verification; only then evaluate a specific rights-cleared corpus after Product Owner approval. F3 remains OPEN.


### SAKURA-CORE-TOKENIZER-008 — Content-derived partition audit
- **Status:** Implemented and CI-verified on the latest branch head.
- **Branch:** `foundation/architecture-v0.1`; no Research branch, `main`, or protected learning-governance paths modified.
- **Live branch head before implementation:** `9024fd781e1d23c3c5ecacf8ef2a288ede8f45cf`.
- **Files added:** `crates/sakura-core/tests/corpus_content_audit.rs`.
- **Files updated:** `crates/sakura-core/src/corpus_manifest.rs`, `crates/sakura-core/src/lib.rs`.
- **API:** `CorpusManifest::audit_partition_contents(root, options)` returns content-derived per-split and per-language counts. `CorpusAuditOptions` bounds JSONL record bytes and total indexed records; `CorpusAuditReport` reports audited counts.
- **Checks:** Revalidates the manifest and partition checksums; parses strict JSONL records with `id`, `language`, `text`, and `group_id`; derives counts/UTF-8 byte totals; rejects blank/invalid records, duplicate IDs, exact duplicate text, group IDs crossing splits, manifest count/distribution mismatches, oversized records, and index-cap exhaustion.
- **TDD note:** A focused regression suite was authored before implementation, but an independent failing RED run was not observed because the connected GitHub Actions query returned no run for the test-only commits. Do not claim a verified RED result.
- **Tests authored:** 7 integration tests covering valid content, duplicate text, group leakage, record-count mismatch, language mismatch, malformed JSONL/duplicate IDs, and resource limits.
- **Verification:** GitHub Actions Rust CI run #1171 (`49403420598`) passed Format, Clippy, full workspace tests, and tokenizer evaluation smoke harness on final branch head `7ea68289af1479711a9fcf1479817de650653277`. The focused content-audit tests passed as part of the workspace suite. No local Cargo toolchain was available; all build/test evidence is from CI.
- **Limitations:** Exact duplicate detection is not near-duplicate/semantic similarity detection. Group isolation is only as trustworthy as the supplied group IDs. The audit uses bounded in-memory indexes and fails closed at the configured cap; a disk-backed index remains future work.
- **TDD qualification:** The focused tests were authored before implementation, but an independent failing RED execution was not observed; the later full CI run is GREEN. Do not claim a verified RED run.
- **Next:** Define a documented near-duplicate policy and false-positive review before implementing that feature. Evaluate only a Product-Owner-approved rights-cleared corpus. F3 remains OPEN.


- **Implementation follow-up:** Identifier and group keys are stored as fixed-size SHA-256 digests rather than retaining unbounded source strings; language labels and identifier/group lengths are capped. This tightens the configured in-memory index bound.
- **Latest implementation/test revision:** source formatting/fix commit `4c7ff10fe50c0530b0330b6a76d0168e9ba31716`; test fixture correction commit `49c7e104ad6b527af634eada492792f30f8c324d`; final branch head `7ea68289af1479711a9fcf1479817de650653277`.


### TOKENIZER-008 CI failure diagnosis and formatting correction
- **Observed failure:** GitHub Actions run #996 (`49387228194`) checked out branch head `13c759de810631b194495505dd1cbe9be0eded96` and failed at `cargo fmt --all -- --check`; Clippy and tests were skipped.
- **Root cause:** `read_bounded_line` contained byte literals `b'\\n'` (two backslashes), which are invalid Rust character literals. They must be `b'\n'` (newline byte). The same run also reported rustfmt-only differences in `corpus_content_audit.rs`.
- **Correction:** Fixed both newline byte comparisons and applied the exact rustfmt layout reported by CI. No audit behavior or acceptance criteria were changed.
- **Verification:** A fresh push CI run is required; until it passes Format, Clippy, workspace tests, and tokenizer evaluation smoke, TOKENIZER-008 remains unverified.

### TOKENIZER-008 formatting follow-up
- CI run #1078 caught additional rustfmt-only layout differences in the audit implementation and five remaining test assertions; these were applied from the exact formatter diff.
- The newline byte-literal parse error is corrected. No behavior changes were made in this formatting follow-up.
- Await the latest CI run for the final combined revision before marking TOKENIZER-008 verified.

### TOKENIZER-008 final formatting cleanup
- The latest formatter pass identified two remaining extra blank lines in `corpus_manifest.rs`; both have been removed. The prior source and test layout differences are also corrected.
- This remains a formatting-only cleanup. Awaiting CI on the latest combined branch revision.

### TOKENIZER-008 formatter verification note
- One extra blank line remained at the end of the `CorpusManifest` impl; CI run #1087 isolated it as the sole remaining `cargo fmt --check` difference. Removed that exact blank line. No source behavior changed.

### TOKENIZER-008 Clippy-stage compile fix
- CI run #1089 passed `cargo fmt --all -- --check` and then failed compilation during `cargo clippy --workspace --all-targets -- -D warnings`.
- Compiler diagnostic: `LanguageDistribution` does not implement `Default`, so `HashMap::Entry::or_default()` was invalid at the content-derived language counter update.
- Fix: initialize the map entry explicitly with `LanguageDistribution { records: 0, utf8_bytes: 0 }` using `or_insert`; this avoids adding an unnecessary public `Default` contract.
- Existing integration coverage `accepts_disjoint_records_and_returns_content_derived_counts` asserts the initialized counters and accumulation behavior. CI must now verify the fix and full suite.

### TOKENIZER-008 rustfmt adjustment after compile fix
- CI run #1159 failed at formatting only; the compiler fix itself had the expected `or_insert(LanguageDistribution { ... })` structure but rustfmt wanted the chained expression compacted to its canonical layout. Applied the exact CI diff.

### TOKENIZER-008 rustfmt chain layout
- CI run #1161 confirmed the exact expected formatting for the chained map-entry initializer: line-break after `let language =`, then each chained call on its own indented line. Applied the formatter's precise diff.

### TOKENIZER-008 test fixture compile correction
- CI run #1163 passed formatting and progressed through Clippy compilation, then found the malformed-JSON fixture assigning a recomputed partition checksum through an immutable manifest binding.
- Updated that fixture binding to `mut`; the mutation is required by the test's deliberate checksum refresh before asserting the invalid-record error. Production behavior is unchanged.

### TOKENIZER-008 final CI verification
- Final branch head: `7ea68289af1479711a9fcf1479817de650653277`.
- GitHub Actions run #1171 (`49403420598`) completed successfully: Format, Clippy, full workspace tests, and tokenizer evaluation smoke harness all passed.
- The tokenizer evaluation remains only a synthetic smoke fixture (14 train / 8 held-out; exact round trips 8/8; no peak-memory measurement); it does not establish real-world Persian/English quality or target-device performance.
- TOKENIZER-008 implementation is complete and CI-verified. Near-duplicate detection, representative approved corpus evaluation, disk-backed indexing, and F3 remain open.

### TOKENIZER-009 near-duplicate policy design
- Added `docs/TOKENIZER_NEAR_DUPLICATE_POLICY.md` as a **draft proposal only**; no detector code or dataset admission behavior changed.
- Proposed comparison view: NFC + lowercase + whitespace collapse, while preserving punctuation, diacritics, ZWNJ, and Persian/Arabic Yeh/Kaf distinctions.
- Proposed detector: character 5-gram sets, deterministic 64-component MinHash/16x4 LSH candidate generation, exact Jaccard verification at a provisional 0.90 threshold, and mandatory human review.
- Short records under 40 Unicode scalar values are excluded from automatic classification. Resource caps fail closed; unresolved pairs block admission. No automatic deletion or transitive clustering.
- Product Owner approval, labeled-fixture calibration, false-positive/false-negative evaluation, implementation, and CI remain pending. The draft must not be treated as an active corpus gate.

### TOKENIZER-009 implementation — review-only near-duplicate detector
- **Product Owner decision:** The near-duplicate policy and intended review-only use were approved in this conversation.
- **Branch:** `foundation/architecture-v0.1`; `main`, Research branches, and protected paths were not modified.
- **Implementation added:** `crates/sakura-core/src/near_duplicate.rs`; exported the API from `sakura-core`; added the exact `unicode-normalization = "=0.1.26"` dependency to the core crate.
- **Algorithm:** Comparison-only NFC normalization, Unicode lowercase mapping, whitespace-run collapse, unique character 5-gram sets, deterministic SHA-256-based 64-component MinHash with fixed seed/domain, 16 bands x 4 rows, deterministic candidate deduplication, and exact Jaccard verification at >= 0.90.
- **Preservation policy:** Source text is never rewritten. Punctuation, diacritics, ZWNJ, and Arabic/Persian Yeh/Kaf distinctions are not stripped or transliterated. Records under 40 Unicode scalar values are excluded from automatic classification.
- **Resource safety:** Explicit per-record and aggregate input-byte/shingle-window, candidate-pair, and index-entry limits; all overflows fail closed with stable typed error codes. Candidate pairs and report ordering are deterministic.
- **Human review:** Each returned pair starts as `Unresolved`; the serializable review ledger supports `ConfirmedRelated` and `Distinct`, is version-bound, and is bound to a corpus fingerprint. Reports store record IDs, exact Jaccard numerator/denominator, method/version, and review state only; they do not retain or log source text.
- **Tests authored:** bilingual positive copy edits; canonical Unicode/whitespace equivalence; ZWNJ/diacritic/Arabic-Kaf contrasts; short-record exclusion; deterministic ordering; review state; duplicate/invalid inputs; record/shingle/candidate/index limits; labeled Persian/English precision/recall fixture with unrelated shared-template negatives.
- **TDD note:** The dedicated test file was committed before the implementation module. No local Cargo toolchain is available in this environment, so RED/GREEN execution and runtime behavior are not independently observed here; GitHub Actions is the required verification gate.
- **Safety boundary:** This detector is not wired into manifest admission, does not assign group IDs, does not delete records, and does not approve any corpus. F3 remains open pending CI, held-out calibration, fail-closed admission integration, and a representative rights-cleared corpus.
- **CI:** Awaiting the first full Rust CI run for the combined implementation and test revision. Do not mark TOKENIZER-009 complete until the workflow is green and the remaining governance gates are met.


### TOKENIZER-009 initial implementation verification
- **Final tested source revision:** `a29bd965ef23ae9d05f9129d19a0773ea1fad7ab`.
- **CI:** Rust CI run #1248 (`49406715151`) passed Format, Clippy, full workspace tests, and tokenizer evaluation smoke.
- **Dedicated detector suite:** 10/10 passed. The labeled synthetic fixture asserts precision 1.00, recall 1.00, and false-positive rate 0.00. This is only a tiny constructed smoke fixture, not a representative performance estimate or calibration result.
- **Test-driven corrections:** Earlier CI exposed one formatting-only failure, then a test assertion that assumed the wrong lexical pair order for `arabic-kaf`. The test now checks the deterministic sorted ID order and uses a longer varied Persian fixture; the final run passed.
- **Unicode implementation pin:** The exact `unicode-normalization` dependency version observed in CI (`0.1.26`) is now pinned in `crates/sakura-core/Cargo.toml` to stabilize the comparison normalization implementation.
- **Post-verification docs:** `docs/TOKENIZER_NEAR_DUPLICATE_POLICY.md`, `docs/NEAR_DUPLICATE_EVALUATION.md`, and `docs/ROADMAP.md` record the smoke evidence and remaining gates. Later documentation/dependency-pin commits are not yet covered by a new CI run; the code revision tested above is unchanged except for the exact dependency pin.
- **Still open:** representative human-labeled development/held-out fixtures, robust false-negative analysis, target-scale performance and peak-memory benchmarks, persisted review workflow, fail-closed admission integration, and evaluation on a representative rights-cleared corpus. No corpus has been admitted or approved by this detector.


### TOKENIZER-009 — corpus-bound human-review admission gate
- **Branch:** `foundation/architecture-v0.1`; changes stayed in core corpus review, detector tests, and exports. `main`, Research branches, and protected paths were not modified.
- **API:** `CorpusManifest::near_duplicate_review_fingerprint()`, `NearDuplicateReviewLedger::bind_to_corpus_fingerprint()`, and `CorpusManifest::audit_partition_near_duplicates(root, options, ledger)`.
- **Ledger:** Strict serializable JSON structure, detector method/version binding, corpus SHA-256 fingerprint, canonical ordered record-ID pairs, reviewer, timestamp, and explicit `Unresolved` / `ConfirmedRelated` / `Distinct` outcome. Duplicate decisions and malformed/stale decisions fail closed.
- **Admission rules:** Every detected candidate pair must have exactly one human decision. `Unresolved` blocks admission. `ConfirmedRelated` requires the records to share a preassigned group ID; the audit never assigns IDs or mutates records. `Distinct` preserves separate groups.
- **Staleness/integrity:** Ledger fingerprint binds dataset identity/version and all partition paths, checksums, and declared record counts. A changed corpus invalidates prior decisions. Partition checksums are rechecked during the detector's second read to detect changes between the initial content audit and detector pass.
- **Resource safety:** Combined audit has a 64 MiB default total-text budget, inherits bounded per-record/content/index and detector input/shingle/candidate/index limits, caps review-ledger entries to the configured candidate-pair budget, and fails closed on overflow.
- **Tests:** 8 admission integration tests cover valid confirmed-related admission, unresolved blocking, required shared group IDs, distinct decisions, stale/unknown pair decisions, detector-version mismatch, JSON round-trip/duplicate decisions, corpus-content changes invalidating review, and aggregate text budget. CI also runs the existing 11 detector tests.
- **CI:** Rust CI #1368 (`49409763937`) passed Format, Clippy, full workspace tests, and tokenizer evaluation smoke on source revision `27012f5f0b7550bbad56ad4778635fcafccd06fa`. Detector suite 11/11 and admission integration suite 8/8 passed.
- **Limitations:** MinHash/LSH can miss pairs before exact Jaccard verification; this gate reviews detected candidates, not a proof of complete near-duplicate absence. Short records remain excluded from automatic classification. The ledger API is serializable but no durable ledger store or reviewer UI is implemented. No representative rights-cleared corpus has been evaluated or admitted. TOKENIZER-009 remains open for representative calibration and corpus evaluation.


### TOKENIZER-009 — corpus-audit gate and aggregate resource hardening
- **Tested source revision:** `27012f5f0b7550bbad56ad4778635fcafccd06fa`.
- **CI:** Rust CI #1368 (`49409763937`) passed Format, Clippy, full workspace tests, and tokenizer evaluation smoke.
- **Dedicated tests:** Near-duplicate detector suite 11/11; corpus-admission audit suite 8/8. The labeled smoke fixture still reports precision 1.00, recall 1.00, FPR 0.00 on only two positive pairs and one known negative pair; this is not representative calibration.
- **Aggregate detector budgets:** Added `max_total_input_bytes` (default 8 MiB) and `max_total_shingles` (default 100,000 windows) in addition to per-record bytes/shingles, candidate-pair and index-entry caps. All budget failures return stable errors; no silent truncation.
- **Corpus audit API:** `CorpusManifest::audit_partition_near_duplicates` first runs the exact content audit, then enforces an aggregate text-byte cap, re-reads and rechecks partition checksums, runs the detector, and applies the review ledger. Every detected pair requires a non-unresolved decision. Confirmed-related pairs must already share a group ID; distinct pairs remain separate. No automatic group assignment or source rewrite.
- **Review ledger binding:** `NearDuplicateReviewLedger` is serializable and version-bound. It is also bound to a stable SHA-256 fingerprint of dataset identity/version and each partition path, checksum, and declared record count. Changing corpus identity or partition content invalidates old decisions. Ledger metadata, duplicate pair decisions, stale pairs, and unsupported versions fail closed.
- **Additional tests:** Aggregate text limit before detector allocation; stale ledger rejection after partition checksum changes; corpus fingerprint binding; confirmed-related shared group enforcement; distinct decisions; unresolved-review blocking; unknown/stale pair and incompatible-version rejection; ledger JSON round-trip.
- **Scope boundary:** This adds a near-duplicate-aware CorpusManifest audit API, not a mandatory hook in every dataset import/training entry point. Those callers can still bypass it until explicitly wired. No representative rights-cleared corpus or held-out calibration has been evaluated.
- **Docs updated:** Roadmap and evaluation/policy documents now reflect the implemented audit API, corpus fingerprint binding, aggregate budgets, and remaining production gates.
