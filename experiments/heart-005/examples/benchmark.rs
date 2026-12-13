use heart005_experiment::{split_dataset, Heart005Model, MAX_TRAINING_STEPS};
use std::time::Instant;

const SEEDS: [u64; 6] = [0, 1, 7, 42, 2026, u64::MAX];

fn main() {
    let split = split_dataset(42).expect("deterministic split");
    for seed in SEEDS {
        let mut model = Heart005Model::new(seed).expect("valid model");
        let start = Instant::now();
        model
            .train_with_weight_decay(&split, MAX_TRAINING_STEPS, 0.0)
            .expect("training within hard limit");
        let elapsed = start.elapsed();
        let validation = model.evaluate_validation(&split);
        println!(
            "seed={seed} training_time_ns={} train_ce={:.8} validation_ce={:.8} validation_accuracy={:.6}",
            elapsed.as_nanos(),
            validation.training_cross_entropy,
            validation.validation_cross_entropy,
            validation.validation_accuracy
        );
    }
}
