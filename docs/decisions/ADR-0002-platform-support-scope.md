# ADR-0002: Platform support scope for the Rust foundation

- **Status:** Accepted for the F2 milestone scope
- **Date:** 2026-12-12
- **Decision owner:** Product Owner
- **Context:** The current Rust CI workflow runs formatting, Clippy, and the complete workspace test suite on `ubuntu-latest`. No Windows CI runner or Windows-specific integration test has been configured. Source inspection alone is not sufficient evidence of Windows compatibility, particularly for process execution and filesystem behavior.
- **Decision:** F2's verified platform baseline is Linux on the GitHub Actions `ubuntu-latest` runner. Windows and macOS are **not yet validated support targets**. This is a scope statement about the current foundation milestone, not a decision to make the Sakura AI product Linux-only.
- **Consequences:**
  1. Documentation and release notes must not claim Windows/macOS compatibility based only on the current Linux CI.
  2. Core APIs should continue to avoid unnecessary platform-specific assumptions.
  3. Before declaring Windows support for a product release, add a Windows CI job that runs formatting, Clippy, and the full test suite, then add focused process-worker and filesystem integration coverage.
  4. Before declaring macOS support, add equivalent macOS CI and platform-focused coverage.
  5. Android remains a separate target requiring the planned on-device Rust/CPU compatibility gate; Linux CI does not validate Android.
- **Alternatives considered:**
  - Add Windows CI immediately: deferred until the process-worker and filesystem host boundaries are reviewed; adding a runner without platform-focused tests would provide incomplete evidence.
  - Declare the crate Linux-only: rejected because the product roadmap includes desktop/mobile targets and no technical decision has been made to prohibit other operating systems.
- **Verification evidence:** The current CI workflow uses `ubuntu-latest` only. This ADR records the verified scope; it does not assert that untested platforms fail to compile or run.
