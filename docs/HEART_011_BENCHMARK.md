# HEART-011 — Repeatable Performance Benchmark

## Objective

Measure the current decoder's inference and training cost over multiple sequence lengths and mini-batch sizes. This is a within-model performance baseline, not a model-quality evaluation.

## Inference protocol

- Model: default HEART-011 one-block decoder, 70,080 parameters.
- Seed: fixed at 0x53414B555241.
- Context lengths: 16, 32, and 64 byte tokens.
- Warm-up: 8 forward passes per length.
- Trials: 7 timed trials per length.
- Work per trial: 64 forward requests.
- Metrics: median/minimum/maximum trial duration, requests/second, and input byte tokens/second.
- A checksum is emitted to keep outputs observable and make accidental workload changes easier to detect.

## Training protocol

- Same model configuration and fixed seed for every trial.
- Sequence lengths: 16, 32, and 64 byte tokens.
- Mini-batch sizes: 1 and 8 sequences.
- Warm-up: one update before each timed trial.
- Trials: 5 independent trials per length/batch-size pair.
- Work per trial: 4 token-weighted AdamW updates.
- Model/trainer construction and warm-up are excluded from the timed interval.
- Metrics: median/minimum/maximum trial duration, updates/second, examples/second, and predicted target bytes/second.

Every training trial starts from the same seeded model and uses the same batch contents for its configuration. The measurements capture steady-state update cost after one warm-up update; they do not measure cold-start initialization or long-run thermal behavior.

## Report and CI

The HEART-011 workflow runs the release benchmark on model-branch pushes and pull requests as well as the existing HEART-007 experiment branch. It uploads heart011-benchmark.txt as a build artifact.

The report includes OS and architecture identifiers, but hosted runners do not establish a stable physical CPU model or target-device thermal behavior. Compare only runs with the same runner image, toolchain, benchmark revision, and configuration. Use repeated runs across multiple runner allocations before treating small differences as meaningful.

## Comparison boundary

HEART-011 predicts one of 256 byte tokens at each sequence position. HEART-010/GRU-24 currently classifies algorithmic task examples into 8 classes. Their loss functions, output dimensions, and task definitions differ. Raw speed or accuracy ratios between those workloads would not be an apples-to-apples model comparison.

A future GRU comparison requires both systems to implement the same task, target vocabulary, sequence inputs, data splits, and evaluation contract. Until then, this benchmark establishes a HEART-011-only performance baseline.


## First recorded hosted-CI sample

Run: 49462615545  
Code commit: 527652460fd63f796b3d02fc1d63c525368e6fc5  
Artifact: heart011-benchmark (GitHub Actions artifact 16842533306)

### Inference

| Input tokens | Median ms / 64 requests | Trial min–max ms | Requests/second | Input tokens/second |
|---:|---:|---:|---:|---:|
| 16 | 60.897 | 60.743–61.018 | 1,050.95 | 16,815.17 |
| 32 | 125.588 | 125.349–125.981 | 509.60 | 16,307.27 |
| 64 | 263.173 | 262.824–263.612 | 243.19 | 15,563.91 |

### Training

| Sequence tokens | Batch size | Median ms / 4 updates | Trial min–max ms | Updates/second | Predicted bytes/second |
|---:|---:|---:|---:|---:|---:|
| 16 | 1 | 15.206 | 15.110–15.362 | 263.05 | 3,945.82 |
| 16 | 8 | 106.116 | 105.881–106.418 | 37.69 | 4,523.35 |
| 32 | 1 | 28.670 | 28.520–29.231 | 139.52 | 4,325.02 |
| 32 | 8 | 213.304 | 212.167–214.695 | 18.75 | 4,650.65 |
| 64 | 1 | 57.087 | 57.008–57.844 | 70.07 | 4,414.29 |
| 64 | 8 | 439.749 | 439.524–452.537 | 9.10 | 4,584.43 |

