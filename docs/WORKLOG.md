# Sakura AI Engineering Worklog

## 2026-12-17 — Post-M5d-b checkpoint persistence

- Base: `main` at `d2685a9f1752ac45e951dc21996b8b4c94e942c7` (M5d-b merge).
- Work branch: `engineering/m5d-b-checkpoint-persistence`.
- Pull request: #43.
- Scope: connect HEART-012 training to the existing resumable checkpoint and data-loader progress APIs.
- RED evidence: Baselines CI run `49958783377` failed at the expected missing `training-checkpoint.bin` assertion before implementation.
- GREEN evidence for implementation commit `8bd84f865c0354d1e504c72d6020a0ed8ffca40f`:
  - Baselines CI run `49958948079`: PASS.
  - Workspace CI run `49958947969`: PASS.
  - Synthetic end-to-end test: 1 passed; the persisted checkpoint was deterministic across repeated synthetic runs and decoded/re-encoded with matching trainer-step metadata.
- The harness now records batcher progress, stores the validation-selected model/optimizer/run-manifest checkpoint in the caller's output directory, and restores it for report-only Test evaluation.
- No real corpus, production dataset, or model weights were added to the repository.
- Validation remains the only split used for checkpoint selection and acceptance. Test remains report-only.
- This work does not establish model-learning quality or HEART-008 acceptance.
