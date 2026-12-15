# HEART-011 — Deterministic Byte Corpus Pipeline

## Model input contract

HEART-011 has exactly 256 output classes. Training input uses UTF-8 bytes directly as token IDs 0–255. Every version-5 run manifest pins tokenizer ID `heart009.byte-only.v1`, preprocessing profile `utf8-byte-bpe-v1`, and SHA-256 `c6b6937129e72e5cca1469357744139c91dd96205a0d922fd810dd3c1d7fa99c`; resume rejects a different tokenizer identity. The BPE tokenizer's merged vocabulary is not used by this model; adding merged token IDs would require changing the model vocabulary, embeddings, output projection, and checkpoint compatibility.

## HEART-009 byte-artifact handshake

The pinned artifact is `artifacts/tokenizers/heart009-byte-only-v1.json`:

- Artifact ID: `heart009.byte-only.v1`; format version 1.
- SHA-256 of the exact serialized bytes: `c6b6937129e72e5cca1469357744139c91dd96205a0d922fd810dd3c1d7fa99c`.
- Vocabulary size 256, zero merge rules, and no special tokens.
- IDs 0–255 map directly to byte values under the `utf8-byte-bpe-v1` profile. ID 0 is NUL data, not padding or BOS.

The HEART-011 tokenizer-compatibility suite loads this canonical artifact through the HEART-009 tokenizer implementation, verifies its serialized digest and metadata, and checks that Persian, English, emoji, combining marks, and NUL encode to the exact original UTF-8 bytes and round-trip. It also trains a small merged BPE vocabulary and verifies that an emitted merge ID (256 or higher) is rejected by HEART-011's 256-logit input contract.

A future model using BPE merges or special tokens must change its vocabulary/embedding/output contract and checkpoint identity, then retrain or perform an explicitly validated embedding remap. The current HEART-011 remains byte-only.


## File-backed corpus source manifest

A caller-authored CorpusSourceManifest lists the corpus ID/license and, for every document, a unique document ID, relative path, source URI, per-document license reference, and SHA-256 of the exact file bytes.

CorpusSourceManifest::sha256 computes a canonical fingerprint over the corpus ID/license and the sorted source records. The fingerprint includes each document ID, relative path, source URI, per-document license reference, and expected file digest. Input record order does not affect the result. The fingerprint is stored in the version-5 training run manifest and checked whenever a dataset-bound batcher is restored.

This fingerprint binds a checkpoint to the declared source manifest. It does not verify the truth of a source URI or the legal adequacy of a license reference. Curator review and provenance approval remain external.

## Bounded local file ingestion

load_corpus_documents(root, manifest) accepts a caller-provided local directory and checks:
- at most 2,048 source records;
- each file is at most 16 MiB;
- all files together are at most 32 MiB;
- paths are relative, contain no parent traversal, and remain under the canonical source root;
- symlinks and non-regular files are rejected;
- exact file bytes match their declared SHA-256 before UTF-8 decoding.

The preflight pass checks every path and declared size without retaining open file descriptors. The content pass rechecks each path and opens only one file at a time; each read is capped at one byte beyond the per-file limit to handle file growth between metadata checks. Documents are returned in stable document-ID order. This is bounded local ingestion, not a streaming importer or remote downloader.

## In-memory data path

TrainingDataset::build accepts caller-supplied CorpusDocument { document_id, text } values. Its source-manifest digest is all-zero, explicitly indicating that no external source manifest was attached.

For file-backed data, prefer load_training_dataset(root, source_manifest, config). This single entry point requires the config's corpus ID and license to match the source manifest, computes the canonical source-manifest fingerprint, verifies and loads the files, then attaches the fingerprint to the TrainingDataset and run checkpoint. The run manifest also embeds the fixed tokenizer ID/profile/SHA-256 above, and dataset-bound resume checks all three fields. The lower-level TrainingDataset::build_with_source_manifest_sha256 remains available when a caller has already loaded and independently verified the source documents.

The builder rejects duplicate/invalid document identifiers, exact duplicate UTF-8 document contents (even under different IDs), and documents shorter than two bytes. Exact duplicate rejection prevents identical files from being assigned to separate train/validation/test splits. The separate opt-in curator audit detects bounded lexical near-duplicates and copied passages; semantic paraphrases and translations remain outside its scope. The builder preserves exact UTF-8 bytes; it does not trim, normalize, tokenize, or rewrite text.

## Deterministic splits

