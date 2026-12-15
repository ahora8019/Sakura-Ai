# Sakura AI — Master Specification

- **Version:** 0.1.0
- **Status:** Draft; foundational decisions recorded, research decisions open
- **Owner:** Product Owner (ahora8019)
- **Primary implementation language:** Rust
- **Primary platform:** Linux
- **Secondary platform:** Windows

## 1. Product vision

Sakura AI is an independently developed, modular AI system. Its long-term objective is to own and train its core model weights from random initialization. Third-party models may be used for research, comparison, evaluation design, or temporary development assistance, but they are not the final model's inherited brain or weights.

Sakura is intended to become a tool-using specialist system that understands goals, plans work, operates authorized tools, inspects results, learns from curated data and feedback, and reports evidence of completion.

Sakura is a private, owner-operated project. Its design goal is to execute the Product Owner's requests directly whenever the request is within the configured product policy, authorization, technical capability, and available resources. It should not invent refusals or silently inherit a third-party provider's discretionary product rules. This is a long-term research and engineering objective, not a claim that current hardware can train a frontier-scale model.

## 2. Product scope and specialist domains

Specialists are separate capability packages coordinated by Sakura Core. A specialist may contain domain knowledge, workflows, evaluation sets, tool adapters, and policies. It is not automatically a separate neural model.

### 2.1 Software engineering
- Requirements analysis and system design
- Code generation, modification, and explanation
- Debugging, testing, code review, and refactoring
- Repository and development-workflow operations

### 2.2 Project management
- Project planning, decomposition, estimation, and dependency tracking
- Milestones, progress reporting, risk and issue management
- Evidence-based status reporting and handoffs

### 2.3 Cybersecurity
- Defensive security, secure configuration, threat modeling
- Network and application security fundamentals
- Authorized penetration testing in explicitly scoped environments
- Malware analysis in isolated, controlled labs
- Safety boundaries: no unauthorized access, persistence, credential theft, or harmful deployment

### 2.4 Digital art
- Digital illustration, concept art, character and environment design
- Graphic design, iconography, pixel art, and texture creation
- Visual critique and iterative refinement

### 2.5 Animation and 3D production
- 2D and 3D animation principles and production workflows
- Blender modeling, materials, rigging, lighting, simulation, and rendering
- Storyboarding and motion design

### 2.6 Media production
- Video editing, audio workflows, color grading, compositing, and visual effects
- Timeline-aware editing through application adapters

### 2.7 Game intelligence
- Visual/game-state perception and rule understanding
- Planning, strategy, and action selection
- Input/tool integration for permitted games and test environments
- Respect game rules, platform terms, and anti-cheat boundaries

These domains are intended capabilities. Each requires its own feasibility study, tools, datasets, and measurable acceptance tests.

## 3. System principles

1. **Rust-first:** core runtime, orchestration, resource management, and production modules are implemented in Rust where practical.
2. **Independent model:** the target core model is trained from random initialization with project-owned weights.
3. **Modular specialists:** specialist domains remain separable and independently testable.
4. **Evidence over claims:** a capability is not considered implemented until it passes documented evaluations.
5. **Hardware-aware operation:** support CPU-only operation and optional GPU acceleration; scale with available resources.
6. **Owner-directed execution:** fulfill requests when permitted, authorized, technically possible, and adequately resourced; report real blockers accurately.
7. **Reproducibility:** datasets, training configurations, checkpoints, and evaluations are versioned or tracked with provenance.
8. **Human authority:** the Product Owner controls scope, configurable product preferences, releases, and high-impact permissions.

## 4. High-level architecture

- **Sakura Core:** request lifecycle, policy, routing, and coordination.
- **Neural Engine:** model execution interfaces and backend abstraction.
- **Tokenizer:** tokenization, vocabulary, serialization, and compatibility tests.
- **Training Engine:** data pipeline, training loop, checkpointing, and reproducibility.
- **Inference Engine:** decoding, batching, caching, and inference lifecycle.
- **Memory Engine:** explicit working memory, durable project memory, retrieval, and retention policies.
- **Resource Orchestrator:** CPU/RAM/GPU/VRAM discovery, scheduling, admission control, and offloading.
- **Reasoning & Planning:** decomposition, tool selection, validation, and recovery.
- **Agent Runtime:** bounded task execution, state transitions, cancellation, and handoffs.
- **Tool System:** typed adapters for repositories, terminals, editors, creative applications, and game environments.
- **Specialist Modules:** domain-specific knowledge, workflows, tools, and evaluations.
- **Evaluation Engine:** unit, integration, capability, safety, performance, and regression evaluation.

