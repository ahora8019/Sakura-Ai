use heart006_experiment::{split_dataset, Heart006Model, MAX_TRAINING_STEPS};
use std::time::Instant;

const SEEDS: [u64; 6] = [0, 1, 7, 42, 2026, u64::MAX];
const REPRESENTATIVE_SEED: u64 = 42;
const EVALUATION_INTERVAL: u32 = 1_000;
const PATIENCE: u32 = 5;
const MIN_DELTA: f64 = 1e-4;

fn training_only_baseline_ce(split: &heart006_experiment::DatasetSplit) -> f64 {
    let mut total = 0.0;
    for pattern in heart006_experiment::PatternId::ALL {
        let mut counts = [0usize; 6];
        let mut training_count = 0usize;
        for row in &split.train {
            if row.pattern == pattern {
                counts[row.target as usize] += 1;
                training_count += 1;
            }
        }
        let rows: Vec<_> = split
            .validation
            .iter()
            .filter(|row| row.pattern == pattern)
            .collect();
        let denominator = (training_count + 6) as f64;
        let loss = rows
            .iter()
            .map(|row| -((counts[row.target as usize] + 1) as f64 / denominator).ln())
            .sum::<f64>()
            / rows.len() as f64;
        total += loss;
    }
    total / 3.0
}

fn main() {
    let split = split_dataset(42).expect("deterministic dataset split");
    println!(
        "validation_train_only_baseline,cross_entropy={:.8}",
        training_only_baseline_ce(&split)
    );
    println!(
        "partition,train={},validation={},held_out={}",
        split.train.len(),
        split.validation.len(),
        split.held_out.len()
    );
    println!("curve,seed,step,train_ce,validation_ce,validation_accuracy");

    let started = Instant::now();
    let mut validation_loss_sum = 0.0;
    let mut validation_accuracy_sum = 0.0;
    let mut best_step_sum = 0u64;
    let mut representative = None;

    for seed in SEEDS {
        let mut model = Heart006Model::new(seed).expect("valid initialized model");
        let mut best_model = None;
        let mut best_loss = f64::INFINITY;
        let mut best_step = 0;
        let mut stale = 0;
        let mut step = 0;

        while step < MAX_TRAINING_STEPS {
            model
                .train(&split, EVALUATION_INTERVAL)
                .expect("training remains within step budget");
            step += EVALUATION_INTERVAL;
            let train = model.evaluate(&split.train);
            let validation = model.evaluate(&split.validation);
            println!(
                "curve,{seed},{step},{:.8},{:.8},{:.6}",
                train.cross_entropy, validation.cross_entropy, validation.accuracy
            );

            if validation.cross_entropy < best_loss - MIN_DELTA {
                best_loss = validation.cross_entropy;
                best_step = step;
                best_model = Some(model.clone());
                stale = 0;
            } else {
                stale += 1;
            }
            if stale >= PATIENCE {
                break;
            }
        }

        let selected = best_model.expect("at least one validation checkpoint");
        let metrics = selected.evaluate(&split.validation);
        println!(
            "seed_result,seed={seed},best_step={best_step},stopped_at={step},validation_ce={:.8},validation_accuracy={:.6}",
            metrics.cross_entropy, metrics.accuracy
        );
        validation_loss_sum += metrics.cross_entropy;
        validation_accuracy_sum += metrics.accuracy;
        best_step_sum += u64::from(best_step);
        if seed == REPRESENTATIVE_SEED {
            representative = Some(selected);
        }
    }

    println!(
        "six_seed_summary,mean_best_validation_ce={:.8},mean_best_validation_accuracy={:.6},mean_best_step={:.1},weight_decay=1e-3,patience={PATIENCE},min_delta={MIN_DELTA}",
        validation_loss_sum / SEEDS.len() as f64,
        validation_accuracy_sum / SEEDS.len() as f64,
        best_step_sum as f64 / SEEDS.len() as f64
    );

    // The held-out test is inspected once, for the predeclared seed 42 only.
    let selected = representative.expect("representative seed was evaluated");
    let test = selected.evaluate(&split.held_out);
    println!(
        "final_test,seed={REPRESENTATIVE_SEED},best_step={},cross_entropy={:.8},accuracy={:.6}",
        selected.training_steps(),
        test.cross_entropy,
        test.accuracy
    );
    for pattern in heart006_experiment::PatternId::ALL {
        let rows: Vec<_> = split
            .held_out
            .iter()
            .copied()
            .filter(|row| row.pattern == pattern)
            .collect();
        let metrics = selected.evaluate(&rows);
        println!(
            "final_test_pattern_{pattern:?},cross_entropy={:.8},accuracy={:.6}",
            metrics.cross_entropy, metrics.accuracy
        );
    }
    println!("benchmark,elapsed_ms={}", started.elapsed().as_millis());
}
