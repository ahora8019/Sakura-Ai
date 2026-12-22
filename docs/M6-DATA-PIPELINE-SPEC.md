# M6 Data Pipeline — Specification

**Status:** Proposed; implementation has not started.  
**Baseline:** `main` at `25cacd335988b20f849e550b04142947c1b29609`.  
**Scope owner:** Sakura AI maintainers.

## 1. Purpose

Make corpus preparation measurable, deterministic, reviewable, and reproducible without replacing the existing data loader, curation, split, batching, or checkpoint contracts.

M6 is a data-governance and input-quality milestone. It does not claim to improve model generation quality and does not change the HEART-012 acceptance verdict.

## 2. Verified baseline

The existing `sakura-data` crate already provides:

- File-backed source manifests with document IDs, relative paths, source URIs, license references, and raw-file SHA-256 values.
- Bounded UTF-8 loading, path-containment checks, symlink rejection, and per-file / aggregate size limits.
- Exact duplicate-content rejection.
- A bounded near-duplicate audit and explicit curator review artifacts.
- Group-aware deterministic train/validation/test splitting.
- Byte-level training samples, deterministic batching, and resumable run manifests.
- Source-manifest and curation-review digests bound into the training run manifest.

Relevant implementation:
- `crates/sakura-data/src/corpus_io.rs`
- `crates/sakura-data/src/data.rs`
- `crates/sakura-data/src/run_manifest.rs`

Existing integration and contract tests are in `crates/sakura-data/tests/`. M6 must extend these contracts rather than reimplement them.

## 3. M6 objectives

1. Produce a deterministic, machine-readable quality report before training.
2. Add opt-in, versioned text normalization while preserving the exact raw source.
3. Bind normalized outputs and their transformation profile to stable hashes.
4. Make warnings and curator decisions explicit; never silently discard or rewrite documents.
5. Preserve source provenance, license assertions, duplicate review, split isolation, and checkpoint-resume identity.
6. Keep the existing HEART-012 test split untouched and unavailable to pipeline tuning.

## 4. Non-goals

M6 will not:

- Change the byte tokenizer, Transformer, optimizer, training loop, or generation code.
- Change the existing HEART-012 corpus or its train/validation/test membership.
- Use test data to choose normalization rules, thresholds, or quality thresholds.
- Automatically infer legal permission, factual correctness, educational value, or language from a source URL.
- Add an ML-based language detector, semantic classifier, or external ML dependency.
- Automatically delete, quarantine, or repair source documents.
- Claim that better corpus statistics imply better generated text.

## 5. Proposed data flow

```text
Raw files + source manifest
        |
        v
Existing bounded loader and raw SHA-256 verification
        |
        v
Raw document inventory and quality audit
        |
        v
Optional versioned normalization (raw remains immutable)
        |
        v
Normalized-output quality audit and exact-duplicate audit
        |
        v
Existing near-duplicate audit + explicit curator review
        |
        v
Existing group-aware train / validation / test split
        |
        v
Existing byte-level sample builder and run manifest
```

The implementation must preserve a clear distinction between:
- raw-source identity;
- normalized-document identity;
- source/provenance-manifest identity;
- curator-review identity;
- split identity.

## 6. Quality audit contract

The first quality-audit version is deterministic and descriptive. It reports measurements; it does not assign a subjective quality score.

### Required per-document measurements

- Stable document ID.
- Raw byte count and Unicode scalar-value count.
- Count of lines, empty lines, and whitespace-only lines.
- Count of control characters, NUL characters, and Unicode replacement characters.
- Leading/trailing whitespace presence.
- Whether a UTF-8 BOM is present.
- Whether CRLF, lone CR, or LF line endings are present.
- Exact raw SHA-256.
- After normalization exists: normalized byte count and normalized SHA-256.

### Required corpus-level measurements

- Number of documents.
- Total raw and normalized bytes.
- Minimum, maximum, median, and arithmetic mean document byte length.
- Empty/whitespace-only document count.
- Documents with control characters, NUL, replacement characters, or mixed line endings.
- Exact duplicate groups, separately for raw and normalized content.
- Count of documents with each warning category.

### Determinism and bounds

- Report ordering is sorted by stable document ID.
- Warning ordering is stable by document ID, then warning code.
- Integer counts are used wherever possible; floating-point summary values must have a documented calculation and stable serialization.
- The audit must honor explicit maximum document count, per-document bytes, and total bytes before allocating unbounded intermediate structures.
- Identical inputs and configuration produce byte-identical serialized reports.
- The audit must not mutate source documents.

### Warning policy

The first version reports warnings only. It must not reject a document solely because of control characters, unusual line lengths, replacement characters, or whitespace patterns. Invalid UTF-8, unsafe paths, checksum mismatch, and existing hard resource limits remain loader errors.

Warning codes are stable API values, not prose strings. Human-readable messages may evolve without changing warning identity.

## 7. Normalization contract

Normalization is opt-in. The default profile is `none`.

