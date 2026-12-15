# HEART-011 — Reproducible Training Run Manifest

## Purpose

The model/AdamW checkpoint preserves the state needed for the next optimizer update. It does not identify the corpus, the train/validation/test partitions, the sample-order algorithm, or the position of the data loader. A restored trainer could therefore receive a different next batch while appearing to resume successfully.

The run manifest binds those external inputs to the saved model and optimizer state.

## Version 2 recorded fields

- corpus_id and corpus_license: stable corpus revision and caller-supplied license reference.
- corpus_sha256: SHA-256 digest of the canonical ordered corpus document IDs and exact UTF-8 text bytes.
- train_split_sha256, validation_split_sha256, and test_split_sha256: SHA-256 digests of each canonical ordered split.
- split_algorithm and split_seed: the deterministic whole-document assignment method and seed.
- shuffle_algorithm and shuffle_seed: the deterministic per-epoch batch-order method and seed.
- data_loader_version, batch_size, and drop_last: the batching contract.
- train_sample_count: number of contiguous byte-sequence samples in the training split.
- epoch and next_sample_index: zero-based epoch and the number of positions already consumed from that epoch's shuffled sample order.
- completed_steps: optimizer updates completed so far; it must equal the trainer's step counter.

The split hashes and corpus hash use SHA-256 over length-prefixed document identifiers and UTF-8 text, ordered by document identifier. The data pipeline's split algorithm identifier is fnv1a-seeded-splitmix64-key-sort-v1; the batch-order identifier is splitmix64-fisher-yates-v1.

## Binary formats

- SKM01102: version-2 training run manifest.
- SKT01101: model weights plus AdamW configuration, moments, and shared trainer step.
- SKR01102: combined container holding the training checkpoint and the version-2 manifest.

The decoders reject unknown magic/version values, invalid UTF-8, invalid field values, malformed lengths, truncation, and trailing bytes. The combined checkpoint rejects a mismatch between manifest.completed_steps and DecoderTrainer::step().

Version 2 adds the split algorithm and split seed. It is intentionally not parsed as version 1; the format magic distinguishes the layouts.

## Dataset and resume contract

The current TrainingDataset builder accepts a vector of caller-supplied UTF-8 documents in memory. It:
1. Requires at least three uniquely identified non-empty documents.
2. Sorts documents canonically and creates whole-document train/validation/test splits using the recorded split algorithm and seed.
3. Preserves exact UTF-8 bytes without Unicode normalization or text rewriting.
4. Splits each document into bounded byte sequences of at most context_length + 1 bytes, with a one-byte overlap so every within-document next-byte target is retained.
5. Computes the corpus and split SHA-256 digests and creates the initial run manifest.

TrainingDataset::epoch_batcher verifies the manifest against the exact corpus ID, license reference, corpus hash, all three split hashes, split algorithm/seed, data-loader version, and sample count before reconstructing a batch order. The batcher is bound to the dataset instance; it cannot be passed a different sample vector with the same length.

For a training loop, the caller should:
1. Obtain the next batch from the dataset-bound batcher.
2. Call DecoderTrainer::train_batch.
3. Only after the update succeeds, call EpochBatcher::write_progress with the trainer's current step.
4. Serialize the model, trainer, and updated manifest together with encode_training_run_checkpoint.

A crash before the combined checkpoint is durably written leaves the previous checkpoint as the recovery point. A caller must not persist progress metadata ahead of the model/optimizer state it describes.

## Explicit limits

The module does not read files, download a corpus, normalize Unicode, verify source provenance, grant or validate dataset licenses, or prove that supplied license references authorize model training. It does not implement a streaming data loader or cryptographic signatures for external source records. Corpus acquisition, review, immutable source storage, and file-backed ingestion remain separate tasks.

A manifest records declared metadata and hashes; it is not itself proof that the source is lawful or that a caller faithfully supplied the hashed corpus.
