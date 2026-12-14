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
**Implementation:** The Rust foundation includes a policy-decision contract, permission-gated Tool interface, exact-capability Agent contract, validated runtime configuration, bounded task lifecycle and FIFO scheduler, capability-based worker execution, durable append-only event store, and subprocess worker adapter with bounded stdout and wall-clock timeout. The executor remains synchronous and has no parallel worker pool or scheduler-driven cancellation. Subprocess execution is not an OS sandbox: filesystem/network restrictions, process-tree termination, and OS-level resource controls remain outstanding. GitHub Actions verifies formatting, Clippy, and tests on Linux. No trained model exists yet. The learning-data foundation now includes fail-closed trajectory eligibility, deterministic in-memory dataset building, immutable dataset publication and streaming integrity verification, plus a provenance-aware streaming JSONL importer and an append-only SQLite registry that resolves published trajectories across restarts. The registry stores metadata only and trusts the application publication service; it does not independently authenticate governance evidence or verify source event contents. Runtime-event-store integration, end-to-end redaction/governance adapters, near-duplicate detection, and model training remain pending.

See the roadmap for milestone details and remaining acceptance criteria.

## Development

All architectural and behavior changes should be made on focused branches, reviewed, and tested before merging into `main`. See [AGENTS.md](AGENTS.md) for the contribution and agent-continuity protocol.


**Tokenizer research status:** A deterministic byte-fallback BPE prototype, versioned vocabulary artifact, explicit Unicode policy, and a synthetic held-out evaluation harness are implemented on `foundation/architecture-v0.1`. The current corpus is a smoke fixture only; representative corpus evaluation and target-device resource measurements remain open. See [Tokenizer evaluation protocol](data/tokenizer_eval/v0.1/README.md) and [latest smoke results](data/tokenizer_eval/v0.1/RESULTS.md).
