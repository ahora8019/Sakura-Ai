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
