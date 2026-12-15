# HEART-010 — Python GRU-24 parity and performance comparison

This experiment ports the HEART-008 GRU-24 architecture to dependency-free Python and compares it with the existing Rust implementation.

## Model contract

- Architecture: one-layer GRU, 24 hidden units.
- Input: learned 16×4 token embeddings, 3×2 task embeddings, and one alternating position feature (7 input features total).
- Output: 8 classes.
- Parameter count: exactly 2,574.
- Training: softmax cross-entropy, BPTT, global gradient-norm clipping at 1.0, Adam (β1=0.9, β2=0.999, ε=1e-8), learning rate 3e-3, weight decay 1e-3.
- Initialization: same SplitMix64 stream and Xavier-uniform bounds as Rust.
- Python implementation uses only the standard library; no NumPy, PyTorch, JIT, or native extensions.

## Benchmark protocol

The Rust and Python benchmark programs use the same fixed 24-example synthetic workload, seed 42, 2,000 inference calls, and 12 training updates with batch size 8. Both warm up inference before timing. Each prints an inference checksum and post-training probe probability so numerical parity can be checked alongside throughput.

The GitHub Actions workflow runs the optimized Rust executable and the Python contract tests and benchmark sequentially on the same hosted Ubuntu runner. Compare calls/second and updates/second from the same workflow run; hosted-runner measurements are not mobile-device performance claims.

## Scope and limitations

This is a parity/performance experiment, not a model-quality evaluation. It does not retrain the full HEART-008 six-seed experiment, access final_test, accept HEART-008, or promote the model. Python is intentionally pure Python so this measures the cost of the language/runtime implementation rather than a NumPy/BLAS backend. Results will be hardware- and interpreter-dependent.

## Run locally

```bash
cargo run --release --manifest-path experiments/heart-010/Cargo.toml
python3 -m unittest discover -s experiments/heart-010 -p 'test_*.py' -v
python3 experiments/heart-010/gru24.py
```

The Python and Rust programs should be run on the same machine with no competing heavy workload for a meaningful comparison.


## Verified CI result — 2026-12-14

HEART-010 workflow run #8 (run ID `49382594524`) completed successfully on the same hosted Ubuntu runner for both implementations.

| Metric | Rust (release) | Pure Python 3.12 |
|---|---:|---:|
| Parameters | 2,574 | 2,574 |
| Inference calls | 2,000 | 2,000 |
| Inference throughput | 118,241.07 calls/s | 945.86 calls/s |
| 12 updates × batch 8 | 0.001737 s | 0.350633 s |
| Training throughput | 6,909.97 updates/s | 34.22 updates/s |
| Inference checksum | 241.945754711855 | 241.945754711855 |
| Final probe probability (class 0) | 0.120072843554 | 0.120072843554 |

On this runner and this small fixed workload, optimized Rust measured about **125.0×** Python inference throughput and **201.9×** Python training-update throughput. Both printed numerical parity probes match to 12 decimal places after training, supporting that the Python port follows the same initialization, forward pass, gradient update, and optimizer behavior for this workload.

The dedicated workflow passed Rust formatting, Clippy with warnings denied, Rust release compilation/execution, all 6 Python tests, and the Python benchmark. This is a single-run microbenchmark, not a statistically sampled performance study. It does not predict performance on Android/iOS or establish a model-quality advantage. A follow-up should use repeated timed trials and report medians before treating these ratios as stable.
