# HEART-011 — Sakura Decoder-only Transformer (prototype)

## Status

Decoder-only Transformer prototype with a verified forward path and an end-to-end single-sequence training step. Tiny synthetic-corpus loss reduction is verified. **Not language-capable, not integrated into Sakura Runtime, and not a replacement/promoted model.** GRU-24 remains intact as a historical baseline.

## Architecture contract

- Decoder-only Transformer with causal self-attention.
- One pre-LayerNorm block.
- Hidden width 64, 4 attention heads (16 dimensions/head).
- Feed-forward width 128 with tanh-approximate GELU.
- Configurable context length; default 64 bytes.
- Output: 256 logits per input position (next-byte prediction).
- Dependency-free Rust implementation.
- Token IDs 0..=255 align with HEART-009's byte-level base vocabulary. No BOS/EOS/PAD token is assumed.

The prototype uses learned token and position embeddings, Q/K/V projections, causal attention, output projection, residual paths, LayerNorm, and a vocabulary projection. We intentionally start small to validate correctness and resource behavior before adding training or increasing dimensions.

## Contract tests

- Same seed and input produce identical logits.
- Output shape is sequence length × 256 and all values are finite.
- Changing future tokens cannot change earlier-position logits (causal-mask invariant).
- Empty, over-context, and out-of-vocabulary inputs are rejected.

## Loss foundation

- `next_byte_targets` shifts a byte-token sequence by one position to construct next-byte labels.
- `next_byte_cross_entropy` computes mean softmax cross-entropy using max-subtracted log-sum-exp for numerical stability.
- Invalid shapes, empty targets, out-of-range target IDs, non-finite logits, and unrepresentable loss values are rejected.
- The loss contract is covered by tests for uniform logits, extreme finite logits, target shifting, malformed batches, and NaN input.
- `softmax_cross_entropy_gradient` computes the derivative with respect to the output logits; central finite-difference tests verify selected vocabulary dimensions.
- `layer_norm_backward` computes the input gradient for the current non-affine LayerNorm (epsilon 1e-5); tests compare every input dimension against central finite differences and cover constant inputs and invalid values.
- `linear_projection_backward` computes named input, row-major weight, and bias gradients for a single linear projection via a `ProjectionGradients` result; tests compare input and weight gradients against central finite differences.
- `output_head_backward` composes final non-affine LayerNorm and vocabulary-projection backpropagation across sequence positions, accumulating projection weight/bias gradients and returning per-position hidden-state gradients. The full composition is checked against central finite differences.
- `feed_forward_backward` accepts an explicit `FeedForwardConfig` and backpropagates through the pre-LayerNorm residual FFN (W1 → tanh-approximate GELU → W2), including the residual identity path and sequence-accumulated W1/b1/W2/b2 gradients. Its complete small-fixture gradient is checked against central finite differences.
- `causal_attention_forward` is now the shared multi-head attention implementation used by `DecoderModel::forward`; `causal_attention_backward` computes gradients for inputs and Wq/Wk/Wv/Wo, including causal softmax, pre-LayerNorm, and residual paths. All input and projection coordinates are checked against central finite differences on a multi-token fixture, and future-token perturbations are verified not to affect earlier outputs.
- `embedding_backward` scatter-adds repeated-token gradients and accumulates position-table gradients, with ID/shape/context validation.
- `AdamState` implements deterministic, transactional AdamW updates with bias correction and decoupled weight decay.
- `DecoderTrainer` now captures activations only during training and composes the complete one-block gradient path: next-byte cross-entropy → output head → residual FFN → causal attention → token/position embeddings. It applies per-parameter-group AdamW updates transactionally, committing the model and optimizer states only after all groups succeed.
- `DecoderTrainer::train_step` returns pre-update loss. `loss` evaluates mean next-byte cross-entropy without changing state. Invalid sequences are rejected without advancing optimizer state.

## Next milestones

1. ~~Connect output projection and final LayerNorm gradients into a single output-head backward path.~~ Implemented as a standalone, finite-difference-tested composition; it is not yet wired to `DecoderModel` parameter caches.
2. ~~Implement feed-forward backward.~~ Implemented as a standalone, finite-difference-tested component; still needs integration with a `DecoderModel` forward cache. Next: causal attention and embedding gradients.
3. ~~Add a standalone AdamW optimizer.~~ Implemented and contract-tested; still needs model parameter-group integration.
4. ~~Build the forward cache and compose output-head → FFN → attention → embedding gradients.~~ Implemented for the single-block decoder.
5. ~~Add a deterministic trainer and demonstrate tiny-corpus overfit.~~ Implemented: the repeated-byte fixture's loss decreases after 12 AdamW steps. This is only a synthetic learning proof, not natural-language capability.
6. Add mini-batch/shuffled-window training, checkpoint save/load, gradient clipping, and validation on a held-out byte corpus.
7. Benchmark inference/training latency and peak memory against GRU-24 on identical hardware.
8. Only then consider tokenizer artifact binding and runtime adapter integration.

No claim of natural-language understanding or generation is made at this stage. A forward pass returning logits is not a trained language model.
