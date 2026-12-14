# Model Package v1

This document defines the first versioned boundary for pairing a model checkpoint with the exact tokenizer artifact and model descriptor that interpret it.

## Manifest fields

`ModelPackageManifest` is serialized as JSON and rejects unknown fields.

| Field | Meaning |
|---|---|
| `schema_version` | Must be `1`. |
| `package_id`, `package_version` | Stable package identity and revision. |
| `model_id`, `model_version` | Must exactly match `ModelDescriptor`. |
| `architecture` | Human-readable architecture identifier. |
| `checkpoint_file` | Relative path to the checkpoint inside the package. |
| `checkpoint_format` | Model-specific binary format identifier. |
| `checkpoint_sha256` | SHA-256 of the exact checkpoint bytes. |
| `tokenizer_id`, `tokenizer_version` | Must match the active tokenizer descriptor. |
| `tokenizer_artifact_sha256` | SHA-256 of the exact tokenizer artifact bytes. |
| `vocabulary_size` | Must match both model and tokenizer vocabulary sizes. |
| `max_context_tokens` | Must match the model context limit; tokenizer limit cannot exceed it. |
| `stage` | Descriptive `research` or `evaluation` label; not an approval. |

## Verification order

The host resolves the relative checkpoint path and supplies the exact bytes to Core. Core then:

1. Rejects unsupported schema versions, blank required metadata, invalid lowercase SHA-256 values, and zero vocabulary/context limits.
2. Rejects absolute paths, empty path components, dot segments, parent traversal, and backslash separators.
3. Rejects empty checkpoint bytes and verifies the checkpoint SHA-256.
4. Verifies the active tokenizer runner's already-validated artifact digest.
5. Checks exact model ID/version/vocabulary/context compatibility.
6. Checks tokenizer ID/version/vocabulary compatibility and ensures its context limit fits the model.

Only after these checks should a model-specific adapter deserialize the checkpoint. Core does not open files or deserialize model-specific parameter tensors.

## HEART-011 checkpoint format

The current HEART-011 adapter uses the binary identifier `SKH01101`:

- 8-byte magic/version prefix.
- 4-byte unsigned context length in little-endian order.
- Parameter arrays as little-endian IEEE-754 f64 values in this fixed order:
  1. token embeddings
  2. positional embeddings
  3. query projection
  4. key projection
  5. value projection
  6. attention output projection
  7. feed-forward input weights
  8. feed-forward input bias
  9. feed-forward output weights
  10. feed-forward output bias
  11. vocabulary output weights
  12. vocabulary output bias

The loader checks the context range, exact expected byte length, and finiteness of every parameter. Truncated files, trailing bytes, unknown magic, invalid context, and NaN/Infinity parameters are rejected.

## Security and trust boundary

- SHA-256 establishes byte integrity relative to the manifest; it does not establish who created the checkpoint or whether it is safe, useful, or trained.
- The manifest stage is descriptive. It cannot grant production approval or bypass governance.
- The host is responsible for resolving `checkpoint_file` safely inside the package root and passing the resulting exact bytes. Core's path validation is defense in depth, not a filesystem sandbox.
- The current HEART-011 model is an untrained research prototype. Checkpoint round-trip tests prove persistence fidelity only, not language capability.
- Training provenance, signed approval, and formal promotion remain separate work and are required before any model can be treated as an accepted production brain.
