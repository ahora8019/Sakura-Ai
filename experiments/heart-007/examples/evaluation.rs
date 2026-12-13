use heart006_experiment::{split_dataset, PatternId, MAX_TRAINING_STEPS as _};
use heart007_gru_experiment::{Heart007Model, TrainingConfig, MAX_TRAINING_STEPS};
use std::time::Instant;

const SEEDS: [u64; 6] = [0, 1, 7, 42, 2026, u64::MAX];
const INTERVAL: u32 = 1_000;
const PATIENCE: u32 = 5;
const MIN_DELTA: f64 = 1e-4;

fn baseline_ce(split: &heart006_experiment::DatasetSplit) -> f64 {
    let mut total = 0.0;
    for pattern in PatternId::ALL {
        let mut counts = [0usize; 6];
        let mut n = 0usize;
        for row in &split.train {
            if row.pattern == pattern { counts[row.target as usize] += 1; n += 1; }
        }
        let rows: Vec<_> = split.validation.iter().filter(|r| r.pattern == pattern).collect();
        let denom = (n + 6) as f64;
        total += rows.iter().map(|r| -((counts[r.target as usize] + 1) as f64 / denom).ln()).sum::<f64>() / rows.len() as f64;
    }
    total / 3.0
}
fn main() {
    let split = split_dataset(42).expect("fixed HEART-006 split");
    println!("protocol,train={},validation={},held_out={},parameters={}", split.train.len(), split.validation.len(), split.held_out.len(), heart007_gru_experiment::PARAMETER_COUNT);
    println!("train_only_baseline_validation_ce={:.8}", baseline_ce(&split));
    println!("curve,seed,step,train_ce,validation_ce,validation_accuracy");
    let started = Instant::now();
    let mut selected_seed42 = None;
    let mut ce_sum = 0.0;
    let mut accuracy_sum = 0.0;
    for seed in SEEDS {
        let mut model = Heart007Model::with_config(seed, TrainingConfig::default()).unwrap();
        let mut best = None;
        let mut best_ce = f64::INFINITY;
        let mut best_step = 0;
        let mut stale = 0;
        let mut step = 0;
        while step < MAX_TRAINING_STEPS {
            model.train(&split, INTERVAL).expect("bounded GRU training");
            step += INTERVAL;
            let train = model.evaluate(&split.train);
            let val = model.evaluate(&split.validation);
            println!("curve,{seed},{step},{:.8},{:.8},{:.6}", train.cross_entropy, val.cross_entropy, val.accuracy);
            if val.cross_entropy < best_ce - MIN_DELTA {
                best_ce = val.cross_entropy;
                best_step = step;
                best = Some(model.clone());
                stale = 0;
            } else { stale += 1; }
            if stale >= PATIENCE { break; }
        }
        let selected = best.expect("at least one validation checkpoint");
        let metrics = selected.evaluate(&split.validation);
        println!("seed_result,seed={seed},best_step={best_step},stopped_at={step},validation_ce={:.8},validation_accuracy={:.6}", metrics.cross_entropy, metrics.accuracy);
        for pattern in PatternId::ALL {
            let rows: Vec<_> = split.validation.iter().copied().filter(|r| r.pattern == pattern).collect();
            let m = selected.evaluate(&rows);
            println!("validation_pattern_{pattern:?},seed={seed},cross_entropy={:.8},accuracy={:.6}", m.cross_entropy, m.accuracy);
        }
        ce_sum += metrics.cross_entropy;
        accuracy_sum += metrics.accuracy;
        if seed == 42 { selected_seed42 = Some(selected); }
    }
    println!("six_seed_summary,mean_validation_ce={:.8},mean_validation_accuracy={:.6}", ce_sum / SEEDS.len() as f64, accuracy_sum / SEEDS.len() as f64);
    let final_model = selected_seed42.expect("predeclared representative seed");
    let held = final_model.evaluate(&split.held_out);
    println!("held_out_once,seed=42,cross_entropy={:.8},accuracy={:.6}", held.cross_entropy, held.accuracy);
    for pattern in PatternId::ALL {
        let rows: Vec<_> = split.held_out.iter().copied().filter(|r| r.pattern == pattern).collect();
        let m = final_model.evaluate(&rows);
        println!("held_out_pattern_{pattern:?},cross_entropy={:.8},accuracy={:.6}", m.cross_entropy, m.accuracy);
    }
    println!("elapsed_ms={}", started.elapsed().as_millis());
}