Whole documents are assigned to exactly one of train, validation, or test. Split ordering uses stable ID hashing and sorting with a caller-provided seed. The identifier fnv1a-seeded-splitmix64-key-sort-v1 and seed are stored in the run manifest, together with split digests. Corpus and split digests are SHA-256 over length-prefixed document IDs and exact UTF-8 text, in canonical ID order.

Splitting is document-level, not random chunk-level, so windows from one source document cannot leak across splits. For reviewed corpora, documents connected by one or more `KeepBoth` decisions are treated as an indivisible connected component and stay together in the same split; this prevents a curator-approved near-duplicate from appearing in train and held-out evaluation simultaneously. Quarantined documents are removed before grouping and splitting. Singleton documents remain individual groups. The group ordering uses `fnv1a-seeded-splitmix64-group-key-sort-v2`, and the run manifest records data-loader version 2. At least three independent groups are required to populate train, validation, and test; small or heavily grouped corpora may be rejected rather than leaking a group across splits. For ordinary ungrouped corpora, group-level ordering is equivalent to the previous document-ID ordering.

## Next-byte sample construction

For context length C, each sample contains at most C + 1 raw bytes. DecoderTrainer uses all but the last byte as input and the remaining bytes as next-byte targets, so the model's actual context never exceeds C.

Adjacent chunks overlap by one byte: the last byte of one sample is the first byte of the next. Consequently all consecutive within-document next-byte pairs are represented exactly once. No sample spans two documents.

## Deterministic mini-batch order and resume

EpochBatcher reconstructs an epoch-specific Fisher–Yates order using the manifest's shuffle seed and epoch. It records the cursor as the number of positions consumed from the shuffled list. drop_last behavior is part of the manifest contract; an incomplete tail is marked consumed when dropped.

The batcher is tied to a TrainingDataset and checks the source-manifest fingerprint, corpus identity/license, corpus hash, all split hashes, split algorithm/seed, loader version, and sample count before returning any batch. This prevents a checkpoint from silently resuming against the same-sized but differently sourced dataset.

After each successful optimizer update, the caller updates the manifest progress using write_progress. The batcher counts batches returned to the caller and requires completed_steps to increase by exactly that count before it persists the new cursor. It also rejects a stale or mutated manifest, cursor/epoch rollback, skipped epoch transitions, and decreasing optimizer steps. A tail discarded by drop_last advances the epoch but does not require an optimizer update. Model weights, AdamW moments, and that manifest must be written as one combined training checkpoint.

## Rights and ingestion boundary

The loader records and fingerprints curator-supplied source/license assertions, but it does not independently verify source terms, copyright status, personal-data obligations, consent, or model-training permissions. No real corpus has been selected or downloaded by this module. The smoke example uses synthetic text only. Evaluation on a rights-cleared real corpus, reviewer evidence, held-out metrics, and streaming ingestion remain open tasks.


## Curator near-duplicate and overlap audit

Before assigning source documents to train/validation/test, callers can run
`data::audit_near_duplicate_documents`. It is an opt-in review report and does
not mutate documents, alter their exact UTF-8 bytes, or automatically reject a
dataset.

The deterministic audit:
- tokenizes Unicode letters and numbers, lowercases them, ignores common
  combining-mark ranges, and maps common Arabic letter variants to Persian
  forms (`ي/ى → ی`, `ك → ک`, Arabic alef variants to `ا`, and `ة → ه`);
- treats punctuation, whitespace, and zero-width non-joiners as word boundaries;
- builds SHA-256 word-shingle fingerprints (five words by default);
- reports a pair when at least two informative shingles are shared and either
  Jaccard similarity or smaller-document coverage reaches the configured
  parts-per-million threshold (800,000 by default);
- ignores shingles appearing in more than 64 documents to reduce matches caused
  by corpus-wide boilerplate; and
- sorts documents and result pairs by stable document ID so input ordering does
  not change the report.

The audit is bounded to 2,048 documents, 32 MiB total source text, 8,192
distinct shingles per document, 250,000 distinct shingles across the corpus,
and 2,000,000 document-pair updates. It returns a typed budget error rather
than consuming unbounded memory or unbounded pair-comparison work.
The reported similarities are calculated over informative shingles after
high-frequency shingles are excluded. The report includes the number of
ignored common shingles so this exclusion is visible to the curator.

This is lexical overlap detection, not semantic paraphrase detection, a legal
license check, or proof of dataset rights. It can miss translations, paraphrases,
reordered passages, and overlaps that do not retain enough contiguous word
shingles. It can also surface legitimate quotations or boilerplate that still
require human judgment. Exact duplicate text remains rejected by the dataset
builder; the audit can report exact copies when it is run before dataset
construction. Curators must review candidates and record accepted/quarantined
decisions outside this helper before training.


