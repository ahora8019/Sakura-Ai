# HEART-011 — Reproducible Training Run Manifest

## Purpose

The weight-and-optimizer checkpoint preserves the state needed for the next AdamW update. It does not identify the corpus, the exact train/validation/test partitions, the shuffle implementation, or the position of the data loader. A restored trainer could therefore receive a different next batch while appearing to resume successfully.

The run manifest binds those external training inputs to the saved model and optimizer state.

## Recorded fields

- corpus_id and corpus_license: stable corpus revision and its declared license reference.
- corpus_sha256: SHA-256 digest of the canonical corpus artifact.
- train_split_sha256, validation_split_sha256, and test_split_sha256: SHA-256 digests of the canonical ordered split memberships.
- shuffle_algorithm and shuffle_seed: the deterministic shuffle implementation identifier and seed.
- data_loader_version, batch_size, and drop_last: the ordering/batching contract.
- epoch and next_sample_index: zero-based epoch and the number of samples already consumed from that epoch's shuffled training order.
- completed_steps: optimizer updates completed so far; it must equal the trainer's step counter.

The library stores 32-byte digests supplied by the dataset pipeline. It does not read a dataset, calculate its hashes, validate external license grants, or reconstruct a caller-owned data loader. The caller must use the same corpus bytes, split canonicalization, shuffle algorithm/version, and batching semantics after restore.

## Combined checkpoint

encode_training_run_checkpoint writes one versioned SKR01101 container holding:

1. The existing SKT01101 model + AdamW training checkpoint.
2. The versioned SKM01101 run manifest.

decode_training_run_checkpoint validates both payloads and rejects mismatched trainer/manifest update counts. Both nested formats reject malformed lengths, invalid values, truncation, and trailing bytes.

## Resume contract

After restoring the combined checkpoint, the caller must:

1. Resolve the exact corpus revision and verify its SHA-256 digest.
2. Recreate the train/validation/test splits and verify their ordered-membership digests.
3. Recreate the declared shuffle implementation/version using the saved seed.
4. Recreate the same batching policy and resume at epoch / next_sample_index.
5. Confirm the data loader's next batch before performing another optimizer update.

The manifest makes the required state explicit; it is not itself proof that a corpus is licensed or that an external data loader obeyed the contract.
