# HEART-011 — Sakura Decoder-only Transformer

## Status

A one-block decoder-only Transformer with deterministic next-byte inference, single-sequence training, and token-weighted mini-batch training. CI verifies batch invariants, composed embedding/FFN/output gradients, component gradients, AdamW updates, and loss reduction on a tiny repeated-byte corpus. **This is not yet a useful natural-language model, is not integrated into Sakura Runtime, and is not promoted as a replacement model.** GRU-24 remains intact as a historical baseline.

## Architecture

- Decoder-only Transformer, one pre-LayerNorm block.
- Hidden width 64; 4 causal attention heads (16 dimensions/head).
- Feed-forward width 128 with tanh-approximate GELU.
- Default context: 64 byte tokens; configurable up to 4096.
- Byte vocabulary: 256 output logits per position.
- 70,080 trainable scalar parameters at the default context length.
- Rust model implementation using the 256-value byte vocabulary; SHA-256 is used by the data pipeline to identify corpus and split contents. The canonical HEART-009 byte-only artifact is pinned at SHA-256 c6b6937129e72e5cca1469357744139c91dd96205a0d922fd810dd3c1d7fa99c (256 entries, zero merges, no special tokens). A dedicated contract test verifies exact UTF-8 byte IDs and confirms merged IDs are rejected.

The model has learned token/position embeddings, Q/K/V/O projections, causal attention, residual paths, LayerNorm, an FFN, and a next-byte vocabulary projection.

## Training path

`DecoderTrainer` composes the complete one-block path:

1. Next-byte target shifting and mean softmax cross-entropy.
2. Vocabulary projection and final LayerNorm backward.
3. FFN backward, including GELU and residual path.
4. Causal multi-head attention backward through softmax, Q/K/V/O, LayerNorm, and residual.
5. Token and position embedding gradient accumulation.
6. AdamW updates for each parameter group.

The trainer supports token-weighted mini-batches. Each sequence is processed independently against the same pre-update parameters; token gradients are accumulated and normalized by the total number of predicted bytes, followed by exactly one AdamW update. `train_step` remains a compatibility wrapper for a one-sequence batch. The model has a versioned weight checkpoint, and `DecoderTrainer` also provides a versioned training checkpoint that stores model weights, optimizer configuration, all first/second moments for the 12 parameter groups, and the shared trainer/optimizer step. The loader rejects invalid versions, lengths, non-finite moments, inconsistent group steps, truncation, and trailing data. A version-5 run manifest records corpus identity and license reference, corpus/split SHA-256 digests, the canonical source-manifest fingerprint, curation-review artifact SHA-256, and mandatory tokenizer ID/profile/artifact SHA-256, the group-aware document-split algorithm and seed (reviewed `KeepBoth` components are kept within one split), the batch-shuffle algorithm and seed, data-loader version 2 and batching policy, epoch/cursor, and completed optimizer updates. The combined version-5 run checkpoint stores this manifest beside the model and AdamW state and rejects a trainer/manifest step mismatch. The batcher also tracks its last persisted epoch/cursor/step and the number of batches handed to the caller: write_progress rejects stale state, rollback, and any optimizer-step delta that does not equal the number of returned batches. A dropped incomplete drop_last tail advances the cursor/epoch without demanding an extra optimizer update. The HEART-011 data pipeline builds document-level splits and byte-level samples from caller-supplied UTF-8 documents; it binds batcher resume to the exact corpus and split digests. File-backed ingestion is implemented through corpus_io::load_training_dataset: a caller-authored manifest records each document ID, relative path, source URI, license reference, and SHA-256. The loader requires matching corpus ID/license values, rejects absolute paths, parent traversal, symlinks, non-regular files, manifests over 2,048 documents, files over 16 MiB, corpora over 32 MiB, checksum mismatches, and invalid UTF-8, then builds the dataset with the canonical source-manifest fingerprint in SKR01105. The reviewed entry point also re-runs the similarity audit and requires one explicit, matching curator decision per candidate before it constructs the dataset; the exact review record hash is retained in the run manifest. Resume checks that fingerprint against the same dataset. Exact duplicate document contents are rejected before splitting to prevent identical files under different IDs from leaking between train/validation/test; near-duplicate and paraphrase detection remains a corpus-curation responsibility. Source URI and license values are curator-supplied provenance assertions, not independently verified legal rights. Streaming ingestion and remote-source fetching remain outside this module. A zero source-manifest digest denotes an explicitly in-memory corpus with no external source manifest. Learned affine LayerNorm parameters and Runtime integration are also absent.

## Greedy generation

`DecoderModel::generate_greedy(prompt, max_new_tokens)` returns only the generated continuation. It uses the last configured context window as the sequence grows and resolves equal logits in favor of the lowest byte ID. This is a deterministic inference primitive, not a sampling decoder; there is no EOS token in the pinned byte-only tokenizer, so callers must bound generation by `max_new_tokens`.

## Quick start: synthetic end-to-end smoke run

Run the reproducible fixture pipeline (this uses synthetic data only, not an external corpus):

```bash
cargo run --release --manifest-path experiments/heart-011/Cargo.toml --example train_fixture
```

