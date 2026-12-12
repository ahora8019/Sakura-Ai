# HEART-003 — CPU backend qualification

This is an isolated research harness. It is not linked to the production Sakura runtime and does not change Heart-001/002.

## Candidates

- Baseline: a small, explicit pure-Rust forward pass plus analytical backward-gradient calculation.
- Candidate: Burn 0.22.1 with the Flex backend and Burn autodiff. Flex is Burn's eager pure-Rust CPU backend; it is distinct from the CubeCL CPU backend.

## Workload

Both candidates evaluate the same fixed 4×4 linear operation:

- fixed input matrix, weight matrix, and target matrix;
- forward: \`prediction = input × weights\`;
- loss: mean squared error over 16 outputs;
- backward: gradient with respect to the weight matrix;
- correctness: loss and gradient L2 norm compared to a hand-calculated f64 reference, tolerance \`2e-5\`.

The benchmark does not update weights. It isolates one forward/backward computation and must not be interpreted as a full training-throughput result.

## Measurements

The executable reports device initialization, average step latency after warm-up, loss, gradient norm, executable size, and Linux peak RSS when available. The workflow records the OS, CPU architecture/model, logical CPU count, Rust, and Cargo versions.

Run from the repository root:

\`\`\`sh
cargo test --manifest-path experiments/heart-003/Cargo.toml
cargo run --release --manifest-path experiments/heart-003/Cargo.toml
\`\`\`

## Interpretation limits

- CI measurements describe only the named hosted Linux runner.
- No Android, ARM, Redmi 13C, iOS, GPU, SSD-as-VRAM, or mobile performance claim follows from this experiment.
- The tiny matrix is a correctness and overhead probe, not representative of a useful language model.
- Burn must demonstrate a measured benefit on a representative workload before it can be adopted.
- Keep this experiment outside the production workspace until the Product Owner approves a backend decision.
