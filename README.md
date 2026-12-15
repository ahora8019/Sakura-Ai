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

**Milestones:** Rust Core and agent/runtime foundations have substantial implementations; model and runtime acceptance gates remain open. See the roadmap for the exact boundaries.

**Implementation:** Sakura Core now includes mandatory policy evaluation, permission-gated tools, bounded AgentPlan DAGs, a durable append-only event store, cancellation-aware worker execution, bounded text output bindings between dependent steps, and an explicit role-aware prompt-format contract. Text bindings are capped at 32 KiB per output and 1 MiB retained in aggregate. ProcessWorker cancellation currently guarantees direct-child termination, not complete descendant process-tree termination; OS sandboxing, parallel worker execution, retry/recovery, and durable plan replay remain open. The learning-data foundation includes fail-closed trajectory eligibility, deterministic dataset building/publication, streaming integrity verification, provenance-aware JSONL import, and an append-only SQLite provenance registry. The registry still relies on the application publication service for evidence authentication and source-event verification.

**Model status:** HEART-011 is a one-block, 70,080-parameter decoder-only Transformer with byte-level next-byte training, finite-difference gradient checks, mini-batch updates, deterministic file-backed synthetic training, versioned model/optimizer/run checkpoints, and repeatable benchmarks. Its current verification uses synthetic fixtures only. No rights-cleared Persian/English training corpus has been selected, no real-corpus language evaluation has been completed, and HEART-011 is not an accepted or production language model. An opt-in bounded lexical near-duplicate/overlap audit, deterministic curator decision record, and reviewed file-backed dataset loader are implemented. The review hash is bound into the version-5 training manifest/checkpoint. Semantic paraphrase detection, authenticated reviewer identity for this experiment, and legal/source-rights verification remain outside this module.

See the roadmap for milestone details and remaining acceptance criteria.

## Development

All architectural and behavior changes should be made on focused branches, reviewed, and tested before merging into `main`. See [AGENTS.md](AGENTS.md) for the contribution and agent-continuity protocol.


## Neural experiment status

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
