# HEART-009 — Tokenizer / Model Vocabulary Handshake

**Status:** Contract specification only. No tokenizer-to-model adapter is implemented in this milestone.

## Identity and compatibility

A model checkpoint is compatible with a tokenizer only when all of the following match:

1. Tokenizer format version.
2. Vocabulary size.
3. SHA-256 digest of the exact serialized tokenizer bytes returned by BpeTokenizer::to_bytes().
4. Text preprocessing profile identifier.

The digest must be computed over the exact bytes, not over a reserialized or normalized text representation. A tokenizer retrained with a different corpus, merge order, or configuration is a different vocabulary even if its final vocabulary size is identical.

## HEART-009 tokenizer identity

- Format version: 1.
- Base token IDs: 0 through 255, each representing exactly one byte value.
- Merge token IDs: 256 through vocab_size - 1, assigned in merge-creation order.
- Vocabulary size: 256 + merge_count.
- Text profile: raw UTF-8 bytes; no Unicode normalization.
- Persian ZWNJ/ZWJ, combining marks, Arabic/Persian Yeh and Kaf distinctions, punctuation, and line endings are preserved.
- There are no special tokens in HEART-009. In particular, token ID 0 is the NUL byte, not padding; no BOS/EOS/PAD/UNK IDs may be assumed.

## Required model-package metadata

A future model package must carry:

- model ID and model version;
- tokenizer format version;
- tokenizer vocabulary size;
- tokenizer SHA-256 digest;
- preprocessing profile ID;
- model maximum context length, measured in token IDs;
- special-token table version and entries, if a later tokenizer milestone introduces special tokens.

The model package should include the tokenizer artifact itself or an immutable artifact reference. The digest must be checked before loading model weights for inference.

## Inference boundary

1. Load and validate the tokenizer artifact.
2. Compute its SHA-256 digest and compare it with the checkpoint metadata.
3. Compare tokenizer vocabulary size with ModelDescriptor.vocabulary_size.
4. Encode input to token IDs.
5. Reject contexts longer than ModelDescriptor.max_context_tokens.
6. Ensure every token ID is less than vocabulary_size.
7. Run next-token inference and require exactly vocabulary_size finite logits.
8. Decode generated token IDs with the same tokenizer artifact; invalid UTF-8 must remain a typed decoding failure.

ModelRunner already enforces steps 5–7 at the Core boundary. Tokenizer digest and format checks belong in a future model-package loader/adapter; do not couple the standalone HEART-009 crate to sakura-core.

## Training invariants

- The tokenizer must be frozen before training a model's token embeddings.
- Changing tokenizer bytes or preprocessing profile requires retraining or an explicit, validated embedding remap.
- Training and inference must use the same tokenizer artifact digest.
- The model's output-logit width must equal the tokenizer vocabulary size.
- Context length is counted in tokens, not UTF-8 bytes.
- The tokenizer's 1 MiB encode byte cap is an input-resource guard, not a model context-length definition.

## Acceptance tests for a future adapter

- Reject equal-sized but different tokenizer artifacts (digest mismatch).
- Reject format-version mismatch.
- Reject vocabulary-size mismatch.
- Reject preprocessing-profile mismatch.
- Reject token IDs outside the declared vocabulary.
- Reject context length above the model's declared token limit.
- Accept a matching tokenizer/checkpoint pair and preserve exact Persian/English round-trip.
- Verify that byte ID 0 is treated as data, not as padding or BOS.
