"""Independent NumPy forward oracle for HEART-011.

The parameter stream intentionally mirrors the documented SplitMix64 initializer,
not the Rust implementation. This is a separate implementation used to detect
shared forward/backward mistakes that finite differences cannot detect.
"""
from __future__ import annotations

import math
import unittest

import numpy as np

VOCAB = 256
HIDDEN = 64
HEADS = 4
FFN = 128
CONTEXT = 64
SEED = 0x53414B555241
TOKENS = [32 + index % 90 for index in range(32)]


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

    def matrix(self, rows: int, columns: int, fan_in: int, fan_out: int) -> np.ndarray:
        bound = math.sqrt(6.0 / (fan_in + fan_out))
        values = [(((self.next() >> 11) / float(1 << 53)) * 2.0 - 1.0) * bound
                  for _ in range(rows * columns)]
        return np.asarray(values, dtype=np.float64).reshape(rows, columns)


def layer_norm(values: np.ndarray) -> np.ndarray:
    mean = np.mean(values, axis=-1, keepdims=True)
    variance = np.mean((values - mean) ** 2, axis=-1, keepdims=True)
    return (values - mean) / np.sqrt(variance + 1e-5)


def gelu(values: np.ndarray) -> np.ndarray:
    scaled = 0.7978845608 * (values + 0.044715 * values**3)
    return 0.5 * values * (1.0 + np.tanh(scaled))


def initialize() -> dict[str, np.ndarray]:
    rng = SplitMix64(SEED)
    return {
        "token_embedding": rng.matrix(VOCAB, HIDDEN, HIDDEN, HIDDEN),
        "position_embedding": rng.matrix(CONTEXT, HIDDEN, HIDDEN, HIDDEN),
        "wq": rng.matrix(HIDDEN, HIDDEN, HIDDEN, HIDDEN),
        "wk": rng.matrix(HIDDEN, HIDDEN, HIDDEN, HIDDEN),
        "wv": rng.matrix(HIDDEN, HIDDEN, HIDDEN, HIDDEN),
        "wo": rng.matrix(HIDDEN, HIDDEN, HIDDEN, HIDDEN),
        "w1": rng.matrix(HIDDEN, FFN, HIDDEN, FFN),
        "b1": np.zeros(FFN, dtype=np.float64),
        "w2": rng.matrix(FFN, HIDDEN, FFN, HIDDEN),
        "b2": np.zeros(HIDDEN, dtype=np.float64),
        "output": rng.matrix(HIDDEN, VOCAB, HIDDEN, VOCAB),
        "output_bias": np.zeros(VOCAB, dtype=np.float64),
    }


def forward(tokens: list[int], parameters: dict[str, np.ndarray]) -> np.ndarray:
    if not tokens or len(tokens) > CONTEXT or min(tokens) < 0 or max(tokens) >= VOCAB:
        raise ValueError("invalid token sequence")
    p = parameters
    x = p["token_embedding"][tokens] + p["position_embedding"][:len(tokens)]
    normalized = layer_norm(x)
    q = normalized @ p["wq"]
    k = normalized @ p["wk"]
    v = normalized @ p["wv"]

    attended = np.zeros_like(x)
    head_dim = HIDDEN // HEADS
    for position in range(len(tokens)):
        for head in range(HEADS):
            start = head * head_dim
            scores = q[position, start:start + head_dim] @ k[:position + 1, start:start + head_dim].T
            scores = scores / math.sqrt(head_dim)
            weights = np.exp(scores - np.max(scores))
            weights /= np.sum(weights)
            attended[position, start:start + head_dim] = weights @ v[:position + 1, start:start + head_dim]

    x = x + attended @ p["wo"]
    normalized = layer_norm(x)
    x = x + gelu(normalized @ p["w1"] + p["b1"]) @ p["w2"] + p["b2"]
    normalized = layer_norm(x)
    return normalized @ p["output"] + p["output_bias"]


def checksums(logits: np.ndarray) -> tuple[float, float, float]:
    vocabulary_indices = np.arange(VOCAB, dtype=np.float64)[None, :]
    return (
        float(np.sum(logits)),
        float(np.sum(logits * vocabulary_indices)),
        float(np.sum(logits * logits)),
    )


class ForwardOracleTests(unittest.TestCase):
    def test_seeded_full_decoder_forward_matches_published_golden(self) -> None:
        logits = forward(TOKENS, initialize())
        self.assertEqual(logits.shape, (32, VOCAB))
        expected = (
            107.57818105101273,
            12151.238180120423,
            3265.25148247833,
        )
        for actual, target in zip(checksums(logits), expected):
            self.assertLessEqual(abs(actual - target), 1e-10)
        self.assertAlmostEqual(float(logits[0, 0]), -0.22532565696006115, places=10)
        self.assertAlmostEqual(float(logits[-1, 255]), -0.7228856823133238, places=10)


if __name__ == "__main__":
    unittest.main()
