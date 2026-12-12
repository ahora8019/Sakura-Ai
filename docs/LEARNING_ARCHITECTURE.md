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

The runtime event store is not automatically exported to this pipeline. The original `DatasetBuilder` API still accepts all examples in a `Vec` and returns all split bytes in memory; its sort, exact-deduplication index, and final artifact remain O(N) in-memory. A separate `DatasetImporter` now provides a provenance-aware streaming path with a disk-backed exact-deduplication index and incremental partition writers; see Section 15. No near-duplicate detector or automatic runtime-event-store adapter exists yet. Tokenizer, model, optimizer, checkpoint manager, and training job do not exist yet.


## 13. Persistent dataset publication

DatasetStore is the persistence boundary for an already-created DatasetArtifact. It stores `train.jsonl`, `validation.jsonl`, `test.jsonl`, and `manifest.json`.

The store validates dataset/version path components, checks that the serialized manifest matches the artifact manifest, verifies each partition's SHA-256 and line count, writes files with create-new semantics, syncs each file and the staging directory, and renames the complete staging directory into the final version path. It then syncs the containing directory. If that final sync fails, the API returns `dataset_store.durability_uncertain`: the directory may already be visible, but crash durability could not be confirmed.

This is atomic publication of a completed in-memory artifact, not bounded-memory dataset construction. The store currently targets filesystems that support directory syncing and same-filesystem atomic directory rename; cross-process coordination, crash-recovery cleanup of abandoned staging directories, Windows-specific durability verification, and a streaming/external-memory builder are not claimed.


DatasetStore also exposes `verify(dataset_id, version)`, which parses the persisted manifest and checks its canonical serialization, requested identity, all three partition checksums, and record counts. It rejects symlinked version directories, manifests, and partition files during verification. This detects partition tampering relative to the manifest; it is not cryptographic authenticity because the manifest itself is not signed. Persisted verification is now streaming and record-bounded; see Section 14.


## 14. Bounded streaming verification

Persisted partition verification now reads each JSONL file through a buffered reader rather than loading the full partition into memory. SHA-256 and record counts are updated incrementally. A configurable maximum record size is enforced before the line buffer grows beyond the caller's limit; the default `DatasetStore::verify` limit is 1 MiB per serialized record.

Each record must be newline-terminated, valid JSON, match the current dataset-example schema, contain all required non-empty string fields, and contain no unknown fields. Verification uses a private ingestion envelope rather than deserializing into `TrainingExample`; it therefore cannot reconstruct or bypass the published-trajectory eligibility gate. The parser retains only one bounded record at a time, plus buffered I/O and parser allocations.

`DatasetStore::verify_streaming(dataset_id, version, max_record_bytes)` exposes the explicit bound. `verify` delegates to it with `DEFAULT_MAX_JSONL_RECORD_BYTES`. New stable errors distinguish oversized records from malformed or unterminated JSONL records.

This closes the previous full-partition RAM use in persisted verification. It does **not** make `DatasetBuilder::build(Vec<TrainingExample>)` a streaming importer or bounded-memory dataset constructor: sorting, exact deduplication, and final artifact construction remain in-memory. The separate importer described in Section 15 now supplies a provenance-aware streaming ingestion path and disk-backed exact deduplication. The manifest remains unsigned, so a party able to replace both the data and manifest can recompute matching checksums; v2 payload digests detect content changes relative to the trusted resolver's digest, but are not signatures or publisher authentication.


## 15. Provenance-aware streaming import

`DatasetImporter` is the streaming ingestion path for governed trajectories. It is intentionally separate from `DatasetBuilder::build(Vec<TrainingExample>)`; existing callers of the in-memory builder keep their current behavior.

### 15.1 Import envelope and trust boundary

The input format is strict JSONL with schema identifier `sakura.learning-import.v1`. Each newline-terminated record contains a trajectory ID, group ID, task type, requested capability, source reference, inclusive event-sequence range, input text, and target text. Unknown fields, malformed JSON, empty required fields, invalid event ranges, blank records, unterminated records, and records over the configured byte limit abort the whole import. Records are not silently skipped.

The import file is untrusted. Its source reference, group ID, task metadata, event range, and text are claims only. Before accepting a record, the importer calls the application-provided `PublishedTrajectoryResolver` using the trajectory ID. The resolver is a trusted integration boundary: its implementation must load authoritative publication/governance metadata from the application's source of record, verify the original redaction, authorization, consent, licensing, privacy, quality, and review evidence, and return a `PublishedTrajectory` only for an actually published candidate. A resolver that simply reconstructs a published candidate from the import file would defeat this boundary and is not a valid production adapter.

