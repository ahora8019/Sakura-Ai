# Sakura AI 🌸

An independent, Rust-first, modular AI research and engineering project.

Sakura AI aims to develop project-owned model weights trained from random initialization, coordinated by a modular core and specialist capabilities. It is designed to grow from reproducible small-scale experiments toward a tool-using specialist system.

## Initial specialist domains

- Software engineering
- Project management
- Defensive and authorized cybersecurity
- Digital art and concept design
- 2D/3D animation and Blender production
- Video and audio post-production
- Game understanding, strategy, and permitted interaction

Specialists are capability modules, not automatically separate neural models. Each capability must be validated with dedicated tools and evaluations.

## Project principles

- Rust-first implementation
- Linux primary, Windows secondary
- Independent model-training objective
- Hardware-aware CPU/RAM/GPU/VRAM management
- Modular architecture and measurable acceptance criteria
- Safe, permissioned tool execution
- Reproducible experiments and transparent limitations

## Documentation

- [Master Specification](docs/MASTER_SPEC.md)
- [System Architecture](docs/ARCHITECTURE.md)
- [Development Roadmap](docs/ROADMAP.md)
- [Agent Instructions](AGENTS.md)
- [Agent Worklog](AGENT_WORKLOG.md)

## Current status

**Milestone:** F2 — Rust foundation (in progress)  
**Implementation:** The Rust foundation now includes a policy-decision contract, permission-gated Tool interface, exact-capability Agent contract, validated runtime configuration, a bounded task lifecycle and FIFO scheduler, capability-based worker execution, a durable append-only event store, and a subprocess worker adapter with bounded stdout and wall-clock timeout. The executor remains synchronous and has no parallel worker pool or scheduler-driven cancellation. Subprocess execution is not an OS sandbox: filesystem/network restrictions, process-tree termination, and OS-level resource controls remain outstanding. GitHub Actions verifies formatting, Clippy, and tests on Linux. No trained model exists yet; the initial executable learning-data pipeline now supports governed trajectory eligibility and deterministic in-memory JSONL dataset construction. The initial learning architecture separates runtime audit telemetry from governed, versioned training datasets and offline model training. The core now contains a fail-closed trajectory eligibility state machine and a deterministic JSONL dataset builder with group-aware splits and SHA-256 manifests. Dataset persistence, runtime-event ingestion, and model training remain pending; the latest learning commits still require CI verification.

See the roadmap for milestone details and remaining acceptance criteria.

## Development

All architectural and behavior changes should be made on focused branches, reviewed, and tested before merging into `main`. See [AGENTS.md](AGENTS.md) for the contribution and agent-continuity protocol.
