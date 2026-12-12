# Sakura AI — Learning Architecture (Draft)

## 1. Purpose

This document defines the first boundary between Sakura's runtime experience and its future project-owned model-training system. It does not implement a neural model, tokenizer, optimizer, or automatic online learning.

The initial objective is a reproducible, offline pipeline that can turn selected and validated task trajectories into versioned training datasets.

## 2. Non-goals

- Do not train or fine-tune a model in this milestone.
- Do not update model weights during inference or after individual user interactions.
- Do not copy raw runtime logs directly into training corpora.
- Do not treat successful tool execution as proof that the model's reasoning or output was correct.
- Do not assume that user content, tool output, or repository content is safe or licensed for training.
- Do not add a heavyweight ML framework or external dataset dependency before a measured experiment requires it.

## 3. Three independently governed planes

### 3.1 Runtime telemetry and audit plane

The runtime records what actually happened: task lifecycle events, worker/capability identity, policy decisions, tool outcomes, errors, resource observations, and timestamps where available.

This plane is operational evidence. It must remain useful even when an event is ineligible for training. Audit retention and access controls are defined separately from dataset retention.

### 3.2 Learning data preparation plane

A separate pipeline consumes explicitly selected event/trajectory references and applies:

1. Source eligibility and provenance checks.
2. Consent, authorization, license, privacy, and policy checks.
3. Secret and personal-data detection/redaction.
4. Schema validation and normalization.
5. Outcome verification and quality evaluation.
6. Deduplication and contamination checks.
7. Human/evaluator review where the task requires it.
8. Dataset splitting and immutable versioning.

A raw event is never implicitly a training example. Rejected samples retain a rejection reason in pipeline metadata, not necessarily their sensitive payload.

### 3.3 Offline training and evaluation plane

A later training pipeline consumes only a published dataset version. It records model/configuration identity, tokenizer version, random seed, code revision, hardware, optimizer settings, checkpoints, and evaluation results.

Training outputs must pass held-out evaluation and regression checks before a model artifact can be promoted. Dataset preparation and training are reproducible, separately versioned operations.

## 4. Canonical trajectory envelope

The first exchange format should be versioned JSONL. One JSON object represents one candidate trajectory, not necessarily one raw runtime event.

Illustrative envelope:

```json
{
  "schema_version": "sakura.trajectory.v1",
  "trajectory_id": "opaque-stable-id",
  "source": {
    "event_store": "local-file-store",
    "event_sequence_start": 12,
    "event_sequence_end": 18
  },
  "task": {
    "task_type": "tool_assisted_task",
    "requested_capability": "code.review",
    "status": "completed"
  },
  "execution": {
    "worker_id": "review-worker",
    "attempt": 1,
    "outcome_code": "success"
  },
  "content": {
    "input_ref": "restricted-content-reference",
    "output_ref": "restricted-content-reference"
  },
  "governance": {
    "consent_status": "not_assessed",
    "license_status": "not_assessed",
    "privacy_status": "not_assessed",
    "eligibility": "pending"
  },
  "evaluation": {
    "quality_status": "not_evaluated",
    "score": null,
    "reviewer": null
  },
  "dataset": {
    "split": null,
    "dataset_version": null
  }
}
```

This is a conceptual schema, not a claim that these fields are already implemented. Content references should resolve through a separately access-controlled store; sensitive prompts and outputs should not be copied into ordinary telemetry by default.

## 5. Data eligibility state machine

Candidate samples move through explicit states:

- `discovered`: a candidate trajectory reference has been identified.
- `quarantined`: pending checks; not usable for training.
- `rejected`: ineligible, with a stable rejection reason.
- `redacted`: sensitive content has been removed or transformed.
- `validated`: schema, provenance, governance, and outcome checks passed.
- `reviewed`: required human/evaluator review passed.
- `published`: included in an immutable dataset version.

Only `published` samples may be consumed by training jobs. State transitions must be auditable and deterministic. A sample must return to quarantine if its source provenance, consent, or license status is later invalidated; published dataset versions remain immutable and are superseded by corrected versions.

## 6. Required governance gates

A candidate must be rejected or quarantined when any required check is unknown or fails:

