use heart006_experiment::{split_dataset, PatternId, DatasetSplit};
use heart007_gru_experiment::{Heart007Model, TrainingConfig, MAX_TRAINING_STEPS};
use std::time::Instant;

const SEEDS: [u64; 6] = [0, 1, 7, 42, 2026, u64::MAX];
const CONFIGS: [(&str, f64, f64); 4] = [
    ("lr_1e-3_wd_1e-3", 1e-3, 1e-3),
    ("lr_3e-3_wd_1e-3_default", 3e-3, 1e-3),
    ("lr_3e-3_wd_1e-2", 3e-3, 1e-2),
    ("lr_3e-4_wd_1e-2", 3e-4, 1e-2),
];
const INTERVAL: u32 = 1_000;
const PATIENCE: u32 = 5;
const MIN_DELTA: f64 = 1e-4;

fn baseline_ce(split: &DatasetSplit) -> f64 {
    let mut total = 0.0;
    for pattern in PatternId::ALL {
        let mut counts = [0usize; 6];
        let mut n = 0usize;
        for row in &split.train {
            if row.pattern == pattern {
                counts[row.target as usize] += 1;
                n += 1;
            }
        }
        let rows: Vec<_> = split.validation.iter().filter(|row| row.pattern == pattern).collect();
        let denominator = (n + 6) as f64;
        total += rows.iter()
            .map(|row| -((counts[row.target as usize] + 1) as f64 / denominator).ln())
            .sum::<f64>() / rows.len() as f64;
    }
    total / PatternId::ALL.len() as f64
}

fn main() {
    let split = split_dataset(42).expect("fixed HEART-007 validation split");
    println!("protocol,train={},validation={},held_out_accessed=false,seeds={}", split.train.len(), split.validation.len(), SEEDS.len());
    println!("train_only_baseline_validation_ce={:.8}", baseline_ce(&split));
    println!("curve,config,seed,step,train_ce,validation_ce,validation_accuracy");

    let overall_started = Instant::now();
    let mut rankings = Vec::new();
    for (name, learning_rate, weight_decay) in CONFIGS {
        let config_started = Instant::now();
        let config = TrainingConfig::new(learning_rate, weight_decay).unwrap();
        let mut ce_sum = 0.0;
        let mut accuracy_sum = 0.0;

        for seed in SEEDS {
            let mut model = Heart007Model::with_config(seed, config).unwrap();
            let mut best_model = None;
            let mut best_ce = f64::INFINITY;
            let mut best_step = 0;
            let mut stale = 0;
            let mut step = 0;

            while step < MAX_TRAINING_STEPS {
                model.train(&split, INTERVAL).expect("bounded GRU training");
                step += INTERVAL;
                let train = model.evaluate(&split.train);
                let validation = model.evaluate(&split.validation);
                println!(
                    "curve,{name},{seed},{step},{:.8},{:.8},{:.6}",
                    train.cross_entropy, validation.cross_entropy, validation.accuracy
                );
                if validation.cross_entropy < best_ce - MIN_DELTA {
                    best_ce = validation.cross_entropy;
                    best_step = step;
                    best_model = Some(model.clone());
                    stale = 0;
                } else {
                    stale += 1;
                }
                if stale >= PATIENCE { break; }
            }

            let selected = best_model.expect("at least one validation checkpoint");
            let metrics = selected.evaluate(&split.validation);
            println!(
                "seed_result,config={name},seed={seed},best_step={best_step},stopped_at={step},validation_ce={:.8},validation_accuracy={:.6}",
                metrics.cross_entropy, metrics.accuracy
            );
            for pattern in PatternId::ALL {
                let rows: Vec<_> = split.validation.iter().copied()
                    .filter(|row| row.pattern == pattern).collect();
                let per_pattern = selected.evaluate(&rows);
                println!(
                    "validation_pattern,config={name},seed={seed},pattern={pattern:?},ce={:.8},accuracy={:.6}",
                    per_pattern.cross_entropy, per_pattern.accuracy
                );
            }
            ce_sum += metrics.cross_entropy;
            accuracy_sum += metrics.accuracy;
        }

        let mean_ce = ce_sum / SEEDS.len() as f64;
        let mean_accuracy = accuracy_sum / SEEDS.len() as f64;
        println!(
            "config_summary,name={name},learning_rate={learning_rate},weight_decay={weight_decay},mean_validation_ce={mean_ce:.8},mean_validation_accuracy={mean_accuracy:.6},elapsed_ms={}",
            config_started.elapsed().as_millis()
        );
        rankings.push((name, learning_rate, weight_decay, mean_ce, mean_accuracy));
    }

    rankings.sort_by(|left, right| {
        left.3.total_cmp(&right.3).then_with(|| right.4.total_cmp(&left.4))
    });
    println!("validation_ranking,rank,name,learning_rate,weight_decay,mean_ce,mean_accuracy");
    for (index, item) in rankings.iter().enumerate() {
        println!("validation_ranking,{},{},{},{},{:.8},{:.6}", index + 1, item.0, item.1, item.2, item.3, item.4);
    }
    println!("selected_by_validation_only,name={},learning_rate={},weight_decay={},mean_validation_ce={:.8},mean_validation_accuracy={:.6}",
        rankings[0].0, rankings[0].1, rankings[0].2, rankings[0].3, rankings[0].4);
    println!("held_out_accessed=false");
    println!("total_elapsed_ms={}", overall_started.elapsed().as_millis());
}