The trial ranges inside this run are relatively narrow. However, an earlier successful hosted run using the same protocol reported 36.882 ms at 16-token inference and 156.551 ms at 64-token inference, compared with 60.897 ms and 263.173 ms in this sample. The connector does not expose a stable physical CPU identifier for these allocations, so the cross-run timing difference cannot be attributed confidently. Treat these numbers as CI-host observations, not a stable performance claim or mobile-device estimate. A target-device baseline must be measured on the actual device with repeated runs and resource/thermal monitoring.

The benchmark and upload succeeded together with both HEART-011 oracles, release Clippy, and all contract tests in run 49462615545. The root workspace Format/Clippy/Test workflow also passed on the exact same commit (run 49462615514).


## Latest verified protocol sample — 2026-12-15

Workflow run: 49464611929  
Exact code commit: 35d9c4fc82ef3db2a9e2f7fdb1f95d2cef32cf3a  
Artifact ID: 16844715933

### Inference

| Input tokens | Median ms / 64 requests | Trial min–max ms | Requests/second | Input tokens/second |
|---:|---:|---:|---:|---:|
| 16 | 60.572 | 60.329–60.977 | 1,056.60 | 16,905.58 |
| 32 | 125.586 | 125.393–125.986 | 509.61 | 16,307.53 |
| 64 | 263.267 | 262.572–263.774 | 243.10 | 15,558.37 |

### Training

| Sequence tokens | Batch size | Median ms / 4 updates | Trial min–max ms | Updates/second | Predicted bytes/second |
|---:|---:|---:|---:|---:|---:|
| 16 | 1 | 15.245 | 15.127–15.510 | 262.38 | 3,935.65 |
| 16 | 8 | 106.937 | 105.951–107.405 | 37.41 | 4,488.63 |
| 32 | 1 | 28.690 | 28.574–30.343 | 139.42 | 4,322.05 |
| 32 | 8 | 213.242 | 212.293–214.562 | 18.76 | 4,651.99 |
| 64 | 1 | 57.236 | 57.139–57.921 | 69.89 | 4,402.85 |
| 64 | 8 | 440.865 | 440.212–446.436 | 9.07 | 4,572.83 |

As before, these are hosted-runner observations and not target-device results. The repeated trials inside this run are relatively tight, while allocations across separate workflow runs can differ materially.

## Latest verified protocol sample — 2026-12-15

Workflow run: 49467387040  
Exact code commit: cc6836d6bd7b7e9b27440e35ff8e71b892b631d8  
Artifact ID: 16845546843

### Inference

| Input tokens | Median ms / 64 requests | Trial min–max ms | Requests/second | Input tokens/second |
|---:|---:|---:|---:|---:|
| 16 | 35.836 | 35.540–36.896 | 1,785.91 | 28,574.51 |
| 32 | 73.846 | 73.317–77.998 | 866.67 | 27,733.36 |
| 64 | 153.479 | 152.764–155.544 | 417.00 | 26,687.74 |

### Training

| Sequence tokens | Batch size | Median ms / 4 updates | Trial min–max ms | Updates/second | Predicted bytes/second |
|---:|---:|---:|---:|---:|---:|
| 16 | 1 | 10.628 | 10.398–10.803 | 376.35 | 5,645.28 |
| 16 | 8 | 70.774 | 70.612–71.771 | 56.52 | 6,782.14 |
| 32 | 1 | 19.571 | 19.420–20.803 | 204.39 | 6,336.05 |
| 32 | 8 | 140.743 | 139.640–141.720 | 28.42 | 7,048.28 |
| 64 | 1 | 38.462 | 38.061–38.968 | 104.00 | 6,551.85 |
| 64 | 8 | 297.769 | 292.183–300.770 | 13.43 | 6,770.35 |

These values are hosted-runner observations. Earlier successful runs show materially different cross-run timing, so do not interpret this sample as a hardware-independent performance claim or a target-device baseline.

## Latest v4-head sample — 2026-12-15

Workflow run: 49472522234  
Exact code commit: 54784c264ae3de34275fb233274c9d1534502dca  
Artifact ID: 16846533988

### Inference

| Input tokens | Median ms / 64 requests | Trial min–max ms | Requests/second | Input tokens/second |
|---:|---:|---:|---:|---:|
| 16 | 60.441 | 60.254–60.975 | 1,058.88 | 16,942.07 |
| 32 | 126.104 | 125.954–127.020 | 507.52 | 16,240.55 |
| 64 | 264.055 | 263.671–264.313 | 242.37 | 15,511.93 |

