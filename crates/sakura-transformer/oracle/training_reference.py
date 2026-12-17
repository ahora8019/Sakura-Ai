"""Independent NumPy oracle for the complete HEART-011 training step.

This module independently implements decoder forward, cross-entropy, every
backward path, token-weighted batch accumulation, and AdamW. It intentionally
does not import or call Rust code. Run with unittest, or --emit for the Rust
integration test's stable line-oriented reference output.
"""
from __future__ import annotations

import math
import sys
import unittest

import numpy as np

VOCAB = 256
HIDDEN = 64
HEADS = 4
FFN = 128
CONTEXT = 8
SEED = 0x484541525401
BATCH = ([65, 66, 67, 68], [70, 71, 72])
ADAM = dict(learning_rate=1e-3, beta1=0.9, beta2=0.999,
            epsilon=1e-8, weight_decay=1e-2)
GROUPS = (
    "token_embedding", "position_embedding", "wq", "wk", "wv", "wo",
    "w1", "b1", "w2", "b2", "output", "output_bias",
)


class SplitMix64:
    def __init__(self, seed: int) -> None:
        self.state = seed

    def next(self) -> int:
        mask = (1 << 64) - 1
        self.state = (self.state + 0x9E3779B97F4A7C15) & mask
        value = self.state
        value = ((value ^ (value >> 30)) * 0xBF58476D1CE4E5B9) & mask
        value = ((value ^ (value >> 27)) * 0x94D049BB133111EB) & mask
        return value ^ (value >> 31)

    def values(self, count: int, fan_in: int, fan_out: int) -> np.ndarray:
        bound = math.sqrt(6.0 / (fan_in + fan_out))
        return np.asarray([
            (((self.next() >> 11) / float(1 << 53)) * 2.0 - 1.0) * bound
            for _ in range(count)
        ], dtype=np.float64)


def initialize() -> dict[str, np.ndarray]:
    rng = SplitMix64(SEED)

    def matrix(rows: int, columns: int, fan_in: int, fan_out: int) -> np.ndarray:
        return rng.values(rows * columns, fan_in, fan_out).reshape(rows, columns)

    return {
        "token_embedding": matrix(VOCAB, HIDDEN, HIDDEN, HIDDEN),
        "position_embedding": matrix(CONTEXT, HIDDEN, HIDDEN, HIDDEN),
        "wq": matrix(HIDDEN, HIDDEN, HIDDEN, HIDDEN),
        "wk": matrix(HIDDEN, HIDDEN, HIDDEN, HIDDEN),
        "wv": matrix(HIDDEN, HIDDEN, HIDDEN, HIDDEN),
        "wo": matrix(HIDDEN, HIDDEN, HIDDEN, HIDDEN),
        "w1": matrix(HIDDEN, FFN, HIDDEN, FFN),
        "b1": np.zeros(FFN, dtype=np.float64),
        "w2": matrix(FFN, HIDDEN, FFN, HIDDEN),
        "b2": np.zeros(HIDDEN, dtype=np.float64),
        "output": matrix(HIDDEN, VOCAB, HIDDEN, VOCAB),
        "output_bias": np.zeros(VOCAB, dtype=np.float64),
    }


def layer_norm(x: np.ndarray) -> np.ndarray:
    mean = np.mean(x, axis=-1, keepdims=True)
    variance = np.mean((x - mean) ** 2, axis=-1, keepdims=True)
    return (x - mean) / np.sqrt(variance + 1e-5)


def layer_norm_backward(x: np.ndarray, upstream: np.ndarray) -> np.ndarray:
    mean = np.mean(x, axis=-1, keepdims=True)
    variance = np.mean((x - mean) ** 2, axis=-1, keepdims=True)
    inverse = 1.0 / np.sqrt(variance + 1e-5)
    normalized = (x - mean) * inverse
    mean_gradient = np.mean(upstream, axis=-1, keepdims=True)
    mean_gradient_normalized = np.mean(upstream * normalized, axis=-1, keepdims=True)
    return inverse * (upstream - mean_gradient
                      - normalized * mean_gradient_normalized)


def gelu(x: np.ndarray) -> np.ndarray:
    scaled = 0.7978845608 * (x + 0.044715 * x**3)
    return 0.5 * x * (1.0 + np.tanh(scaled))


def gelu_derivative(x: np.ndarray) -> np.ndarray:
    cubic = x + 0.044715 * x**3
    scaled = 0.7978845608 * cubic
    tangent = np.tanh(scaled)
    scaled_derivative = 0.7978845608 * (1.0 + 3.0 * 0.044715 * x**2)
    return (0.5 * (1.0 + tangent)
            + 0.5 * x * (1.0 - tangent**2) * scaled_derivative)


