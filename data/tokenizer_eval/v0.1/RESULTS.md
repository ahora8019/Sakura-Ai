# Tokenizer evaluation results — synthetic fixture v0.1

## Reproduction record
- CI run: [Rust CI #923](https://github.com/ahora8019/Sakura-Ai/actions/runs/49378732767)
- Tested code revision: `9968111b8b2de180e230cb69edacf39c601242f7`
- Tokenizer: `sakura.byte-bpe` v`0.2.0`
- Learned vocabulary size: 373 IDs
- Training split: 14 synthetic samples
- Held-out split: 8 synthetic samples
- Verification: Format, Clippy, full workspace tests, and `cargo run -p sakura-core --example tokenizer_eval` all passed.

## Held-out token counts
| Language | Samples | UTF-8 bytes / byte-baseline tokens | BPE tokens | Reduction |
|---|---:|---:|---:|---:|
| Persian | 3 | 216 | 106 | 50.92% |
| English | 3 | 141 | 96 | 31.91% |
| Mixed | 2 | 68 | 42 | 38.23% |
| **Total** | **8** | **425** | **244** | **42.58%** |

Exact round trips: **8/8**.

## Corpus fingerprints
- `train.jsonl`: `cc05ce6c1d8cfaf130664e12b5b80adaceadccbff64966ae470064bd94f3adf1`
- `heldout.jsonl`: `2a513a858483ef0a4306dc2eef4e94a9fdee4ee17a11b909bcd7dd92ca305fe7`

## Encode-throughput smoke measurement
- Iterations: 100 over the 8 held-out samples.
- Elapsed time: 0.026026204 seconds.
- Input throughput: approximately 1.63 MB/s.
- Sample throughput: approximately 30,738 samples/s.

This is one short run on a GitHub-hosted CI environment. It is not a controlled benchmark, does not identify target-device performance, and must not be used for comparisons across hardware or commits. Peak memory was not measured.

## Interpretation and limitations
This fixture is synthetic, project-authored, very small, and not representative of real Persian or English usage. The 42.58% token-count reduction is relative only to one-token-per-UTF-8-byte fallback on these eight held-out strings. It is not evidence of good linguistic segmentation, semantic quality, model understanding, or end-to-end inference speed.

F3 remains open. Next evidence required:
1. Product Owner approval of a representative corpus with explicit rights/licensing and provenance.
2. Deduplication and train/validation/test contamination review.
3. Repeated tokenizer compression and throughput measurements on declared target hardware.
4. Peak-memory measurement under a documented workload.