### Training

| Sequence tokens | Batch size | Median ms / 4 updates | Trial min–max ms | Updates/second | Predicted bytes/second |
|---:|---:|---:|---:|---:|---:|
| 16 | 1 | 15.194 | 15.065–15.454 | 263.26 | 3,948.90 |
| 16 | 8 | 106.027 | 105.445–106.255 | 37.73 | 4,527.13 |
| 32 | 1 | 28.538 | 28.463–28.570 | 140.16 | 4,345.03 |
| 32 | 8 | 213.250 | 211.819–214.724 | 18.76 | 4,651.82 |
| 64 | 1 | 57.352 | 57.062–57.693 | 69.75 | 4,393.95 |
| 64 | 8 | 440.082 | 438.856–445.389 | 9.09 | 4,580.96 |

These are hosted-runner measurements for the same HEART-011 build protocol. They are not target-device qualification or a cross-architecture performance claim.


## Seeded top-k sampling

The decoder exposes `GenerationConfig { temperature, top_k, top_p }` and `generate_sampled(prompt, max_new_tokens, config, seed)`. Temperature must be finite and positive; top-k must be between 1 and 256; top-p must be finite and in (0, 1]. Candidate ranking is deterministic (lower byte ID wins ties), probabilities use a numerically stable softmax, and SplitMix64 makes generation reproducible for a fixed prompt/configuration/seed. A top-k value of 1 is equivalent to greedy decoding. Sampling is an inference capability only; it does not imply that the model has learned natural-language distributions.

## Generation resource contract

Both `generate_greedy` and `generate_sampled` enforce `MAX_GENERATION_TOKENS = 1024`. Requests above the cap return `ModelError::GenerationLimitExceeded` before allocating the output buffer. The working sequence is initialized from only the last `context_length` prompt bytes and remains capped to that context window after every generated token. This bounds retained prompt/sequence memory independently of the caller's original prompt length.


## UTF-8 text-facing inference API

The model provides `generate_text_greedy(&str, ...)` and `generate_text_sampled(&str, ...)` wrappers. They encode the prompt's exact UTF-8 bytes and return only the generated suffix. Before token selection, candidates that would make the generated suffix invalid UTF-8 are masked out. A valid incomplete multi-byte prefix is allowed only when the remaining output budget can complete it. In sampled mode this masking happens before top-k and top-p, so probability mass is normalized over only UTF-8-valid candidates. Raw byte-token generation remains unrestricted for lower-level consumers.


Text-facing generation similarly converts only the final active context window from the caller's valid `&str` into token IDs. Generated byte IDs alone are decoded as UTF-8. A valid Rust string ends at a code-point boundary, so validating the generated suffix alone is equivalent to validating it after the prompt. Invalid output is rejected with `InvalidUtf8Output`. This avoids copying an unbounded prompt merely to validate the generated suffix.


## Top-p nucleus filtering

After temperature scaling and deterministic top-k ranking, the sampler retains the shortest prefix of candidates whose cumulative softmax mass reaches `top_p`. The crossing candidate is included, so retained mass is not intentionally below the requested threshold. `top_p = 1.0` preserves every candidate remaining after top-k filtering. Very small positive thresholds can reduce the nucleus to the highest-scoring token. Sampling uses the existing seeded SplitMix64 generator over only the retained candidates. This is inference-time filtering; it does not alter model weights or establish language quality.


## UTF-8-constrained decoding contract

The text-facing decoders maintain only the incomplete suffix of the current UTF-8 code point (at most three bytes). For each proposed byte they validate the prefix with Rust's UTF-8 validator and calculate the remaining continuation-byte requirement. Candidates are rejected when invalid or when the remaining generation budget cannot finish the code point. Greedy decoding chooses the highest-scoring remaining byte with the existing lower-ID tie break. Sampled decoding masks invalid bytes first, then applies temperature, top-k, and top-p to the remaining candidate set. The raw byte-token methods are intentionally unchanged.