def forward(tokens: list[int], p: dict[str, np.ndarray]) -> tuple[np.ndarray, dict]:
    if not tokens or len(tokens) > CONTEXT or min(tokens) < 0 or max(tokens) >= VOCAB:
        raise ValueError("invalid input tokens")
    x0 = p["token_embedding"][tokens] + p["position_embedding"][:len(tokens)]
    normalized = layer_norm(x0)
    q, k, v = normalized @ p["wq"], normalized @ p["wk"], normalized @ p["wv"]
    attended = np.zeros_like(x0)
    head_dim = HIDDEN // HEADS
    weights_by_position: list[list[np.ndarray]] = []
    for position in range(len(tokens)):
        per_head = []
        for head in range(HEADS):
            start = head * head_dim
            scores = q[position, start:start + head_dim] @ k[:position + 1, start:start + head_dim].T
            scores = scores / math.sqrt(head_dim)
            weights = np.exp(scores - np.max(scores))
            weights /= np.sum(weights)
            per_head.append(weights)
            attended[position, start:start + head_dim] = weights @ v[:position + 1, start:start + head_dim]
        weights_by_position.append(per_head)
    attention_branch = attended @ p["wo"]
    attention_states = x0 + attention_branch

    normalized_ffn = layer_norm(attention_states)
    pre_activation = normalized_ffn @ p["w1"] + p["b1"]
    activation = gelu(pre_activation)
    final_hidden = attention_states + activation @ p["w2"] + p["b2"]
    normalized_final = layer_norm(final_hidden)
    logits = normalized_final @ p["output"] + p["output_bias"]
    cache = {
        "x0": x0, "normalized": normalized, "q": q, "k": k, "v": v,
        "attended": attended, "weights": weights_by_position,
        "attention_states": attention_states, "normalized_ffn": normalized_ffn,
        "pre_activation": pre_activation, "activation": activation,
        "final_hidden": final_hidden, "normalized_final": normalized_final,
    }
    return logits, cache


def cross_entropy(logits: np.ndarray, targets: list[int]) -> float:
    maximum = np.max(logits, axis=1, keepdims=True)
    log_partition = maximum[:, 0] + np.log(np.sum(np.exp(logits - maximum), axis=1))
    return float(np.mean(log_partition - logits[np.arange(len(targets)), targets]))


def sequence_gradients(tokens: list[int], p: dict[str, np.ndarray],
                       normalization: float) -> tuple[float, dict[str, np.ndarray]]:
    inputs, targets = tokens[:-1], tokens[1:]
    logits, c = forward(inputs, p)
    loss = cross_entropy(logits, targets)
    shifted = logits - np.max(logits, axis=1, keepdims=True)
    probabilities = np.exp(shifted)
    probabilities /= np.sum(probabilities, axis=1, keepdims=True)
    probabilities[np.arange(len(targets)), targets] -= 1.0
    d_logits = probabilities * normalization

    # Output head backward: final LayerNorm -> vocabulary projection.
    d_output = c["normalized_final"].T @ d_logits
    d_output_bias = np.sum(d_logits, axis=0)
    d_final_norm = d_logits @ p["output"].T
    d_final = layer_norm_backward(c["final_hidden"], d_final_norm)

    # Feed-forward residual block backward.
    d_activation = d_final @ p["w2"].T
    d_w2 = c["activation"].T @ d_final
    d_b2 = np.sum(d_final, axis=0)
    d_pre = d_activation * gelu_derivative(c["pre_activation"])
    d_w1 = c["normalized_ffn"].T @ d_pre
    d_b1 = np.sum(d_pre, axis=0)
    d_ffn_norm = d_pre @ p["w1"].T
    d_attention_states = d_final + layer_norm_backward(
        c["attention_states"], d_ffn_norm)

    # Causal multi-head attention backward, including its residual and LayerNorm.
    attended_gradient = d_attention_states @ p["wo"].T
    d_wo = c["attended"].T @ d_attention_states
    d_q = np.zeros_like(c["q"])
    d_k = np.zeros_like(c["k"])
    d_v = np.zeros_like(c["v"])
    head_dim = HIDDEN // HEADS
    scale = math.sqrt(head_dim)
    for position, per_head in enumerate(c["weights"]):
        for head, weights in enumerate(per_head):
            start = head * head_dim
            weight_gradient = np.asarray([
                attended_gradient[position, start:start + head_dim]
                @ c["v"][prior, start:start + head_dim]
                for prior in range(position + 1)
            ])
            for prior in range(position + 1):
                d_v[prior, start:start + head_dim] += (
                    weights[prior] * attended_gradient[position, start:start + head_dim])
            weighted_mean = np.sum(weights * weight_gradient)
            for prior in range(position + 1):
                score_gradient = weights[prior] * (weight_gradient[prior] - weighted_mean)
                d_q[position, start:start + head_dim] += (
                    score_gradient * c["k"][prior, start:start + head_dim] / scale)
                d_k[prior, start:start + head_dim] += (
                    score_gradient * c["q"][position, start:start + head_dim] / scale)

    d_wq = c["normalized"].T @ d_q
    d_wk = c["normalized"].T @ d_k
    d_wv = c["normalized"].T @ d_v
    d_normalized = d_q @ p["wq"].T + d_k @ p["wk"].T + d_v @ p["wv"].T
    d_x0 = d_attention_states + layer_norm_backward(c["x0"], d_normalized)

    # Sparse embedding lookup backward; repeated token IDs accumulate.
    d_token_embedding = np.zeros_like(p["token_embedding"])
    d_position_embedding = np.zeros_like(p["position_embedding"])
    for position, token in enumerate(inputs):
        d_token_embedding[token] += d_x0[position]
        d_position_embedding[position] += d_x0[position]

    gradients = {
        "token_embedding": d_token_embedding,
        "position_embedding": d_position_embedding,
        "wq": d_wq, "wk": d_wk, "wv": d_wv, "wo": d_wo,
        "w1": d_w1, "b1": d_b1, "w2": d_w2, "b2": d_b2,
        "output": d_output, "output_bias": d_output_bias,
    }
    return loss, gradients


