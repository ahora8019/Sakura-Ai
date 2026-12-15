# ADR-0003: Separate Runtime Telemetry from Training Data

- **Status:** Proposed
- **Date:** 2026-12-12
- **Decision owners:** Product Owner and project maintainers

## Context

Sakura's runtime now has task/worker events and a durable append-only event store. Future project-owned model training will need execution examples and feedback. Treating every runtime event as training data would create privacy, consent, licensing, quality, leakage, and audit-integrity risks. Runtime records also serve operational and forensic purposes that differ from model-training needs.

## Decision

Adopt three separately governed planes:

1. Runtime telemetry/audit records what happened.
2. Learning-data preparation selects, redacts, validates, evaluates, deduplicates, and versions candidate trajectories.
3. Offline training consumes only immutable, published dataset versions and emits evaluated model artifacts.

Unknown governance status fails closed: a candidate remains quarantined or is rejected. Redaction alone does not grant training rights. Runtime success is not a quality label. No automatic online weight updates are part of the initial architecture.

Use a versioned JSONL trajectory envelope as the initial interchange format, with content references separated from ordinary telemetry. Publish dataset manifests with provenance, preprocessing revision, governance policy, split seed/counts, and checksums.

## Consequences

### Positive
- Audit logs remain operationally trustworthy and are not rewritten to suit training.
- Training examples have explicit provenance, eligibility, quality, and version history.
- Dataset and model experiments can be reproduced and evaluated offline.
- The first data pipeline can be implemented without selecting a neural backend.

### Costs and limitations
- The pipeline adds explicit review and data-governance steps.
- Some otherwise useful runtime examples will be excluded when rights or quality cannot be established.
- Dataset versioning and leakage prevention require additional storage and tooling.
- This ADR does not implement the pipeline or authorize any specific dataset.

## Rejected alternatives

- **Train directly from raw logs:** rejected due to privacy, rights, noise, and audit-integrity risks.
- **Update weights after each interaction:** rejected for the initial system due to uncontrolled feedback, poisoning, reproducibility, and regression risks.
- **Adopt a heavyweight ML framework now:** deferred until the data path and a measurable training experiment justify it.

## Revisit when

The trajectory schema, governance policy, and synthetic end-to-end dataset proof are implemented and tested. Revisit the training backend only when the target hardware and experiment requirements are confirmed.
