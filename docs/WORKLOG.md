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


## 2026-12-20 — M5d-d Gate C evidence archived

- Base: `main` at `45266080af4d0a186704acd6d63017cc962103fa`.
- Pull request: #47, merged as `16923d677ccae1144e383be3254d875f1cd95c65`.
- Scope: archive the six machine-readable HEART-012 run-evidence JSON files, add the Gate C-only acceptance record, and update the README and consolidation roadmap.
- CI: Rust CI run #2176 (`50577040799`) passed Format, Clippy, and Tests on the PR head.
- Gate C result: Transformer test PPL **5.710313**; Bigram baseline test PPL **14.430682**. Validation PPL was used for checkpoint selection; the test split remained report-only for final evaluation.
- Training evidence: workflow run `50560017139`, job `156008225868`, checkpoint artifact `17339685366` (`heart012-run-001`). No retraining was performed for this documentation merge.
- Gate E remains pending. The merge does not accept full HEART-012 and does not establish open-domain conversation, instruction following, coding ability, multi-split robustness, or mobile performance.
- HEART-008 remains not accepted pending its multi-split robustness gate.
