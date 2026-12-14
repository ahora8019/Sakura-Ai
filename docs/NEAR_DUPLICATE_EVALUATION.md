# Near-duplicate detector evaluation protocol

## Scope

The current `sakura.char5-minhash-lsh-jaccard` implementation is a review-only prototype. This fixture is a deterministic software test, not a representative Persian/English corpus and not a production-quality estimate.

## Labeled smoke fixture

The integration test `crates/sakura-core/tests/near_duplicate_audit.rs` contains:
- One positive English pair with a single localized copy edit.
- One positive Persian pair with a single localized copy edit.
- One negative pair sharing a short template prefix but containing unrelated bodies.
- Dedicated tests for NFC equivalence, whitespace collapse, ZWNJ, diacritics, Arabic/Persian Kaf distinction, and short-record exclusion.

The test computes:
- Precision = TP / (TP + FP)
- Recall = TP / (TP + FN)
- False-positive rate = FP / known negative pairs

The smoke fixture asserts precision 1.0, recall 1.0, and false-positive rate 0.0. These are assertions over a tiny, deliberately constructed fixture. Rust CI #1368 passed all 11 dedicated detector tests and all 8 corpus-admission integration tests, along with Format, Clippy, full workspace tests, and tokenizer evaluation smoke. The observed smoke-fixture values must not be reported as estimates of real-world detector performance.

## Current algorithm

- Comparison-only NFC normalization (using the exact `unicode-normalization` crate version `0.1.26`), Unicode lowercase mapping, and whitespace-run collapse.
- Character 5-gram sets for records with at least 40 Unicode scalar values.
- 64 deterministic MinHash components, 16 bands x 4 rows.
- Exact Jaccard verification at the approved provisional threshold `J >= 0.90`.
- Bounded per-record and aggregate input bytes, per-record and aggregate shingle windows, candidate pairs, and index entries.
- All resource-limit violations fail closed.

## Required next evaluation gates

1. Build a larger human-labeled Persian/English development fixture with copy edits, boilerplate collisions, script distinctions, punctuation changes, and hard negatives.
2. Keep a separate held-out fixture. Tune MinHash/LSH and Jaccard only on development data; freeze parameters before held-out evaluation.
3. Report TP, FP, TN, FN, precision, recall, false-positive rate, and false-negative examples, split by language and transformation type.
4. Measure candidate-generation recall separately from exact-verification precision.
5. Benchmark wall time and peak memory at declared record-count and record-size scales.
6. Review all candidate pairs before assigning shared group IDs. The corpus admission API requires a review ledger bound to the exact dataset identity and partition checksums; unresolved pairs block admission, confirmed-related pairs require a preassigned shared group ID, and changed partition content invalidates the ledger. No automatic deletion or transitive clustering.
7. Evaluate only a representative, rights-cleared corpus after provenance, privacy, and licensing review.

## Limitations

- MinHash/LSH candidate generation can produce false negatives. Exact Jaccard verification cannot recover a pair that LSH never proposes.
- Character n-gram overlap is not semantic similarity, translation detection, or proof of common authorship.
- Short records are excluded from automatic classification.
- The review ledger is JSON-serializable but has no durable ledger store or reviewer UI. The admission API validates decisions but does not create group IDs, alter manifests, or publish datasets.
- No representative corpus, target-device benchmark, or peak-memory result has been evaluated.