def checksums(values: np.ndarray) -> tuple[float, float, float]:
    flat = np.asarray(values, dtype=np.float64).ravel()
    indices = np.arange(1, flat.size + 1, dtype=np.float64)
    return (float(np.sum(flat)), float(np.dot(flat, indices)),
            float(np.dot(flat, flat)))


def simulate() -> list[dict]:
    parameters = initialize()
    first = {name: np.zeros_like(parameters[name]) for name in GROUPS}
    second = {name: np.zeros_like(parameters[name]) for name in GROUPS}
    results = []
    target_count = sum(len(sequence) - 1 for sequence in BATCH)
    normalization = 1.0 / target_count
    for step in range(1, 4):
        gradients = {name: np.zeros_like(parameters[name]) for name in GROUPS}
        weighted_loss = 0.0
        for sequence in BATCH:
            sequence_loss, sequence_gradient = sequence_gradients(
                list(sequence), parameters, normalization)
            weighted_loss += sequence_loss * (len(sequence) - 1)
            for name in GROUPS:
                gradients[name] += sequence_gradient[name]
        loss = weighted_loss / target_count
        beta1, beta2 = ADAM["beta1"], ADAM["beta2"]
        correction1 = 1.0 - beta1**step
        correction2 = 1.0 - beta2**step
        for name in GROUPS:
            gradient = gradients[name]
            first[name] = beta1 * first[name] + (1.0 - beta1) * gradient
            second[name] = beta2 * second[name] + (1.0 - beta2) * gradient * gradient
            first_hat = first[name] / correction1
            second_hat = second[name] / correction2
            adaptive = first_hat / (np.sqrt(second_hat) + ADAM["epsilon"])
            parameters[name] -= ADAM["learning_rate"] * (
                adaptive + ADAM["weight_decay"] * parameters[name])
        if not math.isfinite(loss) or any(
            not np.all(np.isfinite(parameters[name])) for name in GROUPS
        ):
            raise FloatingPointError("non-finite training state")
        results.append({
            "loss": loss,
            "checksums": {name: checksums(parameters[name]) for name in GROUPS},
        })
    return results


def emit() -> None:
    for step, result in enumerate(simulate(), start=1):
        print(f"LOSS|{step}|{result['loss']:.17g}")
        for name in GROUPS:
            values = result["checksums"][name]
            print(f"CHECKSUM|{step}|{name}|{values[0]:.17g}|{values[1]:.17g}|{values[2]:.17g}")


class FullTrainingOracleTests(unittest.TestCase):
    def test_three_step_oracle_is_deterministic_and_finite(self) -> None:
        first = simulate()
        second = simulate()
        self.assertEqual(first, second)
        self.assertEqual(len(first), 3)
        for result in first:
            self.assertTrue(math.isfinite(result["loss"]))
            self.assertEqual(set(result["checksums"]), set(GROUPS))
            for checksum in result["checksums"].values():
                self.assertTrue(all(math.isfinite(value) for value in checksum))


if __name__ == "__main__":
    if "--emit" in sys.argv:
        emit()
    else:
        unittest.main()