The first implementation may support only transformations with explicit, testable byte-level semantics:

- Remove one leading UTF-8 BOM when enabled.
- Convert CRLF and lone CR line endings to LF when enabled.

The first version must not:
- lowercase text;
- remove punctuation or numbers;
- collapse internal whitespace;
- remove arbitrary control characters;
- perform lossy replacement of invalid UTF-8;
- claim Unicode NFC/NFKC normalization without a separately reviewed implementation and parity evidence.

Normalization is a pure transformation from a valid UTF-8 raw document to a separate normalized document. It must return transformation metadata and never overwrite the raw text.

A normalization profile has:
- stable profile ID;
- explicit profile version;
- explicit enabled transformations;
- deterministic serialization;
- a profile SHA-256.

Each normalized document records:
- original document ID;
- raw SHA-256;
- normalized SHA-256;
- profile SHA-256;
- transformation counters (BOM removed, CRLF converted, lone CR converted).

A change to transformation semantics requires a profile-version change. A changed normalized output must never retain the previous normalized hash.

## 8. Manifest and identity requirements

The dataset/run manifest must distinguish source identity from transformation identity.

The proposed normalized-data manifest records:
- schema version;
- normalization profile ID/version/hash;
- source-manifest SHA-256;
- ordered raw document IDs and hashes;
- ordered normalized document hashes;
- quality-report schema version and SHA-256;
- exact-duplicate audit result hash;
- creation-independent deterministic content hash.

No wall-clock timestamp, machine-specific path, or nondeterministic map iteration may affect the deterministic content hash. Optional human-readable metadata may be stored separately from hashed canonical content.

M6 must not silently change the existing run-manifest format. Any format change requires an explicit version bump, compatibility tests, and checkpoint round-trip coverage.

## 9. Split and test-set protection

- Normalization and quality rules are developed against synthetic fixtures and training-only data.
- The existing HEART-012 test split is not read for rule selection, threshold selection, or debugging.
- Exact duplicates are checked after normalization as well as under the existing raw-content contract.
- Near-duplicate review remains explicit and human-authored.
- Related documents remain in one split group.
- Train, validation, and test document IDs and hashes must be pairwise disjoint.
- A test-set membership or content change is a release blocker, not a routine data refresh.

## 10. Testing strategy

All behavioral changes follow RED → GREEN → REFACTOR.

Required test layers:

1. Unit tests for each quality metric and warning code.
2. Unit tests for BOM and newline normalization, including mixed line endings and no-op behavior.
3. Immutability tests proving raw documents remain unchanged.
4. Hash tests proving profile or source-byte changes alter the appropriate digest.
5. Determinism tests proving input-order independence and byte-identical report serialization.
6. Resource-boundary tests at and above each configured limit.
7. Integration tests proving normalized hashes and audit hashes are bound into dataset/run identity.
8. Regression tests proving existing loader, curation, split, batching, and checkpoint behavior is unchanged.
9. Independent Python oracle fixtures for shared normalization and metric semantics; Rust remains the production implementation.

The repository's data CI contract is:
- `cargo fmt -p sakura-data -- --check`
- `cargo clippy -p sakura-data --all-targets -- -D warnings`
- `cargo test -p sakura-data --release`

Workspace CI also runs formatting, Clippy, and `cargo test --workspace`.

## 11. Delivery sequence

Each row is a separate, reviewable change. Stop for review after every merge.

| Step | Scope | Acceptance evidence |
|---|---|---|
| M6.0 | This specification and verified baseline | Review of scope, invariants, and non-goals |
| M6.1 | Quality-audit data types and metrics | RED/GREEN tests, deterministic report fixtures |
| M6.2 | Opt-in normalization profiles | RED/GREEN tests, raw immutability and hash tests |
| M6.3 | Normalized-data manifest and identity binding | Serialization, tamper, and checkpoint compatibility tests |
| M6.4 | Pipeline integration | Synthetic end-to-end fixture and regression suite |
| M6.5 | Independent oracle and audit report | Rust/Python parity on predeclared synthetic fixtures |
| M6.6 | Acceptance review | All gates evidenced; no HEART-012 test-set access |

## 12. Acceptance criteria

M6 is accepted only when:

- Quality reports are deterministic, bounded, and descriptive.
- Normalization is opt-in, versioned, and non-destructive.
- Raw and normalized identities are independently verifiable.
- Pipeline outputs are reproducible from source manifests and configuration.
- Duplicate and group-aware split guarantees remain intact.
- Existing checkpoint-resume identity remains valid or is migrated through an explicitly versioned compatibility path.
- The existing HEART-012 test set remains untouched.
- Required tests, Clippy, formatting, and workspace CI pass.
- Python oracle parity passes for the declared shared semantics.
- A final evidence report records exact commit SHAs and CI run IDs.

A passing CI run does not establish corpus usefulness or model-learning quality. HEART-012 remains NOT ACCEPTED unless its own acceptance gates independently pass.