- **Provenance:** identify the originating task/events and transformation history.
- **Authorization and consent:** establish that the data may be used for the intended training purpose.
- **License and rights:** verify dataset, tool-output, and third-party content terms.
- **Privacy:** detect and remove secrets and unnecessary personal data; restrict access to any retained source content.
- **Safety and policy:** exclude disallowed, harmful, or out-of-scope material under the approved dataset policy.
- **Quality:** verify the answer/outcome independently; execution success alone is insufficient.
- **Integrity:** validate schema, deduplicate, prevent train/evaluation leakage, and preserve split reproducibility.

Redaction is not a substitute for authorization. If a data-use right cannot be established, the sample must not be published.

## 7. Dataset versioning and splits

Each published dataset version should include a manifest containing:

- Dataset ID and immutable version.
- Schema version and preprocessing code revision.
- Source trajectory IDs or privacy-preserving references.
- Inclusion/exclusion counts and reason categories.
- Governance policy version.
- Deduplication method/version.
- Train/validation/test split method, seed, and counts.
- Content checksums and creation timestamp.

Splits must be deterministic and grouped by source/task where needed to prevent near-duplicate leakage. Evaluation data must not be used for training or prompt-tuning. Corrections create a new dataset version; they do not silently mutate an existing published version.

## 8. Training job contract (future)

A future offline training run should declare:

- Dataset ID/version and checksum.
- Model architecture/configuration revision.
- Tokenizer revision.
- Training code revision.
- Random seed and deterministic settings where supported.
- Optimizer, learning-rate schedule, batch/sequence limits.
- Hardware/software environment and resource limits.
- Checkpoint cadence and recovery metadata.
- Evaluation suite/version and baseline.
- Final artifact checksum and promotion decision.

A model artifact is not releasable merely because the loss decreased. It must pass held-out quality, safety, capability, and regression evaluations.

## 9. Feedback loop

The intended controlled loop is:

Runtime execution -> telemetry/audit -> candidate selection -> governance and quality gates -> published dataset version -> offline training -> evaluation -> reviewed model artifact.

The loop is intentionally not:

User interaction -> immediate weight update.

No online weight updates are authorized by this architecture. Runtime feedback may improve future datasets only after selection, validation, and versioning.

## 10. Resource-aware first experiment

The first eventual proof should be small and synthetic, generated by Sakura itself, with no external corpus dependency. It should validate JSONL parsing, schema rejection, deterministic preprocessing, dataset manifests, and a tiny model experiment only after the data path is stable.

The project must measure peak RAM, CPU time, storage, and wall-clock duration on the actual target device. A possible 8 GB Android phone is not a confirmed training target; no device-specific performance claim is made here.

## 11. Implementation sequence

1. Approve and stabilize the trajectory schema and governance states.
2. Implement a dependency-light schema/validation module with unit tests.
3. Add deterministic JSONL import/export and manifest generation.
4. Add redaction and eligibility interfaces; fail closed when governance status is unknown.
5. Add deterministic deduplication and split generation.
6. Build a synthetic fixture corpus and verify end-to-end dataset publication.
7. Only then select and implement the first training backend and tiny-model experiment.

## 12. Current implementation status

The Rust metadata contract and fail-closed eligibility lifecycle are implemented in sakura-core::learning. sakura-core::dataset now constructs deterministic JSONL Train/Validation/Test partitions from TrainingExample values that can only be created from published trajectory candidates. It validates split ratios and metadata, rejects duplicate trajectory IDs, removes exact duplicate content before splitting, keeps each group in one partition using a seeded SHA-256 assignment, and emits a manifest with counts, per-split SHA-256 checksums, preprocessing revision, and explicit split/deduplication strategy identifiers. The caller must provide a stable group ID for each source/conversation lineage; the split isolation guarantee depends on this key being correct. The manifest and JSONL partitions are returned as in-memory artifacts. DatasetStore now verifies manifest consistency, split checksums, and record counts, then writes the four files into a same-filesystem staging directory, syncs file and directory contents, and atomically renames the completed directory into an immutable dataset_id/version location. Existing versions are not intentionally overwritten, invalid path components are rejected, and failed pre-publication writes trigger best-effort staging cleanup. A parent-directory sync failure after rename is reported as durability-uncertain because publication may already be visible.

