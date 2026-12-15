<div align="center">

# 🌸 Sakura AI

**An independent, Rust-first AI research and engineering project.**

![Stage](https://img.shields.io/badge/stage-foundation%20%26%20integration-8A5CF6?style=for-the-badge)
![Language](https://img.shields.io/badge/primary%20language-Rust-orange?style=for-the-badge&logo=rust&logoColor=white)
![Research](https://img.shields.io/badge/focus-independent%20AI%20research-2563EB?style=for-the-badge)
![Repository](https://img.shields.io/badge/repository-public-0F766E?style=for-the-badge&logo=github)

</div>

---

## Vision

Sakura AI is a long-term effort to build an independent, modular AI system with project-owned model weights trained from random initialization. It combines a Rust core, reproducible model research, permissioned tools, and specialist capability modules.

The target is a tool-using specialist system—not a thin wrapper around a hosted model API. Third-party models may assist research or comparison, but they are not the foundation of Sakura's target model.

## Current status — 15 December 2026

Sakura is in the **foundation, research, and integration-review phase**.

- The Rust workspace contains Core contracts, task scheduling, permission gates, audit/event storage, learning-data governance, dataset import/publication, and model/tokenizer boundaries.
- The current integration candidate is under review in [PR #7](https://github.com/ahora8019/Sakura-Ai/pull/7); focused hardening is proposed in [PR #9](https://github.com/ahora8019/Sakura-Ai/pull/9). Neither is represented as merged into `main`.
- HEART-009 is a deterministic byte-level BPE tokenizer prototype. Its 256-byte-only artifact is the current compatibility path for HEART-011; merged vocabularies require a compatible model output head.
- HEART-011 is a small decoder-only Transformer research prototype. It is not a trained or useful natural-language model and is not promoted as Sakura's production brain.
- HEART-008 did not pass its preregistered validation gate and is **not accepted / not promoted**.
- No production Sakura model or production release is claimed.

A green build or adapter test proves software contracts and integration behavior; it does not prove language competence.

## Architecture

The logical architecture is modular. Components are introduced when their contracts and acceptance tests are defined.

| Component | Responsibility |
|---|---|
| Sakura Core | Request lifecycle, policy, routing, and coordination |
| Neural Engine | Model interfaces and compute backends |
| Tokenizer | Deterministic encoding, decoding, and vocabulary compatibility |
| Training Engine | Dataset processing, optimization, checkpoints, and reproducibility |
| Inference Engine | Bounded model execution and generation |
| Memory Engine | Working context, durable memory, retrieval, and retention |
| Resource Orchestrator | CPU/RAM/GPU/VRAM discovery and scheduling |
| Agent Runtime | Bounded task execution, cancellation, and handoffs |
| Tool System | Permissioned adapters and auditability |
| Specialist Modules | Domain-specific workflows, tools, and evaluations |

These are proposed logical boundaries, not claims that every component is complete.

## Specialist domains

Planned capability areas include:

- Software engineering and project management
- Defensive and explicitly authorized cybersecurity
- Digital art and concept design
- 2D/3D animation and Blender workflows
- Video/audio production
- Game understanding and permitted interaction

Specialists are capability packages, not automatically separate neural models. Each requires dedicated tools, evaluation sets, permissions, and measurable acceptance criteria.

## Engineering principles

- **Rust-first:** Core and runtime systems prioritize Rust.
- **Independent model development:** the target weights are trained from random initialization.
- **Modular by design:** components remain independently testable and replaceable.
- **Evidence over claims:** features are complete only after documented acceptance.
- **Hardware-aware:** CPU is the baseline; accelerator support is backend-specific and measurement-led.
- **Permissioned execution:** least privilege, bounded work, audit trails, and human approval for high-impact actions.
- **Reproducible research:** record data provenance, licenses, configurations, seeds, checkpoints, and evaluations.

## Roadmap

| Milestone | Focus | Status |
|---|---|---|
| F0–F1 | Repository foundation and feasibility research | Partially complete; hardware/data decisions remain open |
| F2 | Rust Core foundation | In progress |
| L0 | Governed learning-data pipeline | Implemented foundation; end-to-end redaction/review gaps remain |
| F3 | Tokenizer prototype | Prototype exists; representative corpus evaluation remains open |
| F4–F5 | Neural prototype and small language model | Research; no accepted production model |
| F6 | Runtime and memory | Interfaces and prototypes exist; resource/runtime acceptance remains open |
| F7 | Agent and tools | Partial implementation; sandboxing, cancellation, and recovery gaps remain |
| F8 | Specialist framework | Planned |

See [the development roadmap](docs/ROADMAP.md) and [the integration roadmap](docs/INTEGRATION_ROADMAP.md).

## Development workflow

- Use focused branches; do not develop directly on `main`.
- Require tests for behavior changes and CI on the exact candidate commit.
- Keep research experiments separate from production Core dependencies.
- Do not merge overlapping integration branches in parallel.
- Keep `main` migrations reviewable and do not rewrite research history.
- Never claim a build, benchmark, or model capability unless it was actually verified.

See [AGENTS.md](AGENTS.md) and [AGENT_WORKLOG.md](AGENT_WORKLOG.md) for repository and continuity rules.

<div align="center">

**🌸 Sakura AI — Research. Engineer. Evolve.**

</div>
