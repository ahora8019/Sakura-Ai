# Near-duplicate corpus audit policy (approved implementation; production gates open)

**Status:** Product Owner approved for implementation. The review-only detector and corpus-bound admission gate are implemented and CI-verified (Rust CI #1368, source revision `27012f5f`). The labeled smoke fixture and 8 admission integration tests pass, but they are not representative calibration. Representative-corpus evaluation remains pending. No external corpus is approved by this document.

## Goal

Identify records that are likely to be the same underlying text despite small edits, formatting changes, or minor copy differences, so that related material can be assigned to one split group before tokenizer training.

Near-duplicate detection is a review aid. It must not silently delete, rewrite, or auto-approve records.

## Proposed deterministic pipeline

### 1. Conservative comparison view

Create a comparison-only view; never overwrite source text or tokenizer input.

- Apply Unicode NFC canonical normalization.
- Apply Unicode lowercase mapping for case-insensitive comparison.
- Collapse each run of Unicode whitespace to one ASCII space and trim leading/trailing whitespace.
- Preserve punctuation, diacritics, zero-width non-joiner (ZWNJ), and the distinction between Persian and Arabic Yeh/Kaf codepoints.
- Do not transliterate scripts, remove stop words, stem, strip punctuation, or rewrite spelling.

The normalization algorithm and Unicode data version must be pinned in the implementation version. This comparison view is not the tokenizer's text-normalization policy.

### 2. Shingle representation

- For normalized records containing at least 40 Unicode scalar values, generate the set of contiguous character 5-grams.
- Treat each shingle as its exact UTF-8 byte sequence.
- Do not use token IDs from a learned tokenizer; the audit must be independent of the tokenizer vocabulary being evaluated.
- Records shorter than 40 Unicode scalar values are not automatically classified by this policy. They remain eligible for exact duplicate checks and manual review.

### 3. Candidate generation

Proposed scalable candidate index:

- Compute 64 deterministic MinHash components over the unique 5-gram set.
- Use 16 bands with 4 components per band to generate candidate pairs.
- Domain-separate and version all hash inputs; use a fixed, documented seed and stable byte ordering.
- Sort and deduplicate candidate record-ID pairs before verification.
- Enforce explicit per-record and aggregate input-byte limits, per-record and aggregate shingle-window limits, candidate-pair limits, and total index-entry limits. Exceeding any limit must fail closed with a stable error; never silently truncate candidate pairs.

MinHash/LSH is only a candidate generator. It is not the final similarity decision and can have false negatives; recall must be measured on a labeled fixture before production use.

### 4. Exact candidate verification

For each candidate pair, calculate exact Jaccard similarity over the two unique 5-gram sets:

`J(A,B) = |A ∩ B| / |A ∪ B|`

- Initial provisional review threshold: `J >= 0.90`.
- Scores below the threshold are not reported as near-duplicate matches by this version.
- The threshold is provisional and must be calibrated against a representative, rights-cleared corpus with human-labeled positive and negative pairs.
- Do not interpret the score as semantic equivalence, translation equivalence, or proof of copying.

### 5. Human review and split isolation

Every reported pair must have one of three review outcomes. The serializable review ledger is version-bound and bound to a stable fingerprint of dataset identity plus partition paths, checksums, and declared record counts; stale decisions cannot be reused after corpus changes.

- **confirmed_related:** same source text, revision, excerpt, template instance, or otherwise materially overlapping content;
- **distinct:** similar surface form but independent content;
- **unresolved:** insufficient evidence.

Confirmed-related records receive a shared stable group ID before split assignment. Unresolved pairs must block corpus admission until reviewed. Distinct pairs remain separate. The audit must report pair IDs, score, method/version, and review outcome without copying private text into logs.

Do not build transitive clusters blindly from pairwise similarity. Reviewers must inspect the full connected component and approve the resulting group assignment to prevent similarity chaining from merging unrelated records.

## False-positive and false-negative review

The evaluation fixture must include:

- Persian and English copy edits, whitespace changes, and punctuation changes;
- Persian ZWNJ and Arabic/Persian Yeh/Kaf contrasts;
- diacritics and mixed-script text;
- repeated boilerplate/template text with different substantive content;
- short records below the automatic threshold;
- unrelated records sharing common phrases;
- exact duplicates (already handled by TOKENIZER-008).

Report precision, recall, false-positive rate, and false-negative examples against human labels. Tune the threshold only on a development partition; freeze it before evaluating a held-out fixture. No score threshold may be relaxed solely to make a corpus pass.

## Acceptance gates before production corpus use

1. [x] Product Owner approves this policy and the exact intended use.
2. [x] A deterministic, versioned normalization and shingle implementation is specified.
3. [x] Measure candidate-generation recall and exact-verification precision on the first labeled synthetic smoke fixture (CI #1368: precision 1.00, recall 1.00, false-positive rate 0.00; tiny fixture only). Representative calibration remains pending.
4. [x] Per-record and aggregate resource limits, ledger/corpus fingerprint binding, and fail-closed review outcomes are covered by tests (Rust CI #1368 passed).
5. [x] The report format and serializable human-review ledger are implemented; unresolved, stale, or mismatched reviews fail closed in the corpus-audit API (Rust CI #1368 passed).
6. [x] CI passes Format, Clippy, workspace tests, detector tests, corpus-admission integration tests, and tokenizer evaluation smoke (Rust CI #1368).
7. [ ] Evaluate only a representative, rights-cleared corpus after provenance, privacy, and licensing review.

Until representative calibration and rights-cleared corpus evaluation are complete, this remains a review-only prototype. The audit API can enforce decisions for its caller, but training/import entry points that do not invoke it can still bypass the near-duplicate gate. No corpus is approved by detector output.
