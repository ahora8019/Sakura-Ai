use heart005_experiment::{split_dataset, Heart005Model, MAX_TRAINING_STEPS};
use std::fs;
use std::time::Instant;

const SEED: u64 = 42;
const WEIGHT_DECAY_CANDIDATES: [f64; 4] = [0.0, 1e-5, 1e-4, 1e-3];
const LOG_INTERVAL: u32 = 5_000;

fn main() {
    let split = split_dataset(SEED).expect("deterministic train/validation/test split");
    println!("partition,train={},validation={},held_out={}", split.train.len(), split.validation.len(), split.held_out.len());
    println!("curve_csv,weight_decay,step,train_cross_entropy,validation_cross_entropy,validation_accuracy");

    let mut best: Option<(f64, f64, Heart005Model)> = None;

    for weight_decay in WEIGHT_DECAY_CANDIDATES {
        let mut model = Heart005Model::new(SEED).expect("valid model");
        let start = Instant::now();

        for step in (LOG_INTERVAL..=MAX_TRAINING_STEPS).step_by(LOG_INTERVAL as usize) {
            model
                .train_with_weight_decay(&split, LOG_INTERVAL, weight_decay)
                .expect("training remains within the hard step budget");
            let metrics = model.evaluate_validation(&split);
            println!(
                "curve,{weight_decay:.0e},{step},{:.8},{:.8},{:.6}",
                metrics.training_cross_entropy,
                metrics.validation_cross_entropy,
                metrics.validation_accuracy
            );
        }

        let validation = model.evaluate_validation(&split);
        println!(
            "candidate,{weight_decay:.0e},steps={},validation_cross_entropy={:.8},validation_accuracy={:.6},elapsed_ms={}",
            model.training_steps(),
            validation.validation_cross_entropy,
            validation.validation_accuracy,
            start.elapsed().as_millis()
        );

        let replace = best
            .as_ref()
            .map(|(best_loss, _, _)| validation.validation_cross_entropy < *best_loss)
            .unwrap_or(true);
        if replace {
            best = Some((validation.validation_cross_entropy, weight_decay, model));
        }
    }

    let (best_validation_loss, best_weight_decay, selected_model) =
        best.expect("at least one weight-decay candidate");
    println!(
        "selected,weight_decay={best_weight_decay:.0e},validation_cross_entropy={best_validation_loss:.8}"
    );

    // This is the only evaluation of the untouched final test partition.
    let test = selected_model.evaluate(&split);
    println!(
        "final_test,weight_decay={best_weight_decay:.0e},cross_entropy={:.8},accuracy={:.6}",
        test.held_out_cross_entropy,
        test.held_out_accuracy
    );
    for (index, pattern) in test.per_pattern.iter().enumerate() {
        println!(
            "final_test_pattern_{index},cross_entropy={:.8},accuracy={:.6}",
            pattern.held_out_cross_entropy,
            pattern.held_out_accuracy
        );
    }

    let checkpoint = std::env::temp_dir().join(format!(
        "sakura-heart005-validation-wd-{}.json",
        std::process::id()
    ));
    selected_model
        .save_checkpoint(&checkpoint)
        .expect("save selected model and Adam state");
    let checkpoint_bytes = fs::metadata(&checkpoint)
        .expect("checkpoint metadata")
        .len();
    let _ = fs::remove_file(&checkpoint);
    println!("selected_checkpoint_bytes={checkpoint_bytes}");
}