The returned trajectory binds the published candidate to an authoritative source reference, stable group ID, and canonical SHA-256 digest of the reviewed input/target pair. The importer compares the candidate ID, task type, capability, inclusive event range, source reference, group ID, and digest against the input record. A missing resolver result, resolver outage, resolver integrity failure, or any mismatch fails closed and prevents publication.

### 15.2 Content binding

The canonical `training_payload_sha256(input, target)` function hashes the UTF-8 input and target fields separately, prefixing each field with its 8-byte big-endian byte length. Length-prefixing makes field boundaries unambiguous. The digest is supplied by the trusted resolver, never trusted from the import file, and recomputed by the importer before the record is admitted to deduplication.

After provenance checks, the importer still calls `TrainingExample::from_published`. It does not deserialize JSON directly into `TrainingExample`, so persisted input cannot bypass the published-candidate construction path.

The output schema is `sakura.dataset-example.v2`. Each record preserves its source reference, payload digest, and event-sequence range under a nested provenance object. `DatasetStore::verify` accepts both v1 and v2 artifacts; for v2 it recomputes the payload digest from the persisted input and target as well as validating the partition checksum, JSONL shape, record count, and manifest identity.

The digest is an integrity binding to the digest returned by the trusted resolver; it is not a digital signature. If an attacker can replace the record, its digest, and the unsigned manifest together, this format alone cannot authenticate the publisher.

### 15.3 Disk-backed exact deduplication and deterministic splits

The importer uses an ephemeral SQLite database inside the unpublished staging directory. Its page cache is configurable (default 8,192 KiB), temporary storage is file-backed, and memory mapping is explicitly disabled. A primary-key table rejects duplicate trajectory IDs. A second table plus a SHA-256 index locates exact-content candidates. The importer also compares task type, capability, input, and target text in SQL, so a hash collision cannot cause distinct payloads to be discarded as duplicates.

For exact duplicate payloads with different trajectory IDs, the lexicographically lowest trajectory ID is kept as a deterministic representative regardless of input order. Its trusted group/provenance metadata becomes the retained record's metadata. The retained group is assigned to Train, Validation, or Test using the existing seeded group-split algorithm; all records sharing the same group ID therefore use the same partition assignment.

The completed deduplication table is read in trajectory-ID order. Each partition is written incrementally by a buffered writer; each serialized output record is checked against the same configured record-size cap, while SHA-256 and count values are accumulated incrementally. The importer creates the manifest only after all three partition files have been flushed and synced. The SQLite database and any sidecars are removed before the final staging directory is atomically published.

### 15.4 Resource and publication guarantees

Default import options cap each input and output JSONL record at 1 MiB and set the SQLite page cache to 8,192 KiB. Both are configurable. The full corpus is not loaded into a `Vec`; exact-dedup state and ordered output traversal live in SQLite, and output partitions are streamed to disk. Publication uses the `DatasetStore` staging/rename boundary: an invalid record, provenance failure, storage error, or serialization failure aborts before the final dataset version becomes visible.

These values are bounded working-set controls, not a hard process RSS limit. The caller's `BufRead` implementation, resolver implementation, allocator, JSON parser, SQLite internals, and operating system buffers also consume memory. The resolver must avoid retaining the complete corpus in memory if end-to-end memory bounds are required.

The importer does not itself redact content, decide consent, grant licenses, or prove that a resolver's records are genuine; it relies on the trusted resolver to enforce those prerequisites. Both the existing and generated publication paths reject a statically symlinked dataset-parent directory. This is not descriptor-based path confinement and does not eliminate time-of-check/time-of-use symlink races. The importer does not automatically ingest `FileEventStore`, coordinate concurrent processes publishing the same dataset version, recover abandoned staging directories after a crash, detect semantic near-duplicates, or authenticate unsigned manifests. Filesystem atomic rename and directory-sync behavior still requires target-platform verification. The original `DatasetBuilder` remains an in-memory API; use `DatasetImporter` for the streaming path.


## 16. Persistent provenance registry

`ProvenanceRegistry` is a local SQLite-backed, append-only metadata catalog for trajectories that have already reached the `Published` state. It implements `PublishedTrajectoryResolver`, so the streaming importer can resolve a trajectory after the registry process has been closed and reopened.

### 16.1 Stored contract

