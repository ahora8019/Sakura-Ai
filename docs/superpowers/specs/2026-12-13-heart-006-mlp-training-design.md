# HEART-006-B — Trainable sinusoidal GELU MLP

## Goal

Test whether replacing HEART-005's 21D one-hot symbol inputs and tanh MLP with a compact modulo-aware sinusoidal representation and GELU improves held-out compositional generalization without increasing hidden width.

## Architecture

- Pattern identity: 3-way one-hot.
- Each of x, y, z in Z/6Z: [sin(theta), cos(theta), sin(2 theta), cos(2 theta)], theta = 2*pi*symbol/6.
- Input width: 3 + 3*4 = 15.
- Hidden: 48 units, tanh-approximate GELU.
- Output: 6 logits, stable softmax.
- Trainable parameter count: 15*48 + 48 + 48*6 + 6 = 1,062.
- Xavier Normal for both weight matrices, sigma = sqrt(2/(fan_in + fan_out)); biases zero.
- Adam beta1=.9, beta2=.999, epsilon=1e-8, learning rate .01, batch size 16.
- Decoupled weight decay 1e-3 on weight matrices only.
- Maximum 100,000 mini-batch updates.

## Data and evaluation protocol

- Deterministic synthetic corpus: 648 examples, 216 per rule family.
- Rules: ModularSum=(x+y+z)%6; ModularProductOffset=(x*y+z)%6; FoldedXor=(x XOR y XOR z)%6.
- Fixed seed-42 split: 130 train, 32 validation, 54 held-out per pattern (390/96/162 total).
- Six initialization seeds: 0, 1, 7, 42, 2026, u64::MAX.
- Validation every 1,000 updates; patience 5; min_delta 1e-4. Keep best validation snapshot.
- Final held-out test is inspected once for predeclared representative seed 42 only.
- Report overall and per-pattern held-out CE/accuracy, validation learning curves, best/stopping steps, runtime.
- Compare validation CE to the train-only smoothed baseline; training loss alone is not evidence of success.

## Acceptance

- Deterministic dataset and split; no partition overlap.
- Finite normalized probabilities and bounded training steps.
- One update changes parameters; loss decreases on training examples over a short controlled run.
- Six seeds reproduce identical metrics.
- CI Format, Clippy, tests, and six-seed evaluation pass.
- Model quality is judged on validation and untouched held-out metrics, not on CI status.

## Boundaries

Isolated experiment branch only. No main edits, PR, merge, production promotion, external/private data, GPU/mobile qualification, or L0 changes. This is a synthetic algorithm experiment, not evidence of natural-language reasoning.