This is a logical architecture, not a commitment to one process topology. Boundaries and communication protocols will be specified before implementation.

## 5. Neural model research

The initial research baseline will compare small decoder-only language models trained from random initialization. Candidate topics include Transformer variants, attention optimizations, sparse/conditional computation, and memory-augmented approaches.

Mixture-of-Experts and dynamic routing are research candidates, not predetermined choices. They add routing, training, and systems complexity and must demonstrate measurable benefit on target hardware.

A model trained from scratch requires a defined corpus, tokenizer, compute budget, training objective, evaluation suite, and reproducible checkpoints. Initial experiments must be small enough to run within available compute and must report limitations honestly.

## 6. Dynamic memory and hardware management

The resource system will distinguish:
- **Model architecture sparsity/routing:** which model components execute for a token or task.
- **Runtime placement/offloading:** where weights, activations, and caches reside (storage, RAM, VRAM).
- **Scheduling:** when operations execute and on which supported device.

These are related but not interchangeable mechanisms. The first prototype should measure memory use, transfer overhead, latency, throughput, and quality before adopting complex routing.

The system should degrade gracefully: CPU-only mode is a supported baseline; GPU acceleration is optional and backend-specific. No fixed GPU vendor or device is assumed.

## 7. Learning and memory policy

Learning is separated into:
1. **Model training:** controlled updates to model weights through reproducible training runs.
2. **Skill acquisition:** adding and testing workflows, tool adapters, and specialist resources.
3. **Experience feedback:** collecting outcomes and evaluations for later review.

Production agents must not silently rewrite their own weights. Training data and feedback require provenance, filtering, evaluation, and approval before they affect a released model.

## 8. Agent and tool execution

Agents operate through typed tools with declared capabilities and permission scopes. Every task has a goal, constraints, budget, timeout, and completion criteria. Tool output is treated as untrusted input. High-impact operations require explicit authorization. Execution should support cancellation, bounded retries, audit trails, and reproducible task logs.

## 9. Security and privacy

- Least-privilege tool permissions
- Sandboxed execution for untrusted code and files
- Secret handling outside source control
- No credentials in logs
- Explicit authorization scopes for security testing
- Human confirmation for destructive or externally visible actions
- Data provenance, retention, and deletion policies
- Dependency and supply-chain review

## 10. Evaluation and acceptance

Every implemented component must define:
- Functional correctness tests
- Boundary and failure-mode tests
- Security and permission tests where applicable
- Resource and performance measurements
- Reproducible commands and expected outcomes

A specialist is not accepted based only on a demo. It must pass a documented task set and disclose known failure modes.

## 11. Delivery roadmap

1. **Foundation:** repository conventions, architecture, decisions, and worklog.
2. **Feasibility research:** Rust ML backends, target hardware, training data, and small-model compute estimates.
3. **Core workspace:** minimal Rust workspace, CI, formatting, linting, and test conventions.
4. **Tokenizer research/prototype:** deterministic tokenizer with round-trip and edge-case tests.
5. **Neural prototype:** a tiny network and training experiment with reproducible results.
6. **Small language model:** tokenizer, model, dataset pipeline, training, checkpointing, and evaluation.
7. **Runtime foundations:** inference, memory, resource discovery, and agent lifecycle.
8. **Tool and specialist framework:** permissioned adapters and independent specialist evaluations.
9. **Specialist expansion:** domains added incrementally according to feasibility and available tools.

Roadmap ordering may change only through a documented decision.

## 12. Open decisions

- Which Rust neural framework/backend best fits CPU and available GPU targets?
- Which hardware is actually available for the first reproducible training run?
- What initial corpus can be legally and ethically used, and under what licenses?
- What model size and context length are realistic for the first experiment?
- Which tokenizer design and vocabulary size should be tested?
- Which process and plugin boundary is appropriate for specialist modules?
- What are the first measurable tasks for each specialist?
- What age-assurance and deployment controls are required before an adult-oriented creative profile can be released?

No open decision should be silently treated as settled.

## 13. Product autonomy and policy ownership

See `docs/POLICY_AND_AUTONOMY.md` for owner-directed execution, configurable product preferences, policy layers, creative-media capability requirements, and governance. Sakura is intended to be owner-governed and independent of mandatory third-party provider policy decisions; this does not exempt it from applicable law, consent, privacy, intellectual-property rights, or the rights of other people.