The version-1 registry stores only:
- trajectory ID, task type, and requested capability;
- inclusive event-sequence start/end;
- opaque source reference and stable group ID;
- canonical SHA-256 digest of the reviewed input/target payload.

Raw input and target text are deliberately not copied into the registry. Event sequence numbers are stored as eight-byte big-endian BLOBs so the full Rust `u64` range is preserved without SQLite's signed 64-bit integer limit.

The registry uses SQLite `application_id` and `user_version` to identify its file and schema. Unknown versions are rejected rather than silently reinitialized. Opening a registry runs SQLite's bounded `quick_check(1)`. The database uses DELETE journaling, FULL synchronous mode, a five-second busy timeout, disabled memory mapping, and file-backed temporary storage.

### 16.2 Publication and resolution

`ProvenanceRegistry::open(path)` creates a new registry file or validates an existing one. The parent must already exist and must not be a symlink; the database path must be a regular file and cannot itself be a symlink. These are static path checks, not descriptor-based confinement, and do not eliminate TOCTOU races.

`register_published(&trajectory)` inserts a complete published metadata record inside an IMMEDIATE SQLite transaction. The trajectory ID is unique; duplicate IDs are rejected and never overwritten. SQL triggers reject UPDATE and DELETE, making the public registry schema append-only. SQLite locking serializes local concurrent writers; this is not distributed coordination.

`resolve(trajectory_id)` returns the published metadata projection or `None`. The resolver implementation maps an unavailable database to `ProvenanceResolutionError::Unavailable` and malformed stored metadata to `IntegrityFailure`, so the importer continues to fail closed. The projection is reconstructed through a crate-private constructor; external callers still need the ordinary candidate eligibility lifecycle to create a new published candidate.

### 16.3 Trust boundary and limitations

The registry is a durable publication index, not an independent authorization authority. Its integrity depends on the application service allowed to call `register_published`. A caller that can fabricate a `PublishedTrajectory` can register fabricated publication metadata; this crate does not authenticate the caller or independently verify consent, licensing, redaction, privacy, quality, or human-review evidence.

The registry stores references and a content digest, not the underlying event records or governance evidence. It does not yet fetch and verify the referenced range from `FileEventStore`, persist signed reviewer/consent records, support revocation, sign records, or provide tamper evidence against an attacker who can modify the SQLite file and its schema. SQL triggers protect against accidental/API-level mutation, not a database owner who can drop the triggers. The database is local to one host; no replication or distributed writer protocol is provided.

The importer can now use a persistent resolver across process restarts, but a production deployment still needs a trusted publication service and a source adapter that verifies event-store contents and governance evidence before registration.


## 17. Trusted publication adapter

`TrustedPublicationService` is the production application boundary in front of `ProvenanceRegistry::register_published`. It accepts a candidate that is already `Reviewed`, the reviewed input/target text for the duration of the call, authoritative source/group references, the inclusive event range and claimed runtime task ID, and a `GovernanceEvidence` snapshot.

Before registration, the service:
- requires all six evidence decisions (authorization, consent, license, privacy, quality, and review) to be explicitly `Approved`;
- requires non-empty reviewer and evidence references;
- requires the request range to be valid and exactly match the candidate's range;
- verifies every event in the inclusive range exists in the opened `FileEventStore`, is contiguous, and belongs to the claimed task ID;
- recomputes `training_payload_sha256(input, target)` itself;
- transitions the reviewed candidate to `Published`, constructs the metadata-only `PublishedTrajectory`, and only then calls `register_published`.

The event log remains sequence/kind/task-ID/detail metadata. Event detail is never interpreted as training input or target text. Input and target are held only while the digest is computed; neither the event store nor provenance registry receives the text.

`GovernanceEvidence` is a serializable snapshot that the trusted caller must load from its persisted, access-controlled governance source. The adapter checks the six statuses and non-empty opaque references, but it does not fetch or cryptographically authenticate the evidence, prove the identity of the caller/reviewer, or persist the evidence body. A non-empty `evidence_ref` is a reference, not a signature. The production integration must supply this value from the authoritative persisted source; arbitrary in-memory construction is not proof of approval.

The public low-level `register_published` method remains available for compatibility and trusted tests. It does not enforce this adapter's checks. Production publication must go through `TrustedPublicationService`; the registry itself remains a metadata index, not a publisher-authentication authority.

The adapter does not add event-format changes, signatures, revocation, redaction, or process-level caller authentication. Static file-store validation and SQLite path checks retain their previously documented TOCTOU limitations.


## 18. Dataset quality report and immutable decisions

