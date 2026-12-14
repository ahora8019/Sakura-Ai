# HEART-011 — Sakura Decoder-only Transformer (prototype)

## Status

Forward-pass prototype with tested next-byte loss, output-head backward, and residual feed-forward backward components. **Not trained, not language-capable, not integrated into Sakura Runtime, and not a replacement/promoted model.** GRU-24 remains intact as a historical baseline.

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

## Next milestones

1. ~~Connect output projection and final LayerNorm gradients into a single output-head backward path.~~ Implemented as a standalone, finite-difference-tested composition; it is not yet wired to `DecoderModel` parameter caches.
2. ~~Implement feed-forward backward.~~ Implemented as a standalone, finite-difference-tested component; still needs integration with a `DecoderModel` forward cache. Next: causal attention and embedding gradients.
3. Add Adam only after the full gradient path is validated.
4. Train on a tiny deterministic byte corpus and demonstrate overfit on held-out examples.
5. Benchmark inference/training latency and peak memory against GRU-24 on identical hardware.
6. Only then consider tokenizer artifact binding and runtime adapter integration.

No claim of natural-language understanding or generation is made at this stage. A forward pass returning logits is not a trained language model.
