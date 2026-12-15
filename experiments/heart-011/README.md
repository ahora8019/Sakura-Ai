# HEART-011 — Sakura Decoder-only Transformer

## Status

A one-block decoder-only Transformer with a verified single-sequence training path. CI verifies deterministic next-byte loss, component gradients, full backward composition, AdamW updates, and loss reduction on a tiny repeated-byte corpus. **This is not yet a useful natural-language model, is not integrated into Sakura Runtime, and is not promoted as a replacement model.** GRU-24 remains intact as a historical baseline.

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

The trainer currently processes one sequence per optimizer step. It applies updates transactionally by updating cloned model and optimizer state before committing. It does not yet support mini-batches, gradient accumulation, checkpoints, learned affine LayerNorm parameters, or runtime integration.

## Verification

The dedicated GitHub Actions workflow runs formatting, Clippy with warnings denied, 33 contract tests, and a release inference/training benchmark. Tests include finite-difference checks for attention, FFN, and output-head gradients, deterministic optimizer updates, invalid-input rejection, exact parameter-count validation, and tiny-corpus loss reduction.

Latest hosted-runner sample (release build, 32-byte inference input, 33-byte training sequence): 256 inference calls in 499.260 ms (**512.76 calls/s**) and 32 training updates in 233.825 ms (**136.85 steps/s**). Parameter count: 70,080. This is a single CI-host sample, not a statistically rigorous benchmark and **not a mobile-device measurement**. It is not yet a direct comparison with GRU-24.

## Independent reference parity

A separate NumPy implementation lives at `oracle/transformer_reference.py`. It independently reproduces the documented SplitMix64 parameter stream and the complete 64-wide, four-head decoder forward path for a fixed 32-byte input. The Python oracle checks golden output checksums; the Rust contract test checks the same values with a 1e-5 tolerance. CI runs both checks.

**Scope:** independent full-model forward parity is covered for the fixed seeded fixture. A second NumPy oracle independently checks the causal-attention input and Q/K/V/O gradient checksums on a small two-head fixture, and verifies that the oracle's masked upper triangle is exactly zero. The Rust contract test also checks that a future key/value row receives no gradient when its own query loss is disabled. Full composed-model gradient parity (including FFN, output head, and embedding groups) remains open. Do not treat HEART-011-PARITY as fully accepted until the remaining groups are independently compared and CI passes.

## Next milestones

1. Add true mini-batch gradient accumulation.
2. Add model checkpoint save/load with a versioned format and corruption tests.
3. Benchmark against GRU-24 using identical sequences, hardware, and measurement protocol.
4. Bind the HEART-009 tokenizer artifact and verify the byte/merge-vocabulary contract.
5. Evaluate larger deterministic corpora and held-out prediction before making any language-capability claim.
6. Integrate with Sakura Runtime only after training, persistence, and resource tests are stable.


## SFL-001 — First Learning Loop

**Status: Verified** on 2026-12-15 by [GitHub Actions run 49433578959](https://github.com/ahora8019/Sakura-Ai/actions/runs/49433578959).

The completed loop uses a frozen synthetic bilingual corpus with 20 training, 10 validation, and 4 untouched test records; fixed-seed HEART-011 training; a train-only Laplace-smoothed byte-unigram baseline; validation checkpoint selection with patience-based early stopping; one-time held-out test evaluation; on-disk checkpoint round-trip; and one-byte generation through the real HEART-009 → Core → HEART-011 adapter path.

| Result | Value |
|---|---:|
| Best epoch / epochs completed | 8 / 16 |
| Training updates | 320 |
| Validation loss: initial → selected | 5.560869 → 2.747418 |
| Validation unigram baseline loss | 3.728585 |
| Test loss: model / unigram baseline | 2.606083 / 3.580431 |
| Test accuracy: model / unigram baseline | 34.0541% / 17.2973% |
| Checkpoint round-trip logits | Exact |
| One-byte end-to-end output | `t` |

The first fixed-epoch run exposed overfitting; the verified run now retains the best validation checkpoint and stops after 8 epochs without improvement. The 4-record test split is only a pipeline sanity check. These results do not establish conversational ability or broad language generalization.

The corpus is original synthetic text, with no external/private sources. Records are assigned to whole-document splits and exact duplicate text is rejected. Test data is not read until checkpoint selection is complete.

Protocol: [SFL001_PROTOCOL.md](SFL001_PROTOCOL.md). Data: [data/sfl001_corpus.tsv](data/sfl001_corpus.tsv).
