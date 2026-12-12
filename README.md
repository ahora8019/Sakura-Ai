<div align="center">

# 🌸 Sakura AI

**An independent, Rust-first AI research and engineering project.**

[![Project Stage](https://img.shields.io/badge/stage-architecture%20%26%20research-8A5CF6?style=for-the-badge)](https://github.com/ahora8019/Sakura-Ai)
[![Primary Language](https://img.shields.io/badge/primary%20language-Rust-orange?style=for-the-badge&logo=rust&logoColor=white)](https://www.rust-lang.org/)
[![Research](https://img.shields.io/badge/focus-AI%20research-2563EB?style=for-the-badge)](https://github.com/ahora8019/Sakura-Ai)
[![Architecture](https://img.shields.io/badge/architecture-modular-0F766E?style=for-the-badge)](https://github.com/ahora8019/Sakura-Ai)
[![Training](https://img.shields.io/badge/model%20goal-from--scratch-7C3AED?style=for-the-badge)](https://github.com/ahora8019/Sakura-Ai)
[![Platforms](https://img.shields.io/badge/platforms-Linux%20%7C%20Windows-5572A5?style=for-the-badge&logo=linux&logoColor=white)](https://github.com/ahora8019/Sakura-Ai)
[![Repository](https://img.shields.io/badge/repository-private-lightgrey?style=for-the-badge&logo=github)](https://github.com/ahora8019/Sakura-Ai)

[![Made with Rust](https://img.shields.io/badge/built%20with-Rust-orange?logo=rust)](https://www.rust-lang.org/)
[![AI](https://img.shields.io/badge/domain-Artificial%20Intelligence-6D28D9)](https://github.com/ahora8019/Sakura-Ai)
[![Status](https://img.shields.io/badge/status-in%20development-blue)](https://github.com/ahora8019/Sakura-Ai)
[![Contributions](https://img.shields.io/badge/contributions-not%20open-lightgrey)](https://github.com/ahora8019/Sakura-Ai)

</div>

---

## Overview

Sakura AI is a long-term effort to build an independent, modular AI system with its own model architecture and project-owned weights, trained from random initialization.

The project is designed around a central core, a resource-aware runtime, and independently developed specialist modules. Its first milestones focus on sound engineering foundations and small, reproducible experiments—not claims of capabilities that have not yet been implemented or evaluated.

> **Current status:** Architecture and research stage. No executable AI engine or trained Sakura model has been released yet.

## Specialist Domains

| Domain | Intended capabilities |
|---|---|
| **Software Engineering** | Requirements analysis, architecture, coding, debugging, testing, and code review |
| **Project Management** | Planning, task decomposition, milestones, risk tracking, and progress reporting |
| **Cybersecurity** | Defensive security, secure configuration, threat modeling, and authorized testing in scoped environments |
| **Digital Art** | Digital illustration, concept art, character design, pixel art, and visual design |
| **Animation & 3D** | 2D/3D animation, Blender workflows, modeling, rigging, lighting, and rendering |
| **Media Production** | Video editing, audio workflows, color grading, compositing, and visual effects |
| **Game Intelligence** | Game-state understanding, strategy, decision-making, and permitted gameplay interaction |

These are planned specialist domains, not currently implemented features. Each will require dedicated tools, evaluations, and safety controls. Specialist modules are capability packages; they do not automatically require separate neural models.

## Engineering Principles

- **Rust-first:** Rust is the primary language for core systems and runtime components.
- **Independent model development:** The long-term target is a model trained from random initialization with Sakura-owned weights.
- **Modular by design:** Specialist capabilities should be independently testable and extendable.
- **Hardware-aware:** Plan for CPU-only execution and optional GPU acceleration, with explicit RAM/VRAM management.
- **Evidence-driven:** Features are considered complete only after documented tests and evaluations.
- **Safe tool use:** Apply least-privilege permissions, isolation, audit logs, and approval gates for sensitive actions.
- **Reproducible research:** Track datasets, licenses, training configurations, checkpoints, and evaluation results.

## High-Level Architecture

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

| Area | Current direction |
|---|---|
| Primary language | Rust |
| Primary OS | Linux |
| Secondary OS | Windows |
| Model objective | Train project-owned weights from random initialization |
| Compute strategy | CPU baseline; optional, backend-specific GPU acceleration |
| Architecture | Modular core with specialist capabilities |
| Development process | Git branches, focused changes, tests, and documented reviews |

Rust is the project's implementation priority. Neural-network performance will still depend on the maturity and optimization of the selected compute backend and its kernels.

## Roadmap

1. **Repository foundation** — project conventions, specifications, and agent workflow.
2. **Feasibility research** — Rust ML frameworks, hardware requirements, datasets, and training estimates.
3. **Rust foundation** — minimal workspace, CI, configuration, logging, and test conventions.
4. **Tokenizer prototype** — deterministic encoding/decoding and edge-case tests.
5. **Neural prototype** — a tiny network trained from random initialization.
6. **Small language model** — reproducible data, training, checkpointing, and evaluation.
7. **Runtime foundations** — inference, memory management, and resource discovery.
8. **Agent and tool system** — permissioned tools, bounded execution, and auditability.
9. **Specialist modules** — add and evaluate domains incrementally.

Milestones are acceptance-based, not date-based. See the [development roadmap](https://github.com/ahora8019/Sakura-Ai/blob/foundation/architecture-v0.1/docs/ROADMAP.md).

## Repository Structure

The initial architecture and agent workflow are being documented on the `foundation/architecture-v0.1` branch.

- [Master Specification](https://github.com/ahora8019/Sakura-Ai/blob/foundation/architecture-v0.1/docs/MASTER_SPEC.md)
- [System Architecture](https://github.com/ahora8019/Sakura-Ai/blob/foundation/architecture-v0.1/docs/ARCHITECTURE.md)
- [Development Roadmap](https://github.com/ahora8019/Sakura-Ai/blob/foundation/architecture-v0.1/docs/ROADMAP.md)
- [Agent Instructions](https://github.com/ahora8019/Sakura-Ai/blob/foundation/architecture-v0.1/AGENTS.md)
- [Agent Worklog](https://github.com/ahora8019/Sakura-Ai/blob/foundation/architecture-v0.1/AGENT_WORKLOG.md)

## Development Workflow

- Use focused feature branches; do not develop directly on `main`.
- Keep changes small and reviewable.
- Add or update tests for behavior changes.
- Record architectural decisions and meaningful progress in the worklog.
- Never report a build, test, or benchmark as successful unless it was actually run.

## Project Status & Contributions

Sakura AI is in its early architecture and research phase. The specifications are drafts and may change as experiments provide evidence.

The repository is currently private. External contributions are not open at this stage.

---

<div align="center">

**Built step by step. Measured by evidence. 🌸**

</div>
