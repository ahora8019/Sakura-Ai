<div align="center">

# 🌸 Sakura AI

**An independent, Rust-first AI research and engineering project.**

[![Project Stage](https://img.shields.io/badge/stage-architecture%20%26%20research-8A5CF6?style=for-the-badge)](https://github.com/ahora8019/Sakura-Ai)
[![Primary Language](https://img.shields.io/badge/primary%20language-Rust-orange?style=for-the-badge&logo=rust&logoColor=white)](https://www.rust-lang.org/)
[![Research](https://img.shields.io/badge/focus-AI%20research-2563EB?style=for-the-badge)](https://github.com/ahora8019/Sakura-Ai)
[![Architecture](https://img.shields.io/badge/architecture-modular-0F766E?style=for-the-badge)](https://github.com/ahora8019/Sakura-Ai)
[![Training](https://img.shields.io/badge/model%20goal-from--scratch-7C3AED?style=for-the-badge)](https://github.com/ahora8019/Sakura-Ai)
[![Platforms](https://img.shields.io/badge/platforms-Linux%20%7C%20Windows-5572A5?style=for-the-badge&logo=linux&logoColor=white)](https://github.com/ahora8019/Sakura-Ai)
[![Repository](https://img.shields.io/badge/repository-public-lightgrey?style=for-the-badge&logo=github)](https://github.com/ahora8019/Sakura-Ai)

[![Made with Rust](https://img.shields.io/badge/built%20with-Rust-orange?logo=rust)](https://www.rust-lang.org/)
[![AI](https://img.shields.io/badge/domain-Artificial%20Intelligence-6D28D9)](https://github.com/ahora8019/Sakura-Ai)
[![Status](https://img.shields.io/badge/status-in%20development-blue)](https://github.com/ahora8019/Sakura-Ai)
[![Contributions](https://img.shields.io/badge/contributions-not%20open-lightgrey)](https://github.com/ahora8019/Sakura-Ai)

</div>

---

## Overview

[![Independent Research](https://img.shields.io/badge/research-independent-2563EB)](https://github.com/ahora8019/Sakura-Ai)
[![Model Goal](https://img.shields.io/badge/model%20goal-project--owned%20weights-7C3AED)](https://github.com/ahora8019/Sakura-Ai)
[![Current Phase](https://img.shields.io/badge/current%20phase-foundation%20research-orange)](https://github.com/ahora8019/Sakura-Ai)

Sakura AI is a long-term effort to build an independent, modular AI system with its own model architecture and project-owned weights, trained from random initialization.

The project is designed around a central core, a resource-aware runtime, and independently developed specialist modules. Its first milestones focus on sound engineering foundations and small, reproducible experiments—not claims of capabilities that have not yet been implemented or evaluated.

## Current Status

- The `main` branch contains the consolidated Rust workspace, including Sakura Core, tokenizer, Transformer, data pipeline, and baseline crates, alongside the archived HEART-012 Gate C evidence.
- The workspace is an integrated research foundation, not a released or production-ready assistant; model capability claims remain limited to the evidence recorded for each milestone.
- No GitHub releases have been published.
- HEART-008 is **not accepted**; its multi-split robustness acceptance evidence remains incomplete.
- **M5d-c / HEART-012 Gate C: PASSED.** On the approved public-document corpus, the Transformer achieved test perplexity 5.710313 versus 14.430682 for the Bigram baseline.
- **Gate E (sample quality): NOT YET EVALUATED.** Full HEART-012 acceptance remains pending; see [HEART-012 Gate C Acceptance](docs/HEART-012-ACCEPTANCE.md).

These statements describe the repository and evidence available at this stage. Branch-level implementation or CI results do not imply that the corresponding work has been accepted or released.

## Specialist Domains

Each domain below is a **planned capability area**, not a claim that the feature is already implemented.

| Domain | Scope badge | Intended capabilities |
|---|---|---|
| **Software Engineering** | ![Planned](https://img.shields.io/badge/status-planned-blue) | Requirements analysis, architecture, coding, debugging, testing, and code review |
| **Project Management** | ![Planned](https://img.shields.io/badge/status-planned-blue) | Planning, task decomposition, milestones, risk tracking, and progress reporting |
| **Cybersecurity** | ![Ethical scope](https://img.shields.io/badge/scope-authorized%20testing-success) | Defensive security, secure configuration, threat modeling, and authorized testing in scoped environments |
| **Digital Art** | ![Planned](https://img.shields.io/badge/status-planned-blue) | Digital illustration, concept art, character design, pixel art, and visual design |
| **Animation & 3D** | ![Planned](https://img.shields.io/badge/status-planned-blue) | 2D/3D animation, Blender workflows, modeling, rigging, lighting, and rendering |
| **Media Production** | ![Planned](https://img.shields.io/badge/status-planned-blue) | Video editing, audio workflows, color grading, compositing, and visual effects |
| **Game Intelligence** | ![Research](https://img.shields.io/badge/status-research-orange) | Game-state understanding, strategy, decision-making, and permitted gameplay interaction |

Each specialist area will require dedicated tools, evaluations, and safety controls. Specialist modules are capability packages; they do not automatically require separate neural models.

## Engineering Principles

[![Rust First](https://img.shields.io/badge/engineering-Rust--first-orange?logo=rust)](https://www.rust-lang.org/)
[![Modular](https://img.shields.io/badge/design-modular-0F766E)](https://github.com/ahora8019/Sakura-Ai)
[![Reproducible](https://img.shields.io/badge/research-reproducible-success)](https://github.com/ahora8019/Sakura-Ai)
[![Test Driven](https://img.shields.io/badge/quality-test--driven-blue)](https://github.com/ahora8019/Sakura-Ai)
[![Safety](https://img.shields.io/badge/tools-permission--based-critical)](https://github.com/ahora8019/Sakura-Ai)

- **Rust-first:** Rust is the primary language for core systems and runtime components.
- **Independent model development:** The long-term target is a model trained from random initialization with Sakura-owned weights.
- **Modular by design:** Specialist capabilities should be independently testable and extendable.
- **Hardware-aware:** Plan for CPU-only execution and optional GPU acceleration, with explicit RAM/VRAM management.
- **Evidence-driven:** Features are considered complete only after documented tests and evaluations.
- **Safe tool use:** Apply least-privilege permissions, isolation, audit logs, and approval gates for sensitive actions.
- **Reproducible research:** Track datasets, licenses, training configurations, checkpoints, and evaluation results.

## High-Level Architecture

[![Architecture](https://img.shields.io/badge/architecture-proposed-8A5CF6)](https://github.com/ahora8019/Sakura-Ai)
[![Core](https://img.shields.io/badge/core-coordination-2563EB)](https://github.com/ahora8019/Sakura-Ai)
[![Runtime](https://img.shields.io/badge/runtime-resource--aware-0F766E)](https://github.com/ahora8019/Sakura-Ai)

- **Sakura Core** — request handling, policy enforcement, routing, and coordination.
- **Neural Engine** — model execution interfaces and compute backends.
- **Tokenizer** — text encoding and decoding.
- **Training Engine** — dataset processing, training, and checkpoint management.
- **Inference Engine** — model execution and generation.
- **Memory Engine** — working memory, durable project memory, and retrieval.
- **Resource Orchestrator** — CPU, RAM, GPU, and VRAM discovery and scheduling.
- **Agent Runtime** — bounded task execution, cancellation, and handoffs.
- **Tool System** — permissioned integrations with development and creative applications.
- **Specialist Modules** — domain-specific workflows, tools, and evaluations.

This is a proposed logical architecture. Component boundaries and technology choices remain subject to research and validation.

## Technology Direction

| Area | Direction | Badge |
|---|---|---|
| Primary language | Rust | ![Rust](https://img.shields.io/badge/Rust-primary-orange?logo=rust) |
| Primary OS | Linux | ![Linux](https://img.shields.io/badge/Linux-primary-FCC624?logo=linux&logoColor=black) |
| Secondary OS | Windows | ![Windows](https://img.shields.io/badge/Windows-planned-0078D6?logo=windows&logoColor=white) |
| Model objective | Train project-owned weights from random initialization | ![From scratch](https://img.shields.io/badge/training-from%20scratch-7C3AED) |
| Compute strategy | CPU baseline; optional, backend-specific GPU acceleration | ![Hardware aware](https://img.shields.io/badge/compute-hardware--aware-0F766E) |
| Architecture | Modular core with specialist capabilities | ![Modular](https://img.shields.io/badge/system-modular-success) |
| Development process | Git branches, focused changes, tests, and documented reviews | ![Quality](https://img.shields.io/badge/workflow-reviewed%20changes-blue) |

Rust is the project's implementation priority. Neural-network performance will still depend on the maturity and optimization of the selected compute backend and its kernels.

## Roadmap

[![Roadmap](https://img.shields.io/badge/roadmap-in%20progress-blue)](https://github.com/ahora8019/Sakura-Ai)
[![Milestones](https://img.shields.io/badge/milestones-acceptance--based-0F766E)](https://github.com/ahora8019/Sakura-Ai)
[![No ETA](https://img.shields.io/badge/schedule-no%20promised%20dates-lightgrey)](https://github.com/ahora8019/Sakura-Ai)

| # | Milestone | Status |
|---:|---|---|
| 1 | Repository foundation — project conventions, specifications, and agent workflow | ![Foundation](https://img.shields.io/badge/status-foundation-blue) |
| 2 | Feasibility research — Rust ML frameworks, hardware requirements, datasets, and training estimates | ![Research](https://img.shields.io/badge/status-research-orange) |
| 3 | Rust foundation — minimal workspace, CI, configuration, logging, and test conventions | ![Planned](https://img.shields.io/badge/status-planned-lightgrey) |
| 4 | Tokenizer prototype — deterministic encoding/decoding and edge-case tests | ![Planned](https://img.shields.io/badge/status-planned-lightgrey) |
| 5 | Neural prototype — a tiny network trained from random initialization | ![Planned](https://img.shields.io/badge/status-planned-lightgrey) |
| 6 | Small language model — reproducible data, training, checkpointing, and evaluation | ![Planned](https://img.shields.io/badge/status-planned-lightgrey) |
| 7 | Runtime foundations — inference, memory management, and resource discovery | ![Planned](https://img.shields.io/badge/status-planned-lightgrey) |
| 8 | Agent and tool system — permissioned tools, bounded execution, and auditability | ![Planned](https://img.shields.io/badge/status-planned-lightgrey) |
| 9 | Specialist modules — add and evaluate domains incrementally | ![Planned](https://img.shields.io/badge/status-planned-lightgrey) |

Milestones are acceptance-based, not date-based. See the [development roadmap](https://github.com/ahora8019/Sakura-Ai/blob/foundation/architecture-v0.1/docs/ROADMAP.md).

## Repository Structure

[![Documentation](https://img.shields.io/badge/docs-under%20development-blue)](https://github.com/ahora8019/Sakura-Ai)
[![Agent Workflow](https://img.shields.io/badge/agents-worklog%20tracked-0F766E)](https://github.com/ahora8019/Sakura-Ai)

The initial architecture and agent workflow are being documented on the `foundation/architecture-v0.1` branch.

- [Master Specification](https://github.com/ahora8019/Sakura-Ai/blob/foundation/architecture-v0.1/docs/MASTER_SPEC.md)
- [System Architecture](https://github.com/ahora8019/Sakura-Ai/blob/foundation/architecture-v0.1/docs/ARCHITECTURE.md)
- [Development Roadmap](https://github.com/ahora8019/Sakura-Ai/blob/foundation/architecture-v0.1/docs/ROADMAP.md)
- [Agent Instructions](https://github.com/ahora8019/Sakura-Ai/blob/foundation/architecture-v0.1/AGENTS.md)
- [Agent Worklog](https://github.com/ahora8019/Sakura-Ai/blob/foundation/architecture-v0.1/AGENT_WORKLOG.md)

## Development Workflow

[![Branching](https://img.shields.io/badge/git-feature%20branches-blue?logo=git)](https://git-scm.com/)
[![Testing](https://img.shields.io/badge/changes-tests%20required-success)](https://github.com/ahora8019/Sakura-Ai)
[![Worklog](https://img.shields.io/badge/progress-documented-0F766E)](https://github.com/ahora8019/Sakura-Ai)

- Use focused feature branches; do not develop directly on `main`.
- Keep changes small and reviewable.
- Add or update tests for behavior changes.
- Record architectural decisions and meaningful progress in the worklog.
- Never report a build, test, or benchmark as successful unless it was actually run.

## Project Status & Contributions

[![Early Stage](https://img.shields.io/badge/project-early%20stage-orange)](https://github.com/ahora8019/Sakura-Ai)
[![Contributions Closed](https://img.shields.io/badge/contributions-closed-lightgrey)](https://github.com/ahora8019/Sakura-Ai)

Sakura AI remains in its early architecture, implementation, and research phase. Specifications and development branches are subject to review and acceptance. External contributions are not open at this stage.

---

<div align="center">

[![Built step by step](https://img.shields.io/badge/built-step%20by%20step-8A5CF6?style=for-the-badge)](https://github.com/ahora8019/Sakura-Ai)
[![Measured by evidence](https://img.shields.io/badge/measured-by%20evidence-0F766E?style=for-the-badge)](https://github.com/ahora8019/Sakura-Ai)

**🌸 Sakura AI — Research. Engineer. Evolve.**

</div>