`DatasetQualityService` audits an already-published version; it is not another dataset builder. `evaluate(dataset_id, version)` first calls the existing streaming `DatasetStore::verify`, scans the persisted Train/Validation/Test JSONL partitions, and verifies the version again before recording a decision.

The deterministic report restates dataset ID/version, manifest schema, seed, preprocessing revision, and each split's count and SHA-256. It also confirms trajectory-ID uniqueness and group isolation across splits. It retains collision references (split and trajectory IDs), not the matching text.

The one cross-split normalized-equality algorithm is `normalized-whitespace-lowercase-v1`: Unicode whitespace is trimmed/collapsed with `split_whitespace`, and each character uses Rust standard-library `char::to_lowercase`. The normalized input/target pair is compared across different splits only. Same-split matches are not contamination hits. This is not full Unicode case folding or Unicode normalization; the algorithm ID deliberately says lowercase rather than claiming full case-fold semantics. There are no embeddings or semantic similarity checks.

A cross-split normalized collision, duplicate trajectory ID, or group appearing in multiple splits produces `Quarantined`. A clean report produces an explicit `Accepted`; `reject` records an explicit `Rejected` decision with a non-empty reason. Decisions and canonical report bytes are stored in the separate `.sakura-dataset-quality.sqlite3` sidecar, keyed by dataset ID and version. SQLite triggers reject normal UPDATE/DELETE attempts. Repeating the exact same report is idempotent; a different decision/report for that version is an invalid transition. No sidecar row means Unknown, never Accepted.

The sidecar is separate from the immutable dataset directory contents. Quarantine/rejection never rewrites or deletes the dataset files. Every evaluate/reject/decision operation verifies the dataset version first; checksum or record verification failure prevents a decision from being recorded or read as accepted. Tests include a rechecksummed group-leakage fixture, an un-rechecksummed checksum-tampering fixture, terminal reject-to-accept rejection, and byte-for-byte report stability.

The scanner reads one bounded JSONL record at a time (1 MiB default), but its in-memory sets/maps retain trajectory IDs, group IDs, and normalized content keys. Its index memory is therefore O(N) in the number and size of unique examples; it is not a hard bounded-RSS or disk-backed quality index. The report hash is a deterministic integrity checksum, not a signature. Sidecar triggers do not protect against a database owner who can replace the file or drop the triggers. Static symlink checks do not eliminate TOCTOU races. PII detection, semantic near-duplicates, full Unicode case folding, signed manifests, and training/model code remain out of scope.


### 18.1 Post-implementation integrity review — SAKURA-LEARNING-013

A follow-up review found that reading only the `decision` column from the quality sidecar was insufficient: a damaged or inconsistent stored report could otherwise be presented as an Accepted decision. `DatasetQualityService::decision` now reads the complete row and fails closed unless the report JSON parses, reserializes to the exact stored canonical bytes, matches the row's dataset/version/decision/reason/digest, has a valid recomputed report-body SHA-256, and has a collision count matching its collision list.

The decision lookup also compares the stored report's manifest schema, seed, preprocessing revision, per-split counts, and per-split checksums against the manifest returned by the current streaming `DatasetStore::verify`. Therefore, a dataset version whose contents and manifest were both changed and rechecksummed cannot continue to reuse an earlier Accepted sidecar decision.

A regression fixture deliberately drops and recreates the normal UPDATE trigger to simulate sidecar report corruption while preserving the expected schema; malformed report bytes must return `dataset_quality.corrupt_report`. Another fixture changes a persisted record, recomputes its partition checksum and manifest, and proves that the previous decision no longer matches the verified version.

This is integrity validation, not authentication: an owner who can replace the dataset and sidecar can also recompute unsigned checksums and forge a self-consistent report. The sidecar remains local and unsigned; signatures, trusted key management, and owner-resistant authenticity are not implemented.


## 19. Trusted source and governance authority boundary — SAKURA-LEARNING-014

The publication adapter now requires two independently supplied host-authority interfaces:

- `TrustedSourceResolver` resolves a `source_ref` to a `TrustedSourceRecord`. Publication proceeds only when the resolved reference matches exactly, the record binds to the same opened `FileEventStore` path, and the request's group ID matches the source's isolation group.
- `GovernanceEvidenceResolver` resolves the opaque evidence reference to the canonical governance record. The service requires the record to match the exact trajectory ID, task ID, source reference, and group ID being published. All six governance decisions must be explicitly Approved, and reviewer/evidence references must be non-empty.

