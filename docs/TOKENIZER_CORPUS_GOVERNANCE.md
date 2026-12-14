# Tokenizer corpus governance and acceptance protocol

Status: proposed process; no external corpus is approved by this document.

## Purpose and scope

This protocol governs data used to train or evaluate Sakura's tokenizer. It is intentionally separate from language-model training approval. A corpus approved here may be used only for the exact tokenizer experiment, version, and purpose recorded in its manifest. It does not grant permission for model training, public redistribution, or unrelated use.

The synthetic fixture at `data/tokenizer_eval/v0.1/` remains an internal harness smoke test. It is not representative and is not an approved general-purpose corpus.

## Non-negotiable admission gates

A candidate corpus is **not admitted** until every gate below has a recorded result:

1. **Source identity:** Record the canonical source name, publisher/author, retrieval date, immutable version or commit, and source URL or archive identifier. For user-provided data, record who supplied it and the scope of their authority without storing unnecessary personal data.
2. **Rights and license:** Preserve the exact license text/version and source-specific terms. Record whether tokenizer training, evaluation, transformation, local storage, and any intended redistribution are explicitly permitted. A public download URL is not a license. If rights are ambiguous, conflicting, or non-commercial/attribution/share-alike obligations are not understood, quarantine the source.
3. **Purpose limitation:** State the approved use, expiry/review date, permitted outputs, access controls, and deletion/retention policy. Approval for tokenizer evaluation does not imply approval for model training.
4. **Privacy and safety:** Exclude secrets, credentials, private messages, personal records, and data lacking an adequate lawful basis. Record the screening method and reviewer. Redaction alone does not establish a right to use the source.
5. **Integrity and provenance:** Preserve source checksums, retrieval method, transformation code/version, and a record-level provenance link or stable source identifier. Do not silently mix sources with different licenses.
6. **Language coverage:** Report Persian (fa), English (en), and mixed-language proportions by documents, UTF-8 bytes, and tokens/records. Define the intended domain and explain known sampling bias.
7. **Deduplication and leakage:** Run exact duplicate detection and near-duplicate review before splitting. Assign stable group IDs so related documents, translations, revisions, and near-duplicate clusters cannot cross train/validation/test boundaries. Held-out material must not be used to learn merges or tune tokenizer settings.
8. **Review and approval:** Require a named human reviewer and Product Owner approval for the specific dataset version, use, and split plan. A missing field or unresolved gate means rejected/quarantined, not implicitly approved.

## Required dataset manifest

Every candidate version must have a machine-readable manifest containing at least:

- dataset ID and immutable version;
- intended purpose and approval status;
- source records with publisher, canonical URL/archive ID, retrieval timestamp, immutable revision, license identifier/version, license text checksum, and permitted-use summary;
- provenance and transformation pipeline identifiers, code revision, and parameters;
- source file checksums and final partition checksums;
- language labels and byte/record distributions;
- record ID and stable group ID policy;
- exact and near-duplicate methods, versions, thresholds, and review outcomes;
- split algorithm, seed, and group-level counts;
- privacy/safety screening and reviewer decision references;
- retention/deletion policy, approval scope, approver, and approval date.

Do not put personal data, credentials, or private source text into the manifest. Keep any necessary restricted provenance index separately access-controlled.

## Split protocol

- Freeze and checksum the candidate source snapshot before processing.
- Normalize only if an explicit, versioned normalization policy is approved. The current tokenizer itself preserves exact Unicode; corpus preprocessing must not silently change that policy.
- Deduplicate exact records, then cluster near-duplicates and related documents.
- Assign whole groups to train, validation, or test using a recorded deterministic seed.
- Publish split manifests and checksums before tokenizer training.
- Train BPE merges using train only. Validation may be used for declared model-selection decisions; test remains untouched until the final evaluation.
- Report language/domain metrics separately. Do not infer semantic quality from round-trip correctness or token reduction.

## Quarantine and change control

A license change, source revision, preprocessing change, deduplication change, split change, or intended-use change creates a new dataset version and requires re-review. Never overwrite an approved snapshot in place. If approval is withdrawn or rights are challenged, stop use and follow the recorded retention/deletion procedure.

## Current decision

No representative external Persian/English corpus is approved or imported. TinyStories remains on hold pending canonical license review; other external sources require the same admission process. The Product Owner must approve a concrete candidate and its exact intended use before ingestion.


## Implemented machine-readable admission contract

Rust Core exposes `CorpusManifest::parse_and_validate` (schema version 1) and `CorpusManifest::verify_partition_files`.

The schema requires:
- an explicit `approved` status and non-empty reviewer/Product Owner approval scope matching the declared purpose;
- source identity, immutable revision, retrieval timestamp, license identifier/version, SHA-256 of the license text, and explicit tokenizer-use permissions;
- train, validation, and test partition paths, SHA-256 fingerprints, and non-zero record counts;
- language record/UTF-8-byte distributions, deduplication and group-ID policy, split algorithm/seed, privacy-screening decision, and retention policy.

Unknown JSON fields are rejected to prevent silent policy drift. Partition paths must be relative, unique, and traversal-free. The file verifier streams SHA-256 calculation and rejects missing, non-regular, or symlinked partition path components.

**Important limitations:** this validator checks that approval and license evidence are recorded, not that the claims are legally true or that the named people actually approved them. It does not cryptographically authenticate signatures, independently inspect license text, count JSONL records, run near-duplicate detection, or prove that group assignments do not leak across partitions. A SHA-256 match proves file identity against the manifest only; it does not prove source rights or manifest authenticity. Those controls remain separate gates.
