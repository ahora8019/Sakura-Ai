use heart005_experiment::{split_dataset, EarlyStopping, Heart005Model, MAX_TRAINING_STEPS};
use std::fs;
use std::time::Instant;

const SEEDS: [u64; 6] = [0, 1, 7, 42, 2026, u64::MAX];
const REPRESENTATIVE_SEED: u64 = 42;
const SELECTED_WEIGHT_DECAY: f64 = 1e-3;
const EVALUATION_INTERVAL: u32 = 1_000;
const PATIENCE: u32 = 5;
const MIN_DELTA: f64 = 1e-4;

fn main() {
    let split = split_dataset(42).expect("deterministic train/validation/test split");
    let baseline = heart005_experiment::BaselineMetrics::from_training(&split);
    println!(
        "partition,train={},validation={},held_out={}",
        split.train.len(),
        split.validation.len(),
        split.held_out.len()
    );
    println!(
        "validation_baseline,cross_entropy={:.8}",
        baseline.overall_cross_entropy
    );
    println!("curve,seed,step,train_cross_entropy,validation_cross_entropy,validation_accuracy");

    let started = Instant::now();
    let mut best_validation_loss_sum = 0.0;
    let mut best_validation_accuracy_sum = 0.0;
    let mut best_step_sum = 0u64;
    let mut representative_best = None;

    for seed in SEEDS {
        let mut model = Heart005Model::new(seed).expect("valid model");
        let mut stopping =
            EarlyStopping::new(PATIENCE, MIN_DELTA).expect("valid early-stopping policy");
        let mut step = 0u32;

        while step < MAX_TRAINING_STEPS {
            model
                .train_with_weight_decay(&split, EVALUATION_INTERVAL, SELECTED_WEIGHT_DECAY)
                .expect("training remains within the hard step budget");
            step += EVALUATION_INTERVAL;
            let metrics = model.evaluate_validation(&split);
            println!(
                "curve,{seed},{step},{:.8},{:.8},{:.6}",
                metrics.training_cross_entropy,
                metrics.validation_cross_entropy,
                metrics.validation_accuracy
            );
            stopping
                .observe(step, metrics.validation_cross_entropy, model.clone())
                .expect("valid, increasing validation observation");
            if stopping.should_stop() {
                break;
            }
        }

        let best_step = stopping
            .best_step()
            .expect("at least one validation result");
        let best_loss = stopping.best_loss().expect("best validation loss");
        let best_model = stopping
            .best_value()
            .expect("best model snapshot retained")
            .clone();
        let best_metrics = best_model.evaluate_validation(&split);
        println!(
            "seed_result,seed={seed},best_step={best_step},stopped_at={step},best_validation_cross_entropy={best_loss:.8},best_validation_accuracy={:.6},weight_decay={SELECTED_WEIGHT_DECAY:.0e}",
            best_metrics.validation_accuracy
        );

        best_validation_loss_sum += best_loss;
        best_validation_accuracy_sum += best_metrics.validation_accuracy;
        best_step_sum += u64::from(best_step);
        if seed == REPRESENTATIVE_SEED {
            representative_best = Some(best_model);
        }
    }

    println!(
        "six_seed_summary,mean_best_validation_cross_entropy={:.8},mean_best_validation_accuracy={:.6},mean_best_step={:.1},weight_decay={SELECTED_WEIGHT_DECAY:.0e},patience={PATIENCE},min_delta={MIN_DELTA}",
        best_validation_loss_sum / SEEDS.len() as f64,
        best_validation_accuracy_sum / SEEDS.len() as f64,
        best_step_sum as f64 / SEEDS.len() as f64
    );

    // Final test is evaluated once, only for the predeclared representative seed.
    let selected_model = representative_best.expect("representative seed was trained");
    let test = selected_model.evaluate(&split);
    println!(
        "final_test,seed={REPRESENTATIVE_SEED},best_step={},cross_entropy={:.8},accuracy={:.6}",
        selected_model.training_steps(),
        test.held_out_cross_entropy,
        test.held_out_accuracy
    );
    for (index, pattern) in test.per_pattern.iter().enumerate() {
        println!(
            "final_test_pattern_{index},cross_entropy={:.8},accuracy={:.6}",
            pattern.held_out_cross_entropy, pattern.held_out_accuracy
        );
    }

    let checkpoint = std::env::temp_dir().join(format!(
        "sakura-heart005-early-stopping-{}.json",
        std::process::id()
    ));
    selected_model
        .save_checkpoint(&checkpoint)
        .expect("save best seed-42 checkpoint");
    let checkpoint_bytes = fs::metadata(&checkpoint)
        .expect("checkpoint metadata")
        .len();
    let _ = fs::remove_file(&checkpoint);
    println!(
        "best_checkpoint,seed={REPRESENTATIVE_SEED},bytes={checkpoint_bytes},elapsed_ms={}",
        started.elapsed().as_millis()
    );
}
