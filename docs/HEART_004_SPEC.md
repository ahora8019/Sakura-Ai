# HEART-004 — Tiny character-level next-token model

- **Status:** In progress; Product Owner approved the three-milestone sequence.
- **Prerequisites:** HEART-002 checkpoint persistence is complete. HEART-003 benchmark qualification and backend decision are complete.
- **Branch:** `milestones/heart-004`, based on the completed `milestones/heart-003` branch.
- **Implementation boundary:** Isolated experiment under `experiments/heart-004`. Do not modify the production workspace, HEART-001/002 code, L0 governance, or dataset-ingestion lifecycle.

## Goal

Prove a complete, bounded neural-learning loop using a tiny character-level next-token model initialized from a deterministic seed and trained only on a fixed Sakura-generated toy corpus.

## Model and data

- Pure Rust prototype; no Burn/Candle production dependency.
- Character vocabulary: fixed, documented six-character alphabet for this first experiment.
- Architecture: learned character embedding followed by a linear projection to vocabulary logits and softmax cross-entropy.
- Context length: one previous character. This is intentionally a small proof, not a Transformer or production language model.
- Corpus: deterministic generated cyclic toy sequences only; no external or private data.
- Split: distinct generated sequences are assigned to train and held-out sets before any optimizer step. The held-out split must not be used for gradient updates.
- Baseline: unigram next-character distribution computed from training targets only.

## Resource and reproducibility limits

- Fixed seeded initialization and deterministic sample order.
- Hard maximum training-step budget; requests beyond it fail before mutating parameters.
- Small explicit parameter-count ceiling and bounded checkpoint size.
- Checkpoint format version 2 includes vocabulary, context length, embedding dimensions, seed, training cursor, and parameters; loading validates all fields before constructing the model.
- Save/load must preserve held-out metrics and fixed-input predictions.

## Acceptance gates

1. Training loss decreases on the training split.
2. Held-out cross-entropy improves over the train-only unigram baseline and held-out exact-match accuracy is at least 95%; otherwise report failure to generalize and do not claim success.
3. All six held-out context pairs are predicted correctly by the acceptance test; do not describe this toy rule-learning result as broad language generalization.
4. Autoregressive generation reproduces the expected alternating toy sequence and enforces context/length validation.
5. Same seed/configuration reproduces metrics and predictions within documented deterministic guarantees.
6. Save/load preserves predictions and evaluation metrics.
7. Malformed, truncated, incompatible, oversized checkpoints fail closed.
8. Step and parameter limits are enforced; report parameter count, checkpoint size, training steps, training time, inference latency, and peak memory where the environment exposes them.
9. Format, Clippy, tests, and CI pass; exact environment and run IDs are recorded in `AGENT_WORKLOG.md`.

## Explicit non-goals

- No production LLM, Transformer, large-scale pretraining, fine-tuning, external dataset ingestion, BPE/tokenizer, model-provider integration, autonomous-agent claims, GPU/mobile/Redmi 13C performance claims, or SSD-as-VRAM claims.
- No changes to main, no PR/merge, and no production dataset activation without separate Product Owner approval.

## Exit decision

At completion, record whether the pure-Rust tiny model proves the learning path and whether any measured limitation justifies a separate backend experiment. Passing this milestone does not imply production readiness.
