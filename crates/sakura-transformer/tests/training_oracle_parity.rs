use sakura_transformer::{AdamConfig, DecoderConfig, DecoderModel, DecoderTrainer};
use std::collections::HashMap;
use std::process::Command;

const TOLERANCE: f64 = 1e-7;
const SEED: u64 = 0x4845_4152_5401;
const GROUPS: [&str; 12] = [
    "token_embedding",
    "position_embedding",
    "wq",
    "wk",
    "wv",
    "wo",
    "w1",
    "b1",
    "w2",
    "b2",
    "output",
    "output_bias",
];

#[derive(Debug)]
struct OracleOutput {
    losses: HashMap<usize, f64>,
    checksums: HashMap<(usize, String), [f64; 3]>,
}

fn read_oracle_output() -> Option<OracleOutput> {
    let numpy_available = Command::new("python3")
        .arg("-c")
        .arg("import numpy")
        .status()
        .map(|status| status.success())
        .unwrap_or(false);
    if !numpy_available {
        eprintln!("SKIPPED: NumPy is installed by the dedicated Sakura Transformer CI workflow");
        return None;
    }
    let script = format!(
        "{}/oracle/training_reference.py",
        env!("CARGO_MANIFEST_DIR")
    );
    let output = Command::new("python3")
        .arg(script)
        .arg("--emit")
        .output()
        .expect("python3 must be available to execute the independent NumPy oracle");
    assert!(
        output.status.success(),
        "NumPy oracle failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );

    let stdout = String::from_utf8(output.stdout).expect("oracle output must be UTF-8");
    let mut losses = HashMap::new();
    let mut checksums = HashMap::new();
    for line in stdout.lines() {
        let fields: Vec<&str> = line.split('|').collect();
        match fields.as_slice() {
            ["LOSS", step, loss] => {
                losses.insert(step.parse().unwrap(), loss.parse().unwrap());
            }
            ["CHECKSUM", step, group, sum, weighted, sum_squares] => {
                checksums.insert(
                    (step.parse().unwrap(), (*group).to_owned()),
                    [
                        sum.parse().unwrap(),
                        weighted.parse().unwrap(),
                        sum_squares.parse().unwrap(),
                    ],
                );
            }
            _ => panic!("unexpected NumPy oracle output line: {line}"),
        }
    }
    assert_eq!(losses.len(), 3, "oracle must emit three losses");
    assert_eq!(checksums.len(), 36, "oracle must emit 12 groups at 3 steps");
    Some(OracleOutput { losses, checksums })
}

#[allow(clippy::chunks_exact_to_as_chunks)]
fn checkpoint_group_checksums(bytes: &[u8]) -> Vec<(String, [f64; 3])> {
    assert_eq!(
        &bytes[..8],
        b"SKH01101",
        "unexpected model checkpoint magic"
    );
    let context = u32::from_le_bytes(bytes[8..12].try_into().unwrap()) as usize;
    assert_eq!(context, 8, "test must use the fixed context length");
    let lengths = [
        VOCAB * HIDDEN,
        context * HIDDEN,
        HIDDEN * HIDDEN,
        HIDDEN * HIDDEN,
        HIDDEN * HIDDEN,
        HIDDEN * HIDDEN,
        HIDDEN * FFN,
        FFN,
        FFN * HIDDEN,
        HIDDEN,
        HIDDEN * VOCAB,
        VOCAB,
    ];
    let mut cursor = 12;
    let mut result = Vec::with_capacity(GROUPS.len());
    for (name, count) in GROUPS.iter().zip(lengths) {
        let end = cursor + count * 8;
        assert!(
            end <= bytes.len(),
            "checkpoint truncated in parameter group {name}"
        );
        let values: Vec<f64> = bytes[cursor..end]
            .chunks_exact(8)
            .map(|chunk| f64::from_le_bytes(chunk.try_into().unwrap()))
            .collect();
        assert!(
            values.iter().all(|value| value.is_finite()),
            "non-finite parameter in group {name}"
        );
        let sum = values.iter().sum::<f64>();
        let weighted = values
            .iter()
            .enumerate()
            .map(|(index, value)| (index + 1) as f64 * value)
            .sum::<f64>();
        let sum_squares = values.iter().map(|value| value * value).sum::<f64>();
        result.push(((*name).to_owned(), [sum, weighted, sum_squares]));
        cursor = end;
    }
    assert_eq!(cursor, bytes.len(), "unexpected trailing checkpoint bytes");
    result
}

const VOCAB: usize = 256;
const HIDDEN: usize = 64;
const FFN: usize = 128;

#[derive(Debug, PartialEq)]
struct RustRun {
    losses: Vec<f64>,
    step_one: Vec<u8>,
    step_three: Vec<u8>,
}

fn run_rust_training() -> RustRun {
    let mut model = DecoderModel::new(SEED, DecoderConfig { context_length: 8 }).unwrap();
    let mut trainer = DecoderTrainer::new(&model, AdamConfig::default());
    let batch = [vec![65_u16, 66, 67, 68], vec![70_u16, 71, 72]];
    let mut losses = Vec::with_capacity(3);
    let mut step_one = Vec::new();
    for step in 1..=3 {
        let loss = trainer.train_batch(&mut model, &batch).unwrap();
        assert!(
            loss.is_finite(),
            "Rust returned a non-finite loss at step {step}"
        );
        losses.push(loss);
        if step == 1 {
            step_one = model.to_checkpoint_bytes().unwrap();
        }
    }
    assert_eq!(trainer.step(), 3);
    RustRun {
        losses,
        step_one,
        step_three: model.to_checkpoint_bytes().unwrap(),
    }
}

fn assert_close(label: &str, actual: f64, expected: f64, max_difference: &mut f64) {
    assert!(
        actual.is_finite() && expected.is_finite(),
        "{label}: non-finite actual={actual} expected={expected}"
    );
    let difference = (actual - expected).abs();
    *max_difference = max_difference.max(difference);
    let allowed = TOLERANCE * (1.0 + expected.abs());
    assert!(
        difference <= allowed,
        "{label}: Rust={actual:.17e}, NumPy={expected:.17e}, \
         absolute_difference={difference:.17e}, allowed={allowed:.17e}, \
         tolerance={TOLERANCE:.1e}"
    );
}

#[test]
fn full_training_step_matches_independent_numpy_oracle_for_one_and_three_steps() {
    let Some(oracle) = read_oracle_output() else {
        return;
    };
    let first_run = run_rust_training();
    let second_run = run_rust_training();

    assert_eq!(
        first_run, second_run,
        "Rust training must be deterministic across two identical runs"
    );

    let mut maximum_difference = 0.0_f64;
    assert_close(
        "step 1 loss",
        first_run.losses[0],
        oracle.losses[&1],
        &mut maximum_difference,
    );

    for (step, checkpoint) in [
        (1, first_run.step_one.as_slice()),
        (3, first_run.step_three.as_slice()),
    ] {
        let actual_groups = checkpoint_group_checksums(checkpoint);
        assert_eq!(actual_groups.len(), 12);
        for (name, actual) in actual_groups {
            let expected = oracle
                .checksums
                .get(&(step, name.clone()))
                .unwrap_or_else(|| panic!("missing NumPy checksum for step {step}, {name}"));
            for (metric, actual_value, expected_value) in [
                ("sum", actual[0], expected[0]),
                ("weighted_sum", actual[1], expected[1]),
                ("sum_squares", actual[2], expected[2]),
            ] {
                assert_close(
                    &format!("step {step} {name} {metric}"),
                    actual_value,
                    expected_value,
                    &mut maximum_difference,
                );
            }
        }
    }

    println!(
        "FULL_TRAINING_ORACLE_PARITY tolerance={TOLERANCE:.1e} \
         maximum_absolute_difference={maximum_difference:.17e} \
         compared=1_loss+12_groups*3_metrics_at_steps_1_and_3 \
         deterministic_runs=2"
    );
}
