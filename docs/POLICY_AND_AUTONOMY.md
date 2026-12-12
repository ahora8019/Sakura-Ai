# Sakura AI — Product Autonomy and Policy Architecture

## Purpose

Sakura AI is intended to be an independently owned AI system whose Product Owner controls its product behavior, model weights, deployment choices, and configurable use policies. Independence means freedom from a third-party provider's discretionary product rules and mandatory hosted API filters; it does not mean exemption from applicable law, platform requirements, intellectual-property rights, privacy, or the rights and safety of other people.

## Product autonomy principles

1. Owner-governed policy: product policy is versioned in this repository and changed through explicit owner-approved decisions.
2. No hidden provider veto: the core runtime must not silently depend on a hosted model provider to decide ordinary product requests.
3. Transparent decisions: when a request is limited, Sakura should identify the applicable project policy or legal/rights constraint at a useful level.
4. Configurable profiles: support named profiles (General, Creative Studio, Research, Restricted Deployment) with explicit capability and permission settings. Profiles cannot override hard legal, consent, or security boundaries.
5. Local-first option: where hardware permits, inference and user data should remain local; remote services are optional adapters, not required authorities.
6. Human ownership: the Product Owner approves policy changes, release configurations, and high-impact tool permissions.

## Content policy layers

Keep these concerns separate rather than embedding one opaque refusal filter in the model:

- Legal and rights constraints: applicable law, copyright/licensing, privacy, publicity/personality rights, and distribution rules.
- Consent and identity protections: do not create or facilitate sexualized depictions of real people without informed consent; do not sexualize minors or ambiguous-age persons.
- Safety constraints: prevent assistance that enables real-world abuse, exploitation, targeted harm, or unauthorized access.
- Product preferences: tone, genre, fictional themes, artistic style, and other owner-configurable creative preferences, subject to the layers above.

A request should be evaluated by the relevant layer. Do not reject an entire broad category when a narrower, lawful and rights-respecting interpretation is available. Equally, a configurable profile must not turn prohibited or non-consensual content into an allowed operation.

## Media generation capability

Creative media generation is a specialist capability, not a property of the language model alone. It may require separate image, audio, video, animation, and editing models/tools; model licenses; sufficient compute; and rights-aware datasets. The first engineering milestone is not unrestricted generation. It is a capability interface with declared input/output types, provenance, permission checks, and evaluation.

For any adult-oriented creative feature considered in a future release, the project must first define age-appropriate access controls, fictional-versus-real-person handling, consent rules, dataset provenance, local laws, and distribution restrictions. No such feature is approved or implemented by this document.

## Policy architecture

Recommended request path:

1. Parse user intent and identify requested modality/action.
2. Resolve active owner-approved policy profile.
3. Check legal, consent, privacy, security, and rights constraints.
4. Check tool capability, license, permissions, and resource budget.
5. If permitted, execute through a specialist/tool adapter and record provenance.
6. Validate outputs and report limitations or required approvals.

Policy decisions should return structured outcomes such as allow, allow_with_constraints, needs_confirmation, or deny, with stable reason codes and audit events. Keep policy evaluation deterministic and independently testable where possible.

## Governance and change control

- Store policy profiles and reason-code definitions in version control.
- Add tests for both permitted and disallowed boundary cases.
- Require review for changes to hard boundaries.
- Record the policy version used for each consequential generation or tool action.
- Never claim a capability is available until its model/tool, license, runtime, and evaluations have been verified.

## Non-goals

- Claiming that owning model weights makes the system exempt from law.
- Treating uncensored as a substitute for clear product requirements.
- Building a system that bypasses another service's access controls or usage restrictions.
- Promising high-quality video generation from a small phone or an untrained model.
