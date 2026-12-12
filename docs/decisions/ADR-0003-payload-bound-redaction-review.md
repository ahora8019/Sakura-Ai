# ADR-0003: Payload-bound redaction review before trajectory publication

- **Status:** Accepted for the L0 implementation sequence; host persistence remains in progress
- **Date:** 2026-12-12
- **Context:** The eligibility lifecycle's `mark_redacted()` is a state transition, not proof that content was transformed or reviewed. The trusted publication service previously verified general governance approvals and recomputed a payload digest, but did not compare that digest to a reviewer-approved redaction artifact. A caller could therefore claim that arbitrary input/target strings were already redacted.
- **Decision:** Trusted publication must resolve a separate immutable redaction-review receipt from a host-controlled authority interface. The receipt binds:
  - exact trajectory, task, source, and isolation-group identities;
  - reviewer identity and opaque receipt reference;
  - redaction policy identifier and policy version;
  - SHA-256 of the exact post-redaction input/target payload;
  - an explicit approved/denied decision.
- **Verification:** The Core publication service independently recomputes the payload digest and checks every identity/scope field before writing the provenance registry. Missing, denied, unavailable, or mismatched receipts fail closed. No raw content is persisted in the receipt.
- **Trust boundary:** Core defines the typed resolver contract, but the host owns the actual redaction engine, review UI/process, reviewer identity, durable receipt storage, HMAC proof, key lifecycle, and revocation. A resolver implementation is trusted infrastructure; this interface alone is not cryptographic proof.
- **No false claims:** This ADR does not implement a PII detector or guarantee automatic removal of every sensitive datum. A policy ID/version identifies the host's reviewed transformation procedure. The human/evaluator decision must approve the exact resulting payload digest.
- **Migration:** Durable receipt storage must be append-only and versioned. Existing v2 authority records without a payload-bound receipt must not be grandfathered into trusted publication; they fail closed for publication until reviewed under the new contract.
- **Remaining L0 work:** Implement authenticated durable receipt recording/resolution/revocation; close the direct `TrainingExample::from_published` builder path so dataset construction cannot bypass the trusted publication boundary; add end-to-end unknown/revoked/mismatched receipt regressions. Production ingestion stays disabled until host identity/key management and independent security review are complete.