## Explicit curator review and reviewed file-backed loading

The optional `data::audit_near_duplicate_documents` report is deterministic and includes:
- a digest of the exact source document IDs and UTF-8 bytes;
- the audit configuration and stable candidate pairs;
- Jaccard similarity and smaller-document coverage; and
- a digest over the source digest, configuration, counters, and ordered candidate results.

A `NearDuplicateReview` records a reviewer ID, review-record ID, exact audit digest, and one explicit decision per candidate pair. A decision either keeps both documents or quarantines one of the two named documents. The binary review record has a version marker, bounded field lengths/count, canonical pair order, and a SHA-256 integrity checksum. Decoding rejects malformed UTF-8, unknown decisions, truncation, checksum mismatch, and trailing data.

`CuratedCorpus::apply_near_duplicate_review` reruns the audit over the current source documents, requires the report and audit digest to match exactly, and rejects missing, duplicate, or unrelated candidate decisions. Quarantine decisions are applied before document-level train/validation/test splitting. A document explicitly kept in one candidate pair cannot be quarantined in another; contradictory cross-pair decisions are rejected. The curated source, curated result, audit, and review each have independently tracked digests. Mutating the curated documents after review is rejected before dataset construction.

For file-backed corpora, `corpus_io::load_reviewed_training_dataset` is the explicit reviewed path. It verifies source-manifest identity and exact file checksums, loads the current files, reruns the requested audit, applies the curator decisions, and only then builds the training dataset. The version-5 run manifest stores both `source_manifest_sha256` and `curation_review_sha256`; the former identifies all declared original source files, while the latter identifies the review artifact. The corpus digest and split digests describe the post-curation dataset actually used for training. Resume compares the curation digest along with the source and split identities.

The review record's reviewer ID is an attribution field, not a cryptographic identity or signature. This HEART-011 experiment does not authenticate that reviewer. The source URI and license references are also caller assertions, not legal verification. Quarantining a document is an explicit recorded curation choice, not a judgment that the document is unlawful. Human review remains mandatory; no source is automatically removed by the lexical audit itself.


## Recorded curator decisions and reviewed training input

The lexical audit is followed by a separate, explicit decision artifact:

- `NearDuplicateReview` records the exact audit fingerprint, a declared reviewer ID, a review record ID, and one decision for every candidate pair.
- Each pair is resolved as `KeepBoth` or `QuarantineDocument` for exactly one member of that pair. The record is deterministically serialized as `SKV01101`, checksummed with SHA-256, and rejects malformed fields, duplicate/out-of-order pairs, truncation, checksum mismatch, and trailing data.
- `CuratedCorpus::apply_near_duplicate_review` recomputes the audit over the exact source documents and settings. It rejects stale reports, review/audit mismatches, missing or duplicate decisions, and quarantine targets outside the candidate pair. Quarantine is applied before train/validation/test splitting; source documents are not rewritten.
- The resulting curated document-set digest is checked again by `build_training_dataset`, so changing or removing a document after review invalidates the curated object before dataset construction.

For real file-backed training, use `corpus_io::load_reviewed_training_dataset`. It validates source-manifest identity, reloads the files with the existing path/size/UTF-8/SHA-256 checks, recomputes the similarity audit, applies the matching decision artifact, and only then creates the dataset. The version-5 `SKM01105`/`SKR01105` run manifest/checkpoint stores the source-manifest hash and curation-review hash independently; resume checks both.

The `reviewer_id` and `record_id` fields are curator-declared metadata. This code does not authenticate the reviewer, provide a digital signature, validate legal rights, or independently verify the license and source URI. Those remain external governance responsibilities. An in-memory dataset without a review record keeps an all-zero curation-review digest and must not be represented as curator-reviewed.


## Held-out evaluation metrics

The synthetic end-to-end fixture reports validation loss before training, validation loss after the training epoch, and test loss after training. Each report includes the number of predicted target bytes, mean natural-log cross-entropy per byte, bits per byte (loss divided by ln(2)), and byte perplexity (exp(loss)). The test split is evaluated only after the training epoch and is not used for updates.

These metrics make the unit and denominator explicit. Byte perplexity is not word perplexity, and byte-level scores should only be compared across runs with the same byte vocabulary, preprocessing, split policy, and evaluation implementation. Synthetic-fixture values verify instrumentation and execution only; they do not establish natural-language quality. A rights-cleared reviewed corpus and independently checked held-out evaluation remain required.
