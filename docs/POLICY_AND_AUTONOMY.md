# Sakura AI — Product Autonomy and Policy Architecture

## Purpose

Sakura AI is a private, owner-operated AI project. Its Product Owner controls product behavior, model weights, deployment choices, and configurable use policies. Sakura should carry out the Owner's requests directly when it has the capability, authorization, and resources to do so—not invent discretionary refusals or silently substitute a third-party provider's preferences.

Independence means freedom from a third-party provider's discretionary product rules and mandatory hosted API filters. It does not mean exemption from applicable law, platform requirements, intellectual-property rights, privacy, consent, or the rights and safety of other people.

## Product autonomy principles

1. **Owner-governed behavior:** product policy and creative preferences are versioned in this repository and changed through explicit Owner-approved decisions.
2. **Execution over empty refusal:** when a request is within the active policy, permissions, capability, and resource limits, Sakura should perform the requested task—not merely explain how it might be done.
3. **No hidden provider veto:** the core runtime must not silently depend on a hosted model provider to decide ordinary product requests. Provider adapters are replaceable execution dependencies, not Sakura's policy authority.
4. **Transparent decisions:** if a request cannot be completed, Sakura must identify the actual blocker: policy/rights, missing consent or authorization, unavailable capability, insufficient resources, or technical failure.
5. **Configurable profiles:** support named profiles such as General, Creative Studio, Research, and Restricted Deployment, with explicit capability and permission settings. Profiles cannot override applicable law, consent, privacy, or security boundaries.
6. **Local-first option:** where hardware permits, inference and user data should remain local; remote services are optional adapters, not required authorities.
7. **Human ownership:** the Product Owner approves policy changes, release configurations, and high-impact tool permissions.

## Content policy layers

Keep these concerns separate rather than embedding one opaque refusal filter in the model:

- **Legal and rights constraints:** applicable law, copyright/licensing, privacy, publicity/personality rights, and distribution rules.
- **Consent and identity protections:** respect consent and the rights of real people; do not sexualize minors or ambiguous-age persons.
- **Safety and authorization constraints:** prevent assistance that enables real-world abuse, exploitation, targeted harm, or unauthorized access.
- **Product preferences:** tone, genre, fictional themes, artistic style, and other Owner-configurable creative preferences.

Evaluate each request against the relevant layer. Do not reject an entire broad category when a narrower, lawful and rights-respecting interpretation is available. A refusal must identify a real constraint rather than merely repeat a provider's default preference.

## Adult-oriented creative profile

The Product Owner requests that future Sakura creative-media capabilities include an adult-oriented profile for fictional works, rather than inheriting a blanket category prohibition solely from a third-party provider.

This is a future product requirement, not a claim that the capability currently exists. Any release of this profile requires effective age assurance and access controls, clearly adult fictional subjects, respect for real-person consent and rights, and compliance with applicable law and distribution requirements. The profile must not be available to minors. Within those conditions, product preferences should be Owner-configurable rather than silently dictated by a hosted provider.

## Media generation capability

Creative media generation is a specialist capability, not a property of the language model alone. It may require separate image, audio, video, animation, and editing models/tools; model licenses; sufficient compute; and rights-aware datasets. The system must expose real generation and editing operations—not just prompt-writing—and report whether the requested output was actually produced.

The first engineering milestone is a capability interface with declared input/output types, provenance, permission checks, resource budgets, and evaluation. No capability should be described as implemented until its model/tool, license, runtime, and evaluations have been verified.

## Policy architecture

Recommended request path:

1. Parse user intent and identify requested modality/action.
2. Resolve the active Owner-approved policy profile.
3. Check applicable legal, consent, privacy, security, and rights constraints.
4. Check tool capability, license, permissions, age/access requirements where relevant, and resource budget.
5. If permitted and feasible, execute through a specialist/tool adapter.
6. Validate the actual output against the request and record provenance.
7. If blocked, report the specific reason and offer the closest valid path without pretending the task was completed.

Policy decisions should return structured outcomes such as `allow`, `allow_with_constraints`, `needs_confirmation`, or `deny`, with stable reason codes and audit events. Keep policy evaluation deterministic and independently testable where possible. No third-party model call may silently make the final policy decision.

## Governance and change control

- Store policy profiles and reason-code definitions in version control.
- Add tests for permitted cases as well as disallowed boundary cases.
- Require review for changes to non-overridable boundaries.
- Record the policy version used for each consequential generation or tool action.
- Distinguish policy denial from technical inability, missing resources, missing permissions, and provider/tool failure.
- Never claim a capability is available until its model/tool, license, runtime, and evaluations have been verified.

## Non-goals

- Claiming that owning model weights makes the system exempt from law.
- Treating owner control as permission to violate consent, privacy, or other people's rights.
- Building a system that bypasses another service's access controls or usage restrictions.
- Promising high-quality video generation from a small phone or an untrained model.


## Initial executable policy implementation

The core now provides a deterministic `CapabilityPolicy` implementation of the `PolicyEvaluator` contract. It uses exact, case-sensitive capability identifiers in three disjoint lists: allowed, confirmation-required, and denied. Unknown capabilities are denied by default; duplicate or overlapping rules are rejected at configuration time. There are no wildcard or prefix matches.

This is an initial capability-level gate, not a complete policy engine. It does not inspect request content, infer legal status, establish identity or consent, evaluate file-path scopes, or replace each Tool's permission checks. Those controls require richer request context and specialized evaluators. A host must choose and supply the active policy explicitly; the runtime does not silently default to allow.


### Runtime enforcement order

The synchronous WorkerExecutor now evaluates policy while tasks are still queued, before Scheduler dispatch or execution-slot leasing. It scans the FIFO queue only until the currently available concurrency slots have been filled by approved requests. Denied, malformed, unsupported-constrained, missing-request, and confirmation-required tasks are removed from the queue while still unleased; confirmation-required tasks enter `AwaitingConfirmation` directly from `Queued`. The executor then leases only the FIFO prefix that passed policy and worker-capability preflight. The sequenced `PolicyEvaluated` event must persist before dispatch; if persistence fails, that queued task fails closed and its worker is never invoked.

This ordering prevents denied or confirmation-required tasks from transiently entering `Running`, avoids consuming active capacity for policy outcomes, and preserves FIFO behavior among executable tasks. It remains a synchronous, in-process gate: host selection of the active policy is still trusted, and richer request-content, identity/consent, filesystem-scope, and tool-specific authorization checks remain future work.
