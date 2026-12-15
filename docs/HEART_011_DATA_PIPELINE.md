# HEART-011 — Deterministic Byte Corpus Pipeline

## Model input contract

HEART-011 has exactly 256 output classes. Training input therefore uses UTF-8 bytes directly as token IDs 0–255. The BPE tokenizer's merged vocabulary is not used by this model; adding merged token IDs would require changing the model vocabulary, embeddings, output projection, and checkpoint compatibility.

## Corpus document input

TrainingDataset::build accepts caller-supplied CorpusDocument { document_id, text } values. The caller must obtain and review source content before passing it in. The builder rejects duplicate/invalid identifiers and documents shorter than two bytes. It preserves exact UTF-8 bytes; it does not trim, normalize, tokenize, or rewrite text.

The current builder is in-memory. It is not a file reader, archive parser, HTTP downloader, or streaming pipeline.

## Deterministic splits

Whole documents are assigned to exactly one of train, validation, or test. Split ordering uses stable ID hashing and sorting with a caller-provided seed. The versioned identifier fnv1a-seeded-splitmix64-key-sort-v1 is stored in the run manifest, together with the seed and split digests. Corpus and split digests are SHA-256 over length-prefixed document IDs and exact UTF-8 text, in canonical ID order.

For small document counts, each split receives at least one document; for ordinary corpus sizes the intended split proportions are approximately 80/10/10. This is document-level grouping, not random chunk-level splitting, so windows from one source document cannot leak across splits.

## Next-byte sample construction

For context length C, each sample contains at most C + 1 raw bytes. DecoderTrainer uses all but the last byte as input and the remaining bytes as next-byte targets, so the model's actual context never exceeds C.

Adjacent chunks overlap by one byte: the last byte of one sample is the first byte of the next. Consequently all consecutive within-document next-byte pairs are represented exactly once. No sample spans two documents.

## Deterministic mini-batch order and resume

EpochBatcher reconstructs an epoch-specific Fisher–Yates order using the manifest's shuffle seed and epoch. It records the cursor as the number of positions consumed from the shuffled list. drop_last behavior is part of the manifest contract; an incomplete tail is marked consumed when dropped.

The batcher is tied to a TrainingDataset and checks the manifest's corpus identity, license reference, corpus hash, all split hashes, split algorithm and seed, loader version, and sample count before returning any batch. This prevents a same-size but different corpus from being used with an old checkpoint.

After each successful optimizer update, the caller updates the manifest progress using write_progress. Model weights, AdamW moments, and that manifest must be written as one combined training checkpoint.

## Rights and ingestion boundary

The license field is a caller-supplied reference only. The code does not verify source terms, copyright status, personal-data obligations, consent, or model-training permissions. No real corpus is selected or downloaded by this module. File-backed/streaming import, source provenance evidence, dataset approval, and held-out evaluation are next tasks.
