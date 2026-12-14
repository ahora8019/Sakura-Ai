# Tokenizer evaluation corpus v0.1

## Purpose
A tiny, deterministic smoke/evaluation fixture for the byte-fallback BPE prototype. It is intended to validate the evaluation harness, language grouping, UTF-8 byte accounting, and exact round trips. It is **not** a representative Persian/English corpus and must not be used to claim production tokenizer quality or language understanding.

## Provenance and rights
- All sentences in these JSONL files were newly authored as synthetic project fixtures for Sakura AI.
- No third-party corpus, web page, book, lyrics, private conversation, or user data was copied into this fixture.
- There are no external source URLs or third-party dataset licenses to inherit.
- This fixture has no independent open-data license grant. Treat it as an internal project test asset unless the Product Owner approves a repository-wide license.
- Do not add scraped, copyrighted, personal, or otherwise unreviewed text here. New external material requires documented source, license/permission, collection date, and review.

## Split protocol
- `train.jsonl`: 14 synthetic samples (6 Persian, 6 English, 2 mixed). Only this split may be used to train the tokenizer vocabulary in the smoke harness.
- `heldout.jsonl`: 8 synthetic samples (3 Persian, 3 English, 2 mixed). This split is used only for evaluation.
- IDs are globally unique across both files; exact texts are not repeated across splits.
- The evaluation harness checks duplicate IDs and reports per-language metrics. This small fixture does not establish semantic or domain generalization.

## Latest smoke result
See [RESULTS.md](RESULTS.md) for the recorded CI run, corpus SHA-256 fingerprints, held-out token counts, per-language breakdown, and throughput-smoke output. These results validate the harness only.

## Reproduction
From the repository root:

```sh
cargo run -p sakura-core --example tokenizer_eval
```

The report includes the byte-fallback baseline, BPE token counts, token-count reduction relative to that baseline, exact round-trip count, per-language breakdown, input file SHA-256 values, and a short encode-throughput sample. Throughput is environment-dependent and is not a benchmark-grade result. Peak memory is not measured by this harness.

## Interpretation
A positive token reduction means fewer token IDs than the one-token-per-UTF-8-byte baseline on this fixture. It does not imply better linguistic segmentation, lower end-to-end model latency, better language understanding, or improved model quality. Results must be compared on larger governed corpora before making those claims.
