# Sakura AI — Agent Worklog

This file preserves concise, factual project continuity across agents and sessions. New entries are appended; do not erase prior history.

## Current project state

- Repository: `ahora8019/Sakura-Ai`
- Default branch: `main`
- Active foundation branch: `foundation/architecture-v0.1`
- Visibility: Private
- Current milestone: F1 — Feasibility research (partial; hardware validation remains open)
- Implementation status: Documentation only; no executable Rust code or trained model yet.
- Provisional backend candidate: Burn 0.22.x + Flex CPU; Candle remains the principal alternative; no production backend decision is approved.
- Product direction: Rust-first, Linux primary, Windows secondary, project-owned model weights trained from random initialization.
- Specialist scope: software engineering, project management, cybersecurity, digital art, animation, Blender/3D production, video editing, and game intelligence.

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
- **Status:** Documentation draft committed; requires Product Owner review.
- **Goal:** Define independence from third-party provider policy decisions without confusing product autonomy with exemption from law or other people's rights.
- **Files added:** `docs/POLICY_AND_AUTONOMY.md`.
- **Files updated:** `docs/MASTER_SPEC.md`, `docs/ARCHITECTURE.md`, `AGENT_WORKLOG.md`.
- **Design:** Owner-governed/versioned policy profiles; explicit legal, consent, privacy, security, and rights layers; structured policy outcomes; provider adapters are optional and cannot silently act as policy authority.
- **Media scope:** Image/audio/video/animation are separate specialist adapters requiring verified models, licenses, compute, provenance, and evaluations. No adult-content generation feature is approved or implemented by this document.
- **Verification:** New/updated documentation was written through GitHub; fetch-back verification is pending. No executable code, tests, model training, or media generation was performed.
- **Next:** Fetch back changed files to verify persistence; then Product Owner review and specify minimal Rust policy-decision types with table-driven tests before implementation.
