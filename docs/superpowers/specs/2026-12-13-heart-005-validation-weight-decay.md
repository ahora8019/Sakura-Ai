# HEART-005 validation and weight-decay experiment

- **Status:** Implemented on an isolated follow-up branch; CI and runtime results pending.
- **Branch:** experiments/heart-005-validation-wd.
- **Parent:** experiments/heart-005-adam-tanh.
- **Approval:** Product Owner explicitly approved a separate validation/regularization experiment on 2026-12-13.
- **Baseline branches:** milestones/heart-005 and experiments/heart-005-adam-tanh are not modified by this branch.

## Data protocol

- Generate the same 648 deterministic synthetic examples and stratify independently by the three rule families.
- Preserve the original 25% final test partition: 54 examples per pattern, 162 total.
- Split only the remaining 75% training partition into approximately 80% train / 20% validation: 130 train and 32 validation examples per pattern (390 / 96 total; 80.25% / 19.75% due to integer stratification).
- Train batches read only train; validation metrics read only train and validation; the final test partition is evaluated only once, after selecting weight decay.
- The train-only smoothed baseline is scored on validation, never on final test. Acceptance tests explicitly mutate final-test targets and verify baseline metrics do not change.

## Training protocol

- Preserve the existing 21→48→6 Tanh MLP, Adam beta1=0.9, beta2=0.999, epsilon=1e-8, learning rate 0.01, batch size 16, and 100,000-step cap.
- Sweep decoupled weight decay values: 0.0, 1e-5, 1e-4, 1e-3.
- Apply decay to input/output weight matrices only, not biases.
- Run all six fixed initialization seeds (0, 1, 7, 42, 2026, u64::MAX) for every candidate. Select the candidate with the lowest mean final validation cross-entropy across the six seeds; mean validation accuracy is reported as a secondary metric.
- Retain the seed-42 model for the selected candidate as the representative final model. Evaluate its untouched test partition once after candidate selection.
- Emit train/validation cross-entropy and validation accuracy every 5,000 optimizer steps for every candidate/seed.

## Checkpoint contract

- Checkpoint schema v3 persists the configured weight decay alongside training cursor, model parameters, and Adam first/second moments.
- Loading validates weight decay is finite and non-negative.
- A resumed run cannot silently change its weight-decay configuration.
- Tests verify checkpoint reload and resumed-training parity with nonzero weight decay.

## Acceptance and caveats

- Verify deterministic 80/20 split, per-pattern stratification, pairwise disjointness, completeness, and no validation/test leakage into training batches.
- Verify validation metrics use only the validation partition and train-only baseline scoring uses validation labels only.
- Verify invalid weight decay is rejected before mutation, the hard step budget remains enforced, and Adam state survives checkpoint/resume.
- This is a hyperparameter-selection experiment, not evidence of Grokking or natural-language capability.
- The final test result is reported for the selected weight decay and representative seed only. It must not be used to revise the candidate ranking.
- No production integration, main-branch edits, PR, merge, external data, GPU/mobile claims, or changes to L0.


## First release-sweep results (GitHub Actions run 76)

- Artifact: heart-005-run-49044855840 (artifact ID 16647360334). The validation-sweep and artifact-upload steps succeeded; the enclosing run was subsequently marked cancelled by a documentation-only push after those steps had completed. Run 77 is repeating the same commit contents for a clean workflow completion.
- Validation baseline from train-only smoothed frequencies: cross-entropy 1.82633664; accuracy 21.7949%.
- Mean final validation metrics across six seeds:
  - WD 0: CE 4.11635604; accuracy 60.7639%.
  - WD 1e-5: CE 4.08962121; accuracy 60.5903%.
  - WD 1e-4: CE 3.91246948; accuracy 59.7222%.
  - WD 1e-3: CE 3.40320193; accuracy 63.3681%.
- WD 1e-3 wins the declared final-validation-CE selection criterion, but it does not beat the validation baseline.
- For every one of the 24 candidate/seed runs, the lowest recorded validation CE occurred at the first checkpoint (5,000 steps). Mean best-checkpoint validation CE was 1.96682042 (WD 0), 1.96647015 (1e-5), 1.96333296 (1e-4), and 1.93401582 (1e-3). Thus 100,000 steps materially worsened validation CE.
- Selected WD 1e-3, representative seed 42, final untouched test metrics: CE 3.20532461; accuracy 66.6667%. Per-pattern test accuracy: 70.3704%, 64.8148%, 64.8148%. The test result did not influence candidate selection.
- Interpretation: regularization improves the final validation score relative to WD=0, but the MLP remains poorly calibrated/overconfident on held-out combinations as reflected by high CE. Early stopping is now the most evidence-supported next experiment; do not claim Grokking or generalization success.
