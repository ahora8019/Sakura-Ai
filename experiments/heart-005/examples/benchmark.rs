use heart005_experiment::{split_dataset, BaselineMetrics, Heart005Model, MAX_TRAINING_STEPS};
use std::fs;
use std::time::Instant;

const SEEDS: [u64; 6] = [0, 1, 7, 42, 2026, u64::MAX];

fn main() {
    let split = split_dataset(42).expect("deterministic split");
    let baseline = BaselineMetrics::from_training(&split);
    let mut reference_model = None;

    for seed in SEEDS {
        let mut model = Heart005Model::new(seed).expect("valid model");
        let training_start = Instant::now();
        model
            .train(&split, MAX_TRAINING_STEPS)
            .expect("training within hard limit");
        let training_elapsed = training_start.elapsed();
        let evaluation = model.evaluate(&split);

        println!(
            "seed={seed} training_time_ns={} train_ce={:.8} held_out_ce={:.8} baseline_ce={:.8} accuracy={:.6}",
            training_elapsed.as_nanos(),
            evaluation.training_cross_entropy,
            evaluation.held_out_cross_entropy,
            baseline.overall_cross_entropy,
            evaluation.held_out_accuracy
        );
        for (index, pattern) in evaluation.per_pattern.iter().enumerate() {
            println!(
                "seed={seed} pattern_{index}_train_ce={:.8} held_out_ce={:.8} baseline_ce={:.8} accuracy={:.6}",
                pattern.training_cross_entropy,
                pattern.held_out_cross_entropy,
                baseline.per_pattern[index].cross_entropy,
                pattern.held_out_accuracy
            );
        }
        if seed == 42 {
            reference_model = Some(model);
        }
    }

    let model = reference_model.expect("seed 42 is included");
    let inference_start = Instant::now();
    for row in split.held_out.iter().cycle().take(20_000) {
        std::hint::black_box(model.predict(*row));
    }
    let inference_elapsed = inference_start.elapsed();

    let checkpoint = std::env::temp_dir().join(format!(
        "sakura-heart005-benchmark-{}.json",
        std::process::id()
    ));
    model
        .save_checkpoint(&checkpoint)
        .expect("checkpoint write");
    let checkpoint_bytes = fs::metadata(&checkpoint)
        .expect("checkpoint metadata")
        .len();
    let _ = fs::remove_file(&checkpoint);

    println!("parameters={}", model.parameter_count());
    println!("optimizer_steps_per_seed={MAX_TRAINING_STEPS}");
    println!("inference_calls=20000");
    println!(
        "inference_ns_per_call={}",
        inference_elapsed.as_nanos() / 20_000
    );
    println!("checkpoint_bytes={checkpoint_bytes}");
    println!(
        "seed_42_train_only_baseline_cross_entropy={:.8}",
        baseline.overall_cross_entropy
    );
}
