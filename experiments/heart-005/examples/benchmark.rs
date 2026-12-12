use heart005_experiment::{split_dataset, Heart005Model, MAX_TRAINING_STEPS};
use std::fs;
use std::time::Instant;

fn main() {
    let split = split_dataset(42).expect("deterministic split");
    let mut model = Heart005Model::new(42).expect("valid model");

    let training_start = Instant::now();
    model
        .train(&split, MAX_TRAINING_STEPS)
        .expect("training within hard limit");
    let training_elapsed = training_start.elapsed();

    let evaluation = model.evaluate(&split);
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

    println!("seed=42");
    println!("parameters={}", model.parameter_count());
    println!("training_steps={}", model.training_steps());
    println!("training_time_ns={}", training_elapsed.as_nanos());
    println!(
        "training_cross_entropy={:.8}",
        evaluation.training_cross_entropy
    );
    println!(
        "held_out_cross_entropy={:.8}",
        evaluation.held_out_cross_entropy
    );
    println!("held_out_accuracy={:.6}", evaluation.held_out_accuracy);
    println!("inference_calls=20000");
    println!(
        "inference_ns_per_call={}",
        inference_elapsed.as_nanos() / 20_000
    );
    println!("checkpoint_bytes={checkpoint_bytes}");
    for (index, pattern) in evaluation.per_pattern.iter().enumerate() {
        println!(
            "pattern_{index}_held_out_cross_entropy={:.8} accuracy={:.6}",
            pattern.held_out_cross_entropy, pattern.held_out_accuracy
        );
    }
}
