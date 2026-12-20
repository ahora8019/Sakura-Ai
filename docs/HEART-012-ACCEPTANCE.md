# HEART-012 — Gate C Acceptance (M5d-c Complete)

## Acceptance Scope

This document records acceptance of **Gate C only** for HEART-012, based on the completed M5d-c training/evaluation run.

- **Gate C: PASSED.** The trained Transformer achieved a lower validation perplexity than the strongest declared baseline, and its final held-out test perplexity was also lower than that baseline.
- **Gate E (sample quality): NOT YET EVALUATED.**
- **Full HEART-012 acceptance: PENDING Gate E.** This document does not declare the full HEART-012 milestone accepted.

The artifact's `final-results.json` reports `accepted: true`; that result is scoped to the Gate C evaluation represented by this run, not to all HEART-012 gates.

## Run Metadata

| Field | Value |
|---|---|
| Workflow run | [50560017139](https://github.com/ahora8019/Sakura-Ai/actions/runs/50560017139) |
| Job | 156008225868 |
| Source branch | `main` |
| Source SHA | `45266080af4d0a186704acd6d63017cc962103fa` |
| Run status | `completed / success` |
| Start | 2026-12-20 00:34:15 UTC |
| Duration | 17m 14s |
| Artifact | `heart012-run-001` |
| Artifact ID | `17339685366` |
| Artifact size | 1,427,302 bytes (GitHub-reported compressed artifact size) |
| Artifact expiration | 2027-01-19 |

The archived run contains six JSON evidence files and a training checkpoint. The checkpoint binary is intentionally excluded from this documentation PR.

## Corpus Summary

| Field | Value |
|---|---:|
| Corpus ID | `heart-012-public-docs` |
| Documents | 277 |
| Train samples | 12,031 |
| Validation samples | 1,372 |
| Test samples | 1,699 |
| Train target bytes | 381,304 |
| Validation target bytes | 43,532 |
| Test target bytes | 53,825 |
| Total corpus bytes | **478,938** |

**478,938 bytes** is derived as 478,661 target bytes (381,304 + 43,532 + 53,825) plus 277 document-end bytes (one per document, excluded from target-byte counts). This is consistent with the corpus size reported in PR #45.

Declared corpus licensing:
- Python: PSF License Version 2; Zero-Clause BSD for documentation examples.
- Rust Book: MIT OR Apache-2.0.

Corpus SHA-256: `c00d1ed8b2965f9fb7835e906c116312a4ee73bf3e918585f94dcfcb2fbc6a82`

Source manifest SHA-256: `3ce0a98b92a9f3f7bec20fdda4c39680498910ccf4ed641347ee82e77efbf1f9`

## Training Configuration

| Parameter | Value |
|---|---:|
| Epochs | 20 |
| Batch size | 4 |
| Learning rate | 0.001 |
| Context length | 32 |
| Weight decay | 0.01 |
| Training seed | 374947438028656658 |
| Split seed | 374947438028656659 |

The exact configuration and split hashes are preserved in the adjacent JSON evidence files.

## Evaluation Results

Perplexity (lower is better):

| Model | Validation PPL | Test PPL |
|---|---:|---:|
| Random | 256.000000 | 256.000000 |
| Unigram | 29.820963 | 30.037490 |
| Bigram (best baseline) | 14.949245 | 14.430682 |
| HEART-012 Transformer | **5.874739** | **5.710313** |

Checkpoint selection used validation perplexity. The final test perplexity is reported as the held-out evaluation result; it is not identified as the selection metric.

The Transformer validation perplexity decreased from 309.511451 at epoch 0 to 5.874739 at epoch 20. The recorded history also shows 5.961030 at epoch 15 and 5.874739 at epoch 20.

## Gate C Verdict

**PASSED — M5d-c complete.**

Evidence in this run shows:
- The selected Transformer checkpoint outperformed the strongest declared baseline (Bigram) on validation perplexity.
- The final Transformer test perplexity (5.710313) was lower than the Bigram test perplexity (14.430682).
- Configuration, corpus metadata, split manifest, baseline metrics, training history, and final metrics are archived as machine-readable JSON.

This verdict is limited to the Gate C training/evaluation result. It does not imply sample-quality acceptance, broad language capability, or completion of all HEART-012 gates.

## Model Capabilities and Limits

This experiment supports the claim that the trained model learned statistical patterns from the declared public-document corpus sufficiently to outperform the listed baselines on the reported perplexity measurements.

It does **not** establish:
- natural or coherent open-domain conversation;
- instruction following or assistant behavior;
- broad factual or general knowledge;
- reliable coding or multi-step reasoning;
- robustness across multiple corpus splits or initializations;
- performance on mobile or other user hardware.

Perplexity improvement is evidence of a learning signal on this evaluation setup, not proof of those capabilities.

## Remaining Acceptance Work

### Gate E — Sample Quality

**Status: PENDING.**

Gate E requires:
- 2–3 short generated samples, each 10–20 words;
- author review of those samples.

The corpus sources are public and use the declared PSF / Zero-Clause BSD and MIT / Apache-2.0 licensing. The samples do not require redaction; they require review.

Gate E will be completed in a follow-up milestone using a separate workflow or an explicitly extended training workflow. No sample generation or Gate E evaluation is part of M5d-d.

Full HEART-012 acceptance remains pending until Gate E and every other applicable acceptance gate have been evaluated and accepted.

## Reproducibility

The following run evidence is stored under `experiments/heart-012/runs/run-001/`:

- `config.json`
- `corpus-metadata.json`
- `split-manifest.json`
- `baseline-results.json`
- `training-history.json`
- `final-results.json`

The original GitHub Actions artifact is `heart012-run-001` (ID `17339685366`). Its checkpoint binary is not included in this documentation PR.
