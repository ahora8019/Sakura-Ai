# HEART-011 — Sakura Decoder-only Transformer (prototype)

## Status

Initial forward-pass prototype. **Not trained, not language-capable, not integrated into Sakura Runtime, and not a replacement/promoted model.** GRU-24 remains intact as a historical baseline.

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

## Next milestones

1. Green CI and review numerical/causal invariants.
2. Add stable softmax cross-entropy and next-byte target construction.
3. Implement analytical backpropagation and Adam; verify gradients against finite differences.
4. Train on a tiny deterministic byte corpus and demonstrate overfit on held-out examples.
5. Benchmark inference/training latency and peak memory against GRU-24 on identical hardware.
6. Only then consider tokenizer artifact binding and runtime adapter integration.

No claim of natural-language understanding or generation is made at this stage. A forward pass returning logits is not a trained language model.