An optional first argument selects the combined run-checkpoint output path. The example creates a temporary synthetic corpus, loads it through load_training_dataset and its checksum-verifying source manifest, builds document-level splits, trains one epoch, computes validation loss before and after the epoch, and computes test loss only after training. It reports target-byte counts, natural-log loss per byte, bits per byte, and byte perplexity for each held-out evaluation. These are byte-level diagnostics; they are not word-level perplexity or evidence of useful language modeling. It writes a checkpoint containing model weights, AdamW state, and the run manifest. These synthetic-fixture metrics verify the pipeline; they are not evidence of useful language modeling or generalization.

## Verification

The root workspace GitHub Actions workflow runs formatting, Clippy with warnings denied, and the complete workspace test suite. On the verified HEART-011 revision, the corpus-I/O suite passes 13 tests, the data-pipeline suite 16 tests, the dataset-to-trainer integration suite 1 test, the decoder contract suite 43 tests, the run-manifest suite 6 tests, and the HEART-009 tokenizer-compatibility suite 2 tests. The integration test trains on a synthetic Persian/English byte fixture, records a real run manifest, completes an epoch, restores the combined model/AdamW/manifest checkpoint, and proves the next update is identical. This is a pipeline/serialization check, not a language-quality evaluation. Coverage includes token-weighted mini-batch loss, single-update semantics, rollback, full decoder composed finite-difference parity across all 12 parameter groups, separate attention finite-difference and NumPy-oracle checks, resumable training-checkpoint round-trip with an identical subsequent update, malformed-checkpoint rejection, and tiny-corpus loss reduction. The dedicated HEART-011 benchmark workflow remains a separate release benchmark path.

The benchmark example now uses a repeatable within-model protocol: inference is measured at 16, 32, and 64 input tokens with warm-up and seven timed trials per length; training is measured at the same lengths with batch sizes 1 and 8, one warm-up update, and five independent timed trials per configuration. It reports median/minimum/maximum trial duration, request/token throughput, examples/second, and predicted-byte targets/second. The CI workflow stores the exact report as a downloadable build artifact. The first recorded sample and its cross-run variability are documented in docs/HEART_011_BENCHMARK.md. Values are hosted-runner measurements, not target-device qualification; use the same runner image and protocol when comparing commits.

## Independent reference parity

A separate NumPy implementation lives at `oracle/transformer_reference.py`. It independently reproduces the documented SplitMix64 parameter stream and the complete 64-wide, four-head decoder forward path for a fixed 32-byte input. The Python oracle checks golden output checksums; the Rust contract test checks the same values with a 1e-5 tolerance. CI runs both checks.

**Scope:** independent full-model forward parity is covered for the fixed seeded fixture. A second NumPy oracle checks causal-attention input and Q/K/V/O gradient checksums on a small two-head fixture and verifies that the masked upper triangle is exactly zero. Rust tests verify that future key/value rows receive no gradient when their own query loss is disabled. Two composed finite-difference tests cover (1) embedding lookup → FFN → normalized output head, and (2) the complete decoder path: embedding lookup → initial LayerNorm → causal multi-head attention (Q/K/V/O) → residual → FFN → final LayerNorm/output head. The full-path test checks all 12 trainable parameter groups against numerical gradients. This verifies the current one-block backward composition, but does not replace evaluation on real language data or establish training quality.

## Next milestones

1. Select and independently review a rights-cleared Persian/English corpus; the current source-manifest license and URI fields are curator assertions, not legal verification.
2. Run the repeatable HEART-011 benchmark on declared target hardware and establish a baseline across multiple runs. Defer a GRU-24 comparison until both models implement the same task and output contract; their current algorithmic-classification and next-byte objectives are not directly comparable.
3. Extend the opt-in near-duplicate lexical audit with a curator decision/evidence record and evaluate it against a representative reviewed corpus. The current bounded audit reports candidates only; it does not detect semantic paraphrases or automatically quarantine data.
4. Evaluate a rights-cleared Persian/English corpus with deterministic train/validation/test splits and held-out next-byte metrics.
5. Integrate with Sakura Runtime only after training, persistence, and resource tests are stable.


## Inference decoding

In addition to deterministic greedy decoding, HEART-011 supports seeded temperature/top-k/top-p (nucleus) sampling. The same prompt, `GenerationConfig`, and seed produce the same continuation. This controls decoding diversity; it does not improve the underlying model or establish language quality. See [the benchmark protocol](../../docs/HEART_011_BENCHMARK.md#seeded-top-k-sampling).

## Generation resource limits

Both greedy and seeded top-k decoding reject requests above `MAX_GENERATION_TOKENS` (1,024 byte tokens). The decoder also keeps only the active context window while generating; long prompts are validated but only their final context window is copied into the working sequence. These limits bound output allocation and retained prompt memory.


## UTF-8 text generation API

For applications that work with strings, `generate_text_greedy` and `generate_text_sampled` accept a Rust `&str` prompt, encode it as the exact UTF-8 byte IDs used by the model, and return only the generated suffix as a `String`. They filter UTF-8-invalid byte transitions before greedy choice or top-k/top-p sampling. Incomplete multi-byte sequences are permitted only when the remaining token budget can complete the character, so the returned suffix is valid UTF-8 by construction. The underlying byte-token APIs remain available for callers that need unrestricted raw bytes.


The text wrappers do not duplicate an arbitrarily long prompt: they encode only the final `context_length` UTF-8 bytes, which is the same context window used by the raw byte-token inference methods.


Top-k limits the ranked candidate pool; top-p keeps the shortest prefix of highest-probability candidates whose cumulative softmax mass reaches the requested threshold. The same prompt, configuration, and seed produce the same continuation. These are decoding controls, not evidence that the underlying model has learned language.
