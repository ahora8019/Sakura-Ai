# HEART-009 — Reversible Persian/English Tokenizer

**Status:** Initial pure-Rust tokenizer implementation and hybrid encoder are CI-green. Corpus/decode size caps and broader robustness review remain open. This is not a trained natural-language model.

## Goal

Provide a deterministic, resource-bounded tokenizer boundary for Persian and English text that can later feed Sakura's backend-neutral next-token inference API. The tokenizer must preserve source text exactly. It is a preprocessing component, not evidence that the current GRU understands natural language.

## Algorithm

Use byte-level Byte Pair Encoding (BPE):

- Initial alphabet is all 256 possible byte values; every UTF-8 byte is representable without an unknown-token fallback.
- Train merges from UTF-8 byte sequences in a supplied corpus.
- At each training step, select the most frequent adjacent pair with count >= configured minimum; ties are broken lexicographically by the pair's byte-token IDs.
- Append one merge token per selected pair. Token IDs are stable: byte IDs are 0..255 and merge IDs are assigned in merge-creation order.
- Encoding repeatedly applies the available merge with the lowest creation rank; equal candidate positions are resolved left-to-right.
- Decoding concatenates the byte sequences represented by token IDs and validates the final UTF-8 string.

## Unicode and Persian policy

- No Unicode normalization is performed by the tokenizer.
- Preserve ZWNJ (U+200C), ZWJ, combining marks, Arabic/Persian Yeh and Kaf code points, punctuation, emoji, whitespace, and line endings exactly as received.
- Do not silently convert Arabic Yeh/Kaf to Persian variants. Any normalization must be a separate, explicit, versioned preprocessing layer outside this tokenizer.
- Because input is Rust &str, encode accepts valid UTF-8 only; decode returns a typed error if token IDs are unknown or reconstructed bytes are invalid UTF-8.

## Determinism and persistence

- Training is deterministic for the same corpus bytes, configuration, and corpus ordering.
- Corpus order must not affect pair counts; frequency ties use the fixed lexicographic rule.
- The model format is versioned and deterministic, with an explicit format version, base alphabet size, merge count, and ordered merge pairs.
- Loading validates format version, token ID bounds, merge references, duplicate/invalid merges, and configured vocabulary limits before accepting a model.
- Round-trip invariant: decode(encode(text)) == text for every accepted input string, including Persian mixed with English and all Unicode edge cases.

## Initial Rust API

The first implementation should expose a small pure-Rust API with no external dependencies:

- BpeConfig: maximum vocabulary size and minimum pair frequency.
- BpeTokenizer::train(corpus: &[&str], config: BpeConfig).
- BpeTokenizer::encode(&self, text: &str) -> Result<Vec<u32>, TokenizerError>.
- BpeTokenizer::decode(&self, ids: &[u32]) -> Result<String, TokenizerError>.
- BpeTokenizer::to_bytes() and BpeTokenizer::from_bytes(...) for deterministic, validated persistence.
- vocab_size() and a stable format-version accessor.

Do not add stochastic dropout, normalization, special-token semantics, truncation, padding, sampling, or model training in this milestone.

## Current implementation and verification

Implemented in `src/lib.rs` with no external dependencies:

- Fixed 256-byte fallback vocabulary and deterministic BPE merge training.
- Frequency-first merge selection with lexicographic token-ID tie-breaking.
- Rank-ordered left-to-right encoding and exact UTF-8 decoding.\n- Hybrid encoder: in-place rank scans for small vocabularies; a rank/position priority queue for larger vocabularies, with a precomputed pair-rank lookup.
- Versioned binary serialization with bounds and reference validation.
- Per-token and aggregate vocabulary byte limits.
- Typed errors for invalid configuration, malformed models, unknown IDs, invalid UTF-8, and size limits.

**Verified:** Dedicated GitHub Actions run #11 (commit `a7e619057eae51b4c539527fa0354627460b6c2f`) passed rustfmt, Clippy with warnings denied, and all 10 integration tests. Root Rust CI for that same code state also passed formatting, Clippy, and the full repository test suite.

**Benchmark:** `examples/tokenizer_bench.rs` reports train/encode/decode time and throughput on a fixed Persian/English mixed-script fixture. Its CI execution is pending; results are diagnostic and are not mobile-device performance claims.

## Required tests (TDD)

1. Byte fallback covers every byte value and no input produces an unknown token.
2. Exact round-trip for Persian, English, mixed scripts, ZWNJ, ZWJ, Arabic/Persian Yeh and Kaf, combining marks, emoji, punctuation, tabs, CRLF, and empty text.
3. Training is deterministic across repeated runs and corpus-order permutations.
4. Pair-frequency ties follow the documented deterministic tie-break.
5. Vocabulary size never exceeds the configured maximum and remains >= 256.
6. Invalid configurations are rejected (maximum vocabulary < 256; invalid frequency threshold).
7. Serialization is byte-for-byte deterministic and round-trips the tokenizer.
8. Corrupt, truncated, unsupported-version, duplicate, and out-of-range model data are rejected.
9. Unknown token IDs and invalid reconstructed UTF-8 are reported as typed errors.
10. Adversarially long input does not overflow indices or panic.

## Acceptance gates

- All focused unit tests and full crate tests pass in GitHub Actions: rustfmt, Clippy with warnings denied, and cargo test --all-targets.
- The tokenizer round-trip property passes on a deterministic multilingual fixture corpus.
- The serialized model reloads to identical token IDs for every fixture.
- No changes to HEART-008, the root runtime, authority_store, publication, dataset_quality, or dataset_import.
- No final-test access, model promotion, or claims of natural-language understanding.

## Next implementation sequence

1. Add the isolated experiments/heart-009 crate and write tests first (RED).
2. Implement byte fallback and exact encode/decode (GREEN).
3. Add deterministic BPE training and tie-break tests.
4. Add validated deterministic serialization.
5. Add a dedicated CI workflow and inspect the resulting run before marking HEART-009 verified.
6. Only after tokenizer acceptance, define a separate corpus-quality and next-token language-model experiment.