The request's governance snapshot is not an authority: it can only make the gate stricter. The service resolves the canonical record independently and checks its publication scope before registering provenance. Resolver absence, backend unavailability, integrity failure, mismatched source identity, missing evidence, and scope mismatch all fail closed with stable error codes.

The resolver traits are capability boundaries, not persistence implementations. The host application must implement them over its own access-controlled, durable source registry and governance evidence store. This crate does not yet ship a concrete SQLite governance/source authority database, reviewer authentication, signatures, key management, evidence revocation, or owner-resistant tamper evidence. A resolver that returns fabricated records is still a trusted component; tests use deterministic fixtures and do not prove a production host's identity system.

The source path comparison binds the source record to the event-store path supplied to this service. It is not a cryptographic file identity, does not prove event details correspond to the training payload, and does not eliminate filesystem replacement/TOCTOU races. The event range is still verified for contiguity and task ownership by the opened event-store snapshot.

Production ingestion remains blocked until the host supplies audited durable resolver implementations, authenticates the actors allowed to approve evidence, and defines revocation/retention semantics. The existing public low-level registry insertion method also remains a trusted internal API and must not be exposed to untrusted callers.


## 20. Durable source and governance authority store — SAKURA-LEARNING-015

`SqliteAuthorityStore` is the first concrete local implementation of the host authority resolver contracts. It stores source-to-event-log/group bindings and canonical governance evidence metadata in a versioned SQLite database. Both tables reject UPDATE/DELETE operations through triggers; duplicate references cannot overwrite prior records. Unknown references resolve to `None`, and malformed stored governance statuses fail as integrity errors.

The store validates database paths, rejects symlinked/non-regular database files and symlinked parent directories, configures a five-second SQLite busy timeout and durable synchronous mode, verifies application/schema IDs and required schema objects, and runs `quick_check` on open. It reuses the existing `rusqlite` dependency and adds no crate.

This is a durable local authority backend, not a cryptographic trust anchor. The host must still control database access and the process that inserts records. A privileged owner can replace the database or its schema; static path checks do not eliminate TOCTOU races. Reviewer authentication and evidence revocation remain separate work in 016. Production ingestion remains disabled until those controls and deployment identity/key management are reviewed.


## 21. Authenticated reviewer decisions and evidence revocation — SAKURA-LEARNING-016

Approved evidence can no longer be inserted through the unauthenticated `register_evidence` path. Approved records must use `register_evidence_authenticated` with a short-lived HMAC-SHA-256 proof. The proof binds reviewer reference, key ID, issue/expiry times, and a nonce in a domain-separated, length-prefixed payload. Verification rejects unknown keys, weak keys, malformed signatures, invalid time windows, overlong lifetimes, and signature mismatch. Signature comparison is constant-time.

The host implements `ReviewerKeyResolver` to resolve per-reviewer key material by reviewer and key ID. Key provisioning, secure storage, rotation, removal, and the trusted clock are host responsibilities; key bytes must never be committed or stored in the authority database. The built-in verifier requires at least 256-bit key material. This is authentication by possession of a provisioned HMAC key, not proof of a person's civil identity.

A successful proof nonce is consumed in the same SQLite transaction as the evidence insert or revocation. Replays fail. A reviewer may revoke only evidence they originally recorded; revocations require a fresh proof, a non-empty reason, and are append-only. Revoked evidence is hidden from resolver results, so the existing trusted publication service fails closed as though the reference were absent. There is no administrator override or multi-reviewer quorum in this milestone.

Schema version 2 adds append-only reviewer nonce and evidence revocation tables. Existing v1 authority databases migrate transactionally without rewriting source or governance records. New databases initialize directly at v2. Local SQLite remains vulnerable to privileged database replacement/schema alteration and is not a distributed authority or owner-resistant audit log. Production ingestion remains disabled pending deployment review, host key management, trusted clock integration, and independent security review.


**Proof scope binding:** Each signed proof additionally binds an explicit operation (`record_evidence` or `revoke_evidence`), resource reference, and SHA-256 digest of the canonical evidence metadata or revocation reason. A proof for one record/action cannot be substituted for another. The host must sign the exact payload returned by `ReviewerProof::signing_payload` and compute the matching scope digest through the public scope helpers.


The append-only reviewer nonce ledger is also the reviewer decision audit. Each consumed nonce stores the authenticated operation, resource reference, signed scope digest, signature digest, key ID, proof issue/expiry times, and recorded timestamp. `reviewer_decision` exposes a read-only lookup by reviewer/key/nonce. Raw signatures and secret keys are never persisted.
