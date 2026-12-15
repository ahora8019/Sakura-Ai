use heart011_transformer::{AdamConfig, DecoderConfig, DecoderModel, DecoderTrainer};
use std::hint::black_box;
use std::time::Instant;

const SEED: u64 = 0x5341_4B55_5241;
const SEQUENCE_LENGTHS: [usize; 3] = [16, 32, 64];
const INFERENCE_WARMUP: usize = 8;
const INFERENCE_TRIALS: usize = 7;
const INFERENCE_REQUESTS_PER_TRIAL: usize = 64;
const TRAINING_WARMUP_UPDATES: usize = 1;
const TRAINING_TRIALS: usize = 5;
const TRAINING_UPDATES_PER_TRIAL: usize = 4;
const TRAINING_BATCH_SIZES: [usize; 2] = [1, 8];

fn sequence(length: usize, stream: usize) -> Vec<u16> {
    (0..length)
        .map(|index| 32 + ((index * 17 + stream * 13) % 90) as u16)
        .collect()
}

fn median(values: &[f64]) -> f64 {
    assert!(!values.is_empty(), "median requires at least one sample");
    let mut ordered = values.to_vec();
    ordered.sort_by(f64::total_cmp);
    let middle = ordered.len() / 2;
    if ordered.len() & 1 == 0 {
        (ordered[middle - 1] + ordered[middle]) / 2.0
    } else {
        ordered[middle]
    }
}

fn distribution_seconds(samples: &[f64]) -> (f64, f64, f64) {
    let minimum = samples.iter().copied().fold(f64::INFINITY, f64::min);
    let maximum = samples.iter().copied().fold(0.0, f64::max);
    (median(samples), minimum, maximum)
}

fn run_inference_case(sequence_length: usize) {
    let model = DecoderModel::new(SEED, DecoderConfig { context_length: 64 })
        .expect("valid decoder configuration");
    let input = sequence(sequence_length, 0);

    for _ in 0..INFERENCE_WARMUP {
        let logits = model
            .forward(black_box(input.as_slice()))
            .expect("warm-up inference");
        black_box(logits);
    }

    let mut durations = Vec::with_capacity(INFERENCE_TRIALS);
    let mut checksum = 0.0;
    for _ in 0..INFERENCE_TRIALS {
        let started = Instant::now();
        for request in 0..INFERENCE_REQUESTS_PER_TRIAL {
            let logits = model
                .forward(black_box(input.as_slice()))
                .expect("inference");
            let final_position = logits.last().expect("non-empty input");
            checksum += black_box(final_position[request % final_position.len()]);
            black_box(logits);
        }
        durations.push(started.elapsed().as_secs_f64());
    }

    let (median_seconds, minimum, maximum) = distribution_seconds(&durations);
    let requests_per_second = INFERENCE_REQUESTS_PER_TRIAL as f64 / median_seconds;
    let input_tokens_per_second =
        (INFERENCE_REQUESTS_PER_TRIAL * sequence_length) as f64 / median_seconds;

    println!(
        "inference,context_tokens={sequence_length},trials={INFERENCE_TRIALS},requests_per_trial={INFERENCE_REQUESTS_PER_TRIAL},median_ms={:.3},min_ms={:.3},max_ms={:.3},median_requests_per_second={requests_per_second:.2},median_input_tokens_per_second={input_tokens_per_second:.2},checksum={checksum:.9}",
        median_seconds * 1_000.0,
        minimum * 1_000.0,
        maximum * 1_000.0
    );
}

fn run_training_case(sequence_length: usize, batch_size: usize) {
    let batch: Vec<Vec<u16>> = (0..batch_size)
        .map(|stream| sequence(sequence_length, stream + 1))
        .collect();
    let config = AdamConfig {
        learning_rate: 1e-3,
        weight_decay: 0.0,
        ..AdamConfig::default()
    };
    let mut durations = Vec::with_capacity(TRAINING_TRIALS);
    let mut final_loss = 0.0;

    // Every trial starts from the same seeded weights and receives one warm-up update.
    // Model/trainer construction and warm-up are deliberately outside the timed region.
    for _ in 0..TRAINING_TRIALS {
        let mut model = DecoderModel::new(SEED, DecoderConfig { context_length: 64 })
            .expect("valid decoder configuration");
        let mut trainer = DecoderTrainer::new(&model, config);

        for _ in 0..TRAINING_WARMUP_UPDATES {
            let loss = trainer
                .train_batch(&mut model, black_box(&batch))
                .expect("warm-up training update");
            black_box(loss);
        }

        let started = Instant::now();
        for _ in 0..TRAINING_UPDATES_PER_TRIAL {
            final_loss = trainer
                .train_batch(&mut model, black_box(&batch))
                .expect("training update");
            black_box(final_loss);
        }
        durations.push(started.elapsed().as_secs_f64());
        black_box(model.parameter_count());
    }

    let (median_seconds, minimum, maximum) = distribution_seconds(&durations);
    let updates_per_second = TRAINING_UPDATES_PER_TRIAL as f64 / median_seconds;
    let examples_per_second = (TRAINING_UPDATES_PER_TRIAL * batch_size) as f64 / median_seconds;
    let predicted_bytes = TRAINING_UPDATES_PER_TRIAL * batch_size * (sequence_length - 1);
    let predicted_bytes_per_second = predicted_bytes as f64 / median_seconds;

    println!(
        "training,sequence_tokens={sequence_length},batch_size={batch_size},trials={TRAINING_TRIALS},updates_per_trial={TRAINING_UPDATES_PER_TRIAL},warmup_updates={TRAINING_WARMUP_UPDATES},median_ms={:.3},min_ms={:.3},max_ms={:.3},median_updates_per_second={updates_per_second:.2},median_examples_per_second={examples_per_second:.2},median_predicted_bytes_per_second={predicted_bytes_per_second:.2},last_batch_loss={final_loss:.6}",
        median_seconds * 1_000.0,
        minimum * 1_000.0,
        maximum * 1_000.0
    );
}

fn main() {
    let model =
        DecoderModel::new(SEED, DecoderConfig::default()).expect("valid decoder configuration");

    println!("benchmark=heart011-repeatable-v1");
    println!("architecture=decoder-only-transformer");
    println!("os={}", std::env::consts::OS);
    println!("arch={}", std::env::consts::ARCH);
    println!("parameters={}", model.parameter_count());
    println!("context_limit=64");
    println!("vocabulary=256");
    println!("seed={SEED}");
    println!(
        "inference_protocol=warmup:{INFERENCE_WARMUP},trials:{INFERENCE_TRIALS},requests_per_trial:{INFERENCE_REQUESTS_PER_TRIAL}"
    );
    println!(
        "training_protocol=warmup_updates:{TRAINING_WARMUP_UPDATES},trials:{TRAINING_TRIALS},updates_per_trial:{TRAINING_UPDATES_PER_TRIAL}"
    );

    for sequence_length in SEQUENCE_LENGTHS {
        run_inference_case(sequence_length);
    }

    for sequence_length in SEQUENCE_LENGTHS {
        for batch_size in TRAINING_BATCH_SIZES {
            run_training_case(sequence_length, batch_size);
        }
    }
}
