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
- Dependency-free Rust implementation; token IDs align with HEART-009's byte-level base vocabulary.

The model has learned token/position embeddings, Q/K/V/O projections, causal attention, residual paths, LayerNorm, an FFN, and a next-byte vocabulary projection.

## Training path

`DecoderTrainer` composes the complete one-block path:

1. Next-byte target shifting and mean softmax cross-entropy.
2. Vocabulary projection and final LayerNorm backward.
3. FFN backward, including GELU and residual path.
4. Causal multi-head attention backward through softmax, Q/K/V/O, LayerNorm, and residual.
5. Token and position embedding gradient accumulation.
6. AdamW updates for each parameter group.

The trainer supports token-weighted mini-batches. Each sequence is processed independently against the same pre-update parameters; token gradients are accumulated and normalized by the total number of predicted bytes, followed by exactly one AdamW update. `train_step` remains a compatibility wrapper for a one-sequence batch. The model has a versioned weight checkpoint, and `DecoderTrainer` also provides a versioned training checkpoint that stores model weights, optimizer configuration, all first/second moments for the 12 parameter groups, and the shared trainer/optimizer step. The loader rejects invalid versions, lengths, non-finite moments, inconsistent group steps, truncation, and trailing data. A versioned run manifest now records corpus identity and license reference, corpus/split SHA-256 digests, shuffle algorithm and seed, data-loader version and batching policy, epoch/cursor, and completed optimizer updates. The combined run checkpoint stores this manifest beside the model and AdamW state and rejects a trainer/manifest step mismatch. The caller remains responsible for hashing and reloading the exact corpus, rebuilding the split and shuffle order, and restoring its data-loader cursor. Learned affine LayerNorm parameters and Runtime integration are also absent.

## Verification

The root workspace GitHub Actions workflow runs formatting, Clippy with warnings denied, and the complete workspace test suite. On the currently verified HEART-011 revision, the decoder contract suite contains 43 passing tests, with a separate six-test suite for run-manifest serialization and deterministic resume. Coverage includes token-weighted mini-batch loss, single-update semantics, rollback, full decoder composed finite-difference parity across all 12 parameter groups, separate attention finite-difference and NumPy-oracle checks, resumable training-checkpoint round-trip with an identical subsequent update, malformed-checkpoint rejection, and tiny-corpus loss reduction. The dedicated HEART-011 benchmark workflow remains a separate release benchmark path.

The benchmark example now uses a repeatable within-model protocol: inference is measured at 16, 32, and 64 input tokens with warm-up and seven timed trials per length; training is measured at the same lengths with batch sizes 1 and 8, one warm-up update, and five independent timed trials per configuration. It reports median/minimum/maximum trial duration, request/token throughput, examples/second, and predicted-byte targets/second. The CI workflow stores the exact report as a downloadable build artifact. The first recorded sample and its cross-run variability are documented in docs/HEART_011_BENCHMARK.md. Values are hosted-runner measurements, not target-device qualification; use the same runner image and protocol when comparing commits.

## Independent reference parity

A separate NumPy implementation lives at `oracle/transformer_reference.py`. It independently reproduces the documented SplitMix64 parameter stream and the complete 64-wide, four-head decoder forward path for a fixed 32-byte input. The Python oracle checks golden output checksums; the Rust contract test checks the same values with a 1e-5 tolerance. CI runs both checks.

**Scope:** independent full-model forward parity is covered for the fixed seeded fixture. A second NumPy oracle checks causal-attention input and Q/K/V/O gradient checksums on a small two-head fixture and verifies that the masked upper triangle is exactly zero. Rust tests verify that future key/value rows receive no gradient when their own query loss is disabled. Two composed finite-difference tests cover (1) embedding lookup → FFN → normalized output head, and (2) the complete decoder path: embedding lookup → initial LayerNorm → causal multi-head attention (Q/K/V/O) → residual → FFN → final LayerNorm/output head. The full-path test checks all 12 trainable parameter groups against numerical gradients. This verifies the current one-block backward composition, but does not replace evaluation on real language data or establish training quality.

## Next milestones

1. Train on a rights-cleared corpus and verify deterministic run-manifest restoration against the actual data-loader implementation.
2. Run the repeatable HEART-011 benchmark on declared target hardware and establish a baseline across multiple runs. Defer a GRU-24 comparison until both models implement the same task and output contract; their current algorithmic-classification and next-byte objectives are not directly comparable.
3. Bind the HEART-009 tokenizer artifact and verify the byte/merge-vocabulary contract.
4. Evaluate a rights-cleared Persian/English corpus with deterministic train/validation/test splits and held-out next-byte metrics.
5. Integrate with Sakura Runtime only after training, persistence, and resource tests are stable.