The builder does not perform PII detection/redaction or verify consent, authorization, or licenses. The caller must provide content already reviewed and redacted through the upstream governance process. The builder does not accept raw runtime events. Exact duplicate removal is not semantic/near-duplicate detection. A synthetic end-to-end integration test now exercises the full candidate lifecycle (redaction, governance and quality validation, review, publication), conversion to a TrainingExample, dataset construction, and presence of the published trajectory in exactly one JSONL partition.

GitHub Actions run #158 (ID 48942804346) passed formatting, Clippy with warnings denied, and all 81 tests after correcting two eligibility-test fixtures to satisfy the redaction precondition. Run #161 (ID 48942919656), which includes the end-to-end fixture, passed formatting, Clippy, and the full workspace suite: 82 passed, 0 failed. The latest verified source-code change is commit 14aaef7b195a562e5a2afc3c67b1564c432a0d89 on foundation/architecture-v0.1.

The runtime event store is not automatically exported to this pipeline. DatasetBuilder still accepts all examples in a Vec and returns all split bytes in memory; exact duplicate tracking is also in-memory. The persistent writer now covers staged publication, checksum/count verification, immutable version paths, and filesystem sync attempts. It persists an already-built in-memory artifact: it does not bound peak memory, stream input, or remove the builder's O(N) sort/deduplication state. JSONL import, external sorting or a disk-backed deduplication index, runtime-event-store ingestion, and cross-process publication coordination remain future work. Tokenizer, model, optimizer, checkpoint manager, and training job do not exist yet.


## 13. Persistent dataset publication

DatasetStore is the persistence boundary for an already-created DatasetArtifact. It stores `train.jsonl`, `validation.jsonl`, `test.jsonl`, and `manifest.json`.

The store validates dataset/version path components, checks that the serialized manifest matches the artifact manifest, verifies each partition's SHA-256 and line count, writes files with create-new semantics, syncs each file and the staging directory, and renames the complete staging directory into the final version path. It then syncs the containing directory. If that final sync fails, the API returns `dataset_store.durability_uncertain`: the directory may already be visible, but crash durability could not be confirmed.

This is atomic publication of a completed in-memory artifact, not bounded-memory dataset construction. The store currently targets filesystems that support directory syncing and same-filesystem atomic directory rename; cross-process coordination, crash-recovery cleanup of abandoned staging directories, Windows-specific durability verification, and a streaming/external-memory builder are not claimed.


DatasetStore also exposes `verify(dataset_id, version)`, which parses the persisted manifest and checks its canonical serialization, requested identity, all three partition checksums, and record counts. It rejects symlinked version directories, manifests, and partition files during verification. This detects partition tampering relative to the manifest; it is not cryptographic authenticity because the manifest itself is not signed. Verification currently reads each partition fully into memory.


## 14. Bounded streaming verification

Persisted partition verification now reads each JSONL file through a buffered reader rather than loading the full partition into memory. SHA-256 and record counts are updated incrementally. A configurable maximum record size is enforced before the line buffer grows beyond the caller's limit; the default `DatasetStore::verify` limit is 1 MiB per serialized record.

Each record must be newline-terminated, valid JSON, match the current dataset-example schema, contain all required non-empty string fields, and contain no unknown fields. Verification uses a private ingestion envelope rather than deserializing into `TrainingExample`; it therefore cannot reconstruct or bypass the published-trajectory eligibility gate. The parser retains only one bounded record at a time, plus buffered I/O and parser allocations.

`DatasetStore::verify_streaming(dataset_id, version, max_record_bytes)` exposes the explicit bound. `verify` delegates to it with `DEFAULT_MAX_JSONL_RECORD_BYTES`. New stable errors distinguish oversized records from malformed or unterminated JSONL records.

This closes the previous full-partition RAM use in persisted verification. It does **not** make `DatasetBuilder::build(Vec<TrainingExample>)` a streaming importer or bounded-memory dataset constructor: sorting, exact deduplication, and final artifact construction remain in-memory. A provenance-aware ingestion API, disk-backed/external-memory deduplication, and signed manifest authenticity remain separate work. The manifest itself is still unsigned, so a party able to replace both the data and manifest can recompute matching checksums.
