# HEART-011 — Reproducible Training Run Manifest

## Purpose

The model/AdamW checkpoint preserves the state needed for the next optimizer update. It does not identify the corpus, its source manifest, the train/validation/test partitions, the sample-order algorithm, or the data-loader position. The run manifest binds these inputs to the saved model and optimizer state.

## Version 5 recorded fields

- corpus_id and corpus_license: stable corpus revision and caller-supplied corpus-level license reference.
- corpus_sha256: SHA-256 digest of canonical ordered document IDs and exact UTF-8 text bytes.
- source_manifest_sha256: SHA-256 fingerprint of the canonical caller-authored file-source manifest. It includes corpus ID/license and, for every document, ID, relative path, source URI, per-document license reference, and expected file SHA-256. Records are ordered by document ID before hashing. A zero digest denotes an in-memory dataset with no external source manifest.
- curation_review_sha256: SHA-256 of the strict `SKV01101` curator decision artifact. It binds the training run to the recorded near-duplicate decisions; all-zero denotes that no similarity-review artifact was supplied. The reviewer ID and record ID in that artifact are declared metadata, not authenticated identity or a digital signature.
- tokenizer_id, tokenizer_profile, and tokenizer_sha256: exact tokenizer artifact ID, preprocessing profile, and SHA-256 of its serialized bytes. HEART-011 is pinned to `heart009.byte-only.v1`, `utf8-byte-bpe-v1`, and `c6b6937129e72e5cca1469357744139c91dd96205a0d922fd810dd3c1d7fa99c`. Tokenizer identity is mandatory, including for in-memory datasets.
- train_split_sha256, validation_split_sha256, and test_split_sha256: SHA-256 digests of each canonical ordered split.
- split_algorithm and split_seed: deterministic whole-document assignment method and seed.
- shuffle_algorithm and shuffle_seed: deterministic per-epoch batch-order method and seed.
- data_loader_version, batch_size, and drop_last: the batching contract. Version 2 uses the group-aware split algorithm; older version-1 assignments are rejected by the dataset-bound batcher.
- train_sample_count: number of contiguous byte-sequence samples in the training split.
- epoch and next_sample_index: zero-based epoch and number of positions already consumed from that epoch's shuffled sample order.
- completed_steps: optimizer updates completed so far; it must equal the trainer's step counter.

The split hashes and corpus hash use SHA-256 over length-prefixed document identifiers and exact UTF-8 text, ordered by document identifier. The split algorithm identifier is `fnv1a-seeded-splitmix64-group-key-sort-v2`; reviewed `KeepBoth` connected components are indivisible across train/validation/test, and ungrouped documents remain singleton groups. The data-loader contract is version 2. The batch-order identifier is `splitmix64-fisher-yates-v1`. A version-1 loader/split manifest cannot be used to resume a version-2 dataset.

## Binary formats

- SKM01105: version-5 training run manifest.
- SKT01101: model weights plus AdamW configuration, moments, and shared trainer step.
- SKR01105: combined container holding the training checkpoint and version-5 manifest.

The decoders reject unknown magic/version values, invalid UTF-8, invalid field values, malformed lengths, truncation, and trailing bytes. The combined checkpoint rejects a mismatch between manifest.completed_steps and DecoderTrainer::step(). Version 4 added tokenizer identity. Version 5 adds the curator-review fingerprint; version-4 containers are not silently parsed as version 5.

## Dataset and resume contract

For file-backed corpora, load_training_dataset(root, source_manifest, config) is the preferred construction API. It first requires matching corpus ID/license fields, computes the canonical CorpusSourceManifest::sha256 fingerprint, validates each file's path, size, exact bytes, checksum, and UTF-8 decoding, and then attaches the fingerprint to the dataset and run manifest. TrainingDataset::epoch_batcher and EpochBatcher::write_progress compare the source-manifest fingerprint and exact tokenizer ID/profile/SHA-256 alongside the corpus ID/license, corpus hash, all split hashes, split algorithm/seed, loader version, and sample count. EpochBatcher::write_progress also compares the supplied manifest's epoch, cursor, and completed_steps with its last persisted snapshot. It rejects stale/tampered state, cursor or epoch rollback, skipped epochs, and decreasing optimizer steps. The number of optimizer updates must increase by exactly the number of batches returned since the previous successful progress write; batches dropped by drop_last do not count.

For an in-memory corpus created with `TrainingDataset::build`, `source_manifest_sha256` is all-zero. This records that no external source manifest was provided; it must not be interpreted as provenance evidence. A plain `TrainingDataset::build` also has an all-zero `curation_review_sha256`; use `CuratedCorpus::apply_near_duplicate_review` and `CuratedCorpus::build_training_dataset` when similarity review is part of the corpus acceptance contract.

For a training loop, the caller should:
1. Obtain the curator-reviewed source manifest and call `load_reviewed_training_dataset` with its source root, matching corpus configuration, explicit similarity-audit settings, and the matching `NearDuplicateReview` artifact. This reloads and checksum-verifies source files, repeats the audit, applies the recorded decisions, and binds both the source manifest and review artifact hashes.
2. Obtain the next batch from the dataset-bound batcher.
3. Call DecoderTrainer::train_batch.
4. Only after the update succeeds, call EpochBatcher::write_progress with the trainer's current step.
5. Serialize model, trainer, and updated manifest together with encode_training_run_checkpoint.

A crash before the combined checkpoint is durably written leaves the previous checkpoint as the recovery point. A caller must not persist progress metadata ahead of the model/optimizer state it describes.

## Explicit limits

The source-manifest fingerprint binds the checkpoint to declared metadata; it does not authenticate the author of the manifest, validate a URL, certify copyright status, prove license scope, or establish personal-data consent. Those checks require a separate curator/reviewer process. The loader currently has hard limits of 2,048 documents, 16 MiB per file, and 32 MiB combined exact bytes. It reads from a caller-provided local directory; remote fetching and streaming ingestion are not implemented.

A manifest records declared metadata and hashes; it is not proof that the source is lawful or that a caller faithfully supplied the reviewed corpus.
