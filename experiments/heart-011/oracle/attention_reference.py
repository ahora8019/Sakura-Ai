"""Independent NumPy causal-attention forward/backward oracle for HEART-011."""
import unittest
import numpy as np

INPUTS = np.array([
    [0.2, -0.4, 0.7, 1.1],
    [-0.3, 0.9, 0.1, -0.8],
    [1.0, 0.5, -0.6, 0.2],
], dtype=np.float64)
WQ = np.array([0.2,-0.1,0.3,0.4,-0.5,0.6,0.1,-0.2,0.7,0.2,-0.3,0.5,0.4,-0.6,0.8,-0.1]).reshape(4,4)
WK = np.array([-0.2,0.3,0.1,-0.4,0.6,0.2,-0.5,0.7,0.1,-0.3,0.8,0.2,-0.4,0.5,0.3,0.6]).reshape(4,4)
WV = np.array([0.5,0.1,-0.2,0.3,-0.4,0.7,0.2,-0.1,0.6,-0.5,0.4,0.2,0.3,0.8,-0.6,0.1]).reshape(4,4)
WO = np.array([0.1,0.2,-0.3,0.4,-0.5,0.6,0.7,-0.2,0.3,-0.4,0.5,0.1,-0.6,0.2,0.8,-0.1]).reshape(4,4)
UPSTREAM = np.array([
    [0.6,-0.2,0.4,0.1],
    [-0.3,0.7,0.2,-0.5],
    [0.8,0.1,-0.4,0.3],
], dtype=np.float64)


def layer_norm(x):
    mean = np.mean(x, axis=-1, keepdims=True)
    variance = np.mean((x - mean) ** 2, axis=-1, keepdims=True)
    return (x - mean) / np.sqrt(variance + 1e-5)


def layer_norm_backward(x, upstream):
    mean = np.mean(x)
    variance = np.mean((x - mean) ** 2)
    inverse_std = 1.0 / np.sqrt(variance + 1e-5)
    normalized = (x - mean) * inverse_std
    return inverse_std * (upstream - np.mean(upstream)
                          - normalized * np.mean(upstream * normalized))


def attention_backward(inputs, wq, wk, wv, wo, upstream):
    hidden, heads = 4, 2
    head_dim = hidden // heads
    normalized = layer_norm(inputs)
    q, k, v = normalized @ wq, normalized @ wk, normalized @ wv
    attended = np.zeros_like(inputs)
    weights_by_position = []
    # The upper triangle is explicitly represented as exact zeros in this oracle.
    mask = np.triu(np.ones((len(inputs), len(inputs)), dtype=bool), k=1)
    full_weights = np.zeros((heads, len(inputs), len(inputs)), dtype=np.float64)
    for position in range(len(inputs)):
        per_head = []
        for head in range(heads):
            start = head * head_dim
            scores = q[position, start:start+head_dim] @ k[:position+1, start:start+head_dim].T
            scores = scores / np.sqrt(head_dim)
            probabilities = np.exp(scores - np.max(scores))
            probabilities /= np.sum(probabilities)
            full_weights[head, position, :position+1] = probabilities
            per_head.append(probabilities)
            attended[position, start:start+head_dim] = probabilities @ v[:position+1, start:start+head_dim]
        weights_by_position.append(per_head)

    attended_gradient = upstream @ wo.T
    wo_gradient = attended.T @ upstream
    q_gradient = np.zeros_like(q)
    k_gradient = np.zeros_like(k)
    v_gradient = np.zeros_like(v)
    for position, per_head in enumerate(weights_by_position):
        for head, probabilities in enumerate(per_head):
            start = head * head_dim
            weight_gradient = np.array([
                attended_gradient[position, start:start+head_dim] @ v[prior, start:start+head_dim]
                for prior in range(position+1)
            ])
            for prior in range(position+1):
                v_gradient[prior, start:start+head_dim] += probabilities[prior] * attended_gradient[position, start:start+head_dim]
            weighted_mean = np.sum(probabilities * weight_gradient)
            for prior in range(position+1):
                score_gradient = probabilities[prior] * (weight_gradient[prior] - weighted_mean)
                q_gradient[position, start:start+head_dim] += score_gradient * k[prior, start:start+head_dim] / np.sqrt(head_dim)
                k_gradient[prior, start:start+head_dim] += score_gradient * q[position, start:start+head_dim] / np.sqrt(head_dim)

    wq_gradient = normalized.T @ q_gradient
    wk_gradient = normalized.T @ k_gradient
    wv_gradient = normalized.T @ v_gradient
    normalized_gradient = q_gradient @ wq.T + k_gradient @ wk.T + v_gradient @ wv.T
    input_gradient = np.stack([
        upstream[position] + layer_norm_backward(inputs[position], normalized_gradient[position])
        for position in range(len(inputs))
    ])
    return input_gradient, wq_gradient, wk_gradient, wv_gradient, wo_gradient, full_weights, mask


class AttentionOracleTests(unittest.TestCase):
    def test_all_attention_gradient_groups_match_independent_golden(self):
        gradients = attention_backward(INPUTS, WQ, WK, WV, WO, UPSTREAM)
        expected = [
            (1.8, 2.0758068167230737, 0.279695975196659, -0.10300274841361773),
            (0.0, 0.6711109427036073, -0.3636364142812758, 0.05265573146076495),
            (0.0, 0.77532403138434, 0.3112870092877526, -0.010341791129861479),
            (0.0, 4.947831421379449, 0.09635962909242408, -1.0765143897086222),
            (0.6054123543068026, 3.515824034863004, 0.7409618620059584, 0.1998598737697904),
        ]
        for actual, golden in zip(gradients[:5], expected):
            observed = (float(actual.sum()), float((actual * actual).sum()),
                        float(actual.flat[0]), float(actual.flat[-1]))
            np.testing.assert_allclose(observed, golden, rtol=0.0, atol=1e-10)

    def test_causal_mask_upper_triangle_is_exact_zero(self):
        *_, weights, mask = attention_backward(INPUTS, WQ, WK, WV, WO, UPSTREAM)
        self.assertTrue(np.all(weights[mask[None, :, :].repeat(2, axis=0)] == 0.0))


if __name__ == "__main__":
    unittest.main()
