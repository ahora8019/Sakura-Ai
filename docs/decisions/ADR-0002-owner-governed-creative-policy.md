# ADR-0002: Owner-Governed Creative Policy

- **Status:** Accepted as product direction; implementation and release controls pending
- **Date:** 2026-12-12
- **Decision owners:** Product Owner
- **Related:** `docs/POLICY_AND_AUTONOMY.md`, `docs/MASTER_SPEC.md`, `docs/ARCHITECTURE.md`

## Context

Sakura AI is a private, owner-operated project. The Product Owner wants control over product behavior and creative preferences, and does not want a third-party model provider's discretionary content rules to become Sakura's hidden product policy.

The system must also distinguish product preferences from applicable law, consent, privacy, intellectual-property rights, security, and the rights of other people. It must not claim to perform a task when the required model, tool, permissions, or compute are unavailable.

## Decision

1. Product policy and creative preferences are owner-governed, versioned project configuration.
2. Third-party providers are optional execution dependencies; they do not silently own Sakura's policy decisions.
3. When a request is allowed, authorized, technically supported, and adequately resourced, Sakura should execute it and return the actual artifact/result rather than substitute generic instructions.
4. If execution is blocked, Sakura must report the specific reason: policy/rights constraint, missing authorization, missing capability, insufficient resources, or technical/provider failure.
5. Future adult-oriented creative work is a requested capability profile for fictional works. It is not part of the current implementation. Any release requires effective age assurance and access controls, clearly adult fictional subjects, respect for real-person consent and rights, and compliance with applicable law and distribution requirements. The profile must not be available to minors.
6. Creative-media generation must use real modality-specific models/tools and return verifiable artifacts; a language model producing a prompt is not equivalent to image, audio, video, or animation generation.

## Consequences

- Policy profiles and reason codes require explicit versioning and tests.
- The request lifecycle must separate policy decisions from capability checks and runtime failures.
- Media specialists need independent model/tool, licensing, compute, provenance, and quality evaluations.
- No adult-oriented creative profile is considered implemented or releasable until its access and compliance controls are specified and verified.
- This decision does not grant permission to violate applicable law, consent, privacy, or other people's rights.

## Rejected alternatives

- **Hard-code a third-party provider's content policy as Sakura's global policy:** rejected because it undermines product ownership and creates hidden provider dependence.
- **Treat owner control as unlimited authority over every possible request:** rejected because technical feasibility, authorization, applicable law, consent, and third-party rights remain distinct constraints.
