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
**Implementation:** The Rust foundation includes a mandatory policy-evaluation gate before worker execution, with an exact-capability policy implementation that defaults unknown capabilities to deny, a permission-gated Tool interface, bounded AgentPlan/AgentPlanGraph contracts with atomic multi-request Scheduler submission and dependency-DAG validation, validated runtime configuration, bounded task lifecycle and FIFO scheduler, capability-based worker execution with a fallible event-sink contract connected to the durable append-only file event store, and subprocess worker adapter with bounded stdout and wall-clock timeout. Scheduler dispatch now waits for successful prerequisites, propagates failed prerequisites through dependent steps, and lets independent ready steps continue; policy preflight applies only to dependency-ready steps. The executor remains synchronous and has no parallel worker pool or scheduler-driven cancellation. Inter-step typed output binding, conditional branches, retry/recovery, and durable plan persistence/replay remain unimplemented. Subprocess execution is not an OS sandbox: filesystem/network restrictions, process-tree termination, and OS-level resource controls remain outstanding. GitHub Actions verifies formatting, Clippy, and tests on Linux. No accepted production model exists yet; HEART-011 has completed the SFL-001 small synthetic training/evaluation/persistence/runtime proof on an isolated research branch. The learning-data foundation now includes fail-closed trajectory eligibility, deterministic in-memory dataset building, immutable dataset publication and streaming integrity verification, plus a provenance-aware streaming JSONL importer and an append-only SQLite registry that resolves published trajectories across restarts. The registry stores metadata only and trusts the application publication service; it does not independently authenticate governance evidence or verify source event contents. The executor now persists policy and worker lifecycle events through the fallible FileEventStore adapter; event-to-learning projection, end-to-end redaction/governance adapters, near-duplicate detection, and broad-corpus model training remain pending.

See the roadmap for milestone details and remaining acceptance criteria.

## Development

All architectural and behavior changes should be made on focused branches, reviewed, and tested before merging into `main`. See [AGENTS.md](AGENTS.md) for the contribution and agent-continuity protocol.


## Neural experiment status

- **HEART-011 / SFL-001:** a reproducible synthetic bilingual learning loop completed on an isolated branch: 320 AdamW updates, best epoch 8, validation loss 5.560869 → 2.747418, and untouched test loss 2.606083 versus a train-only unigram baseline of 3.580431. Exact checkpoint round-trip and one-byte Core generation passed. This is a pipeline proof on a tiny corpus, not language-capability or production-model acceptance.

- **HEART-007:** the compact GRU validation study completed 30 runs across five partitions and six initialization seeds. Mean validation accuracy was 36.67%; results remain partition-sensitive on the same finite synthetic corpus and are not an independent generalization result.
- **HEART-008:** the frozen GRU-24 + parity model (2,574 parameters) completed 18 validation runs across three globally disjoint partitions and six initialization seeds. Aggregate validation accuracy was 53.67%; task means were ModularSum8 41.79%, AlternatingChecksum8 40.03%, and RollingProductOffset8 79.19%.
- The preregistered acceptance gate **failed**: split 77's AlternatingChecksum8 mean was 33.93%, below the required 35%. HEART-008 is therefore **NOT ACCEPTED / NOT PROMOTED**. The final-test partition was not accessed.
- Validation accuracy by sequence length, averaged across all 18 runs, was:

| Task | Length 3 | 4 | 5 | 6 | 7 | 8 |
|---|---:|---:|---:|---:|---:|---:|
| ModularSum8 | 44.44% | 42.04% | 41.00% | 42.64% | 41.69% | 38.89% |
| AlternatingChecksum8 | 43.64% | 40.51% | 40.47% | 38.40% | 38.87% | 38.31% |
| RollingProductOffset8 | 74.16% | 81.62% | 77.53% | 82.69% | 76.02% | 83.11% |

These are validation diagnostics, not new acceptance gates. The 18-run study took 416.342 seconds on hosted CI; this is not a mobile, ARM, GPU, or local-device benchmark. No production model or language capability is claimed.
