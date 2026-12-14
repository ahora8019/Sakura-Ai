# HEART-009 — Reversible Persian/English Tokenizer

**Status:** Initial pure-Rust tokenizer implementation and hybrid encoder are CI-green. Training, encode, and decode size limits are implemented; broader robustness review remains open. This is not a trained natural-language model.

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
- Rank-ordered left-to-right encoding and exact UTF-8 decoding.
- Hybrid encoder: in-place rank scans for small vocabularies; a rank/position priority queue for larger vocabularies, with a precomputed pair-rank lookup.
- Versioned binary serialization with bounds and reference validation.
- Per-token and aggregate vocabulary byte limits.
- Training corpus cap of 1 MiB, encode input cap of 1 MiB, and decoded output cap of 4 MiB, with typed errors.
- Pair-count map allocation is reused across merge rounds to avoid repeated allocation churn during training.
- Typed errors for invalid configuration, malformed models, unknown IDs, invalid UTF-8, and size limits.
- Loader regression coverage for per-token and aggregate vocabulary byte caps, excessive merge counts, invalid base vocabulary size, and trailing serialized bytes.

**Latest verified CI:** Dedicated GitHub Actions run #48 (run ID `49246964418`, commit `7cabe67b929eff170f7e2ae69e7ef2e33904e8a4`) passed rustfmt, Clippy with warnings denied, all 17 integration tests, and the release benchmark. Root Rust CI run #891 (run ID `49246964492`) passed formatting, Clippy, and the full repository test suite. The 17-test suite includes adversarial serialized-artifact limits and a larger deterministic-training regression.

**Latest release benchmark on GitHub runner (diagnostic, not mobile performance):** the 320-token mixed-script fixture measured 25.071 MiB/s encode and 362.209 MiB/s decode. The 775-token synthetic fixture measured 8.689 MiB/s with the priority encoder versus 2.482 MiB/s with the rank-scan reference (3.501x speedup). Training that synthetic fixture took 33.794 ms. The scaling benchmark added after this run is pending CI and is not yet verified. Values vary with runner load.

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
11. Serialized artifacts cannot exceed per-token or aggregate token-byte budgets, even when each merge reference is otherwise valid.
12. Oversized merge counts, invalid base sizes, and trailing bytes are rejected.
13. Repeated training with a larger merge budget produces byte-identical serialized output.

## Acceptance gates

- All focused unit tests and full crate tests pass in GitHub Actions: rustfmt, Clippy with warnings denied, and cargo test --all-targets.
- The tokenizer round-trip property passes on a deterministic multilingual fixture corpus.
- The serialized model reloads to identical token IDs for every fixture.
- No changes to HEART-008, the root runtime, authority_store, publication, dataset_quality, or dataset_import.
- No final-test access, model promotion, or claims of natural-language understanding.

## Model vocabulary handshake

The compatibility contract is specified in [VOCABULARY_HANDSHAKE.md](VOCABULARY_HANDSHAKE.md). A future model package must bind to the exact tokenizer artifact using its SHA-256 digest, format version, vocabulary size, and preprocessing profile. No adapter is implemented yet; HEART-009 remains independent of sakura-core.

## Next implementation sequence

1. Expand malformed-model validation and Unicode property coverage.
2. Measure BPE training scaling at fixed vocabulary budgets, then profile and improve training complexity and memory behavior on larger corpora.
3. Implement a separate model-package loader that validates the tokenizer fingerprint before inference.
4. Only after tokenizer acceptance, define a separate corpus-quality and next-token language-model experiment.
