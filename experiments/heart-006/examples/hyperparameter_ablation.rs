use heart006_experiment::{
    split_dataset, Heart006Model, PatternId, TrainingConfig, MAX_TRAINING_STEPS,
};
use std::time::Instant;

const SEEDS: [u64; 6] = [0, 1, 7, 42, 2026, u64::MAX];
const REPRESENTATIVE_SEED: u64 = 42;
const EVALUATION_INTERVAL: u32 = 1_000;
const PATIENCE: u32 = 5;
const MIN_DELTA: f64 = 1e-4;

#[derive(Clone, Copy)]
struct Candidate {
    name: &'static str,
    config: TrainingConfig,
}

fn validation_baseline(split: &heart006_experiment::DatasetSplit) -> f64 {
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
        let rows: Vec<_> = split.validation.iter().filter(|r| r.pattern == pattern).collect();
        let denominator = (n + 6) as f64;
        total += rows.iter()
            .map(|r| -((counts[r.target as usize] + 1) as f64 / denominator).ln())
            .sum::<f64>() / rows.len() as f64;
    }
    total / PatternId::ALL.len() as f64
}

fn main() {
    let split = split_dataset(42).expect("fixed deterministic split");
    let candidates = [
        Candidate { name: "baseline_lr1e-2_wd1e-3", config: TrainingConfig::new(1e-2, 1e-3).unwrap() },
        Candidate { name: "lower_lr1e-3_wd1e-3", config: TrainingConfig::new(1e-3, 1e-3).unwrap() },
        Candidate { name: "lower_lr1e-3_wd1e-2", config: TrainingConfig::new(1e-3, 1e-2).unwrap() },
        Candidate { name: "lower_lr3e-4_wd1e-2", config: TrainingConfig::new(3e-4, 1e-2).unwrap() },
    ];

    println!("protocol,train={},validation={},held_out={},seeds={}", split.train.len(), split.validation.len(), split.held_out.len(), SEEDS.len());
    println!("train_only_baseline_validation_ce={:.8}", validation_baseline(&split));
    println!("candidate,seed,best_step,stopped_at,best_validation_ce,best_validation_accuracy");

    let started = Instant::now();
    let mut candidate_means = Vec::new();
    let mut representative_config = None;

    for candidate in candidates {
        let mut ce_sum = 0.0;
        let mut accuracy_sum = 0.0;
        for seed in SEEDS {
            let mut model = Heart006Model::with_config(seed, candidate.config).expect("valid candidate");
            let mut best_model = None;
            let mut best_ce = f64::INFINITY;
            let mut best_step = 0;
            let mut stale = 0;
            let mut step = 0;
            while step < MAX_TRAINING_STEPS {
                model.train(&split, EVALUATION_INTERVAL).expect("bounded training");
                step += EVALUATION_INTERVAL;
                let metrics = model.evaluate(&split.validation);
                if metrics.cross_entropy < best_ce - MIN_DELTA {
                    best_ce = metrics.cross_entropy;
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
            println!("{},{},{},{},{:.8},{:.6}", candidate.name, seed, best_step, step, metrics.cross_entropy, metrics.accuracy);
            ce_sum += metrics.cross_entropy;
            accuracy_sum += metrics.accuracy;
            if seed == REPRESENTATIVE_SEED {
                // Stored only for the currently best candidate after all seeds are aggregated below.
                let _ = selected;
            }
        }
        let mean_ce = ce_sum / SEEDS.len() as f64;
        let mean_accuracy = accuracy_sum / SEEDS.len() as f64;
        println!("candidate_summary,name={},mean_validation_ce={:.8},mean_validation_accuracy={:.6}", candidate.name, mean_ce, mean_accuracy);
        candidate_means.push((candidate, mean_ce, mean_accuracy));
    }

    candidate_means.sort_by(|a, b| a.1.total_cmp(&b.1).then_with(|| b.2.total_cmp(&a.2)));
    let selected = candidate_means[0].0;
    representative_config = Some(selected.config);
    println!("selected_by_validation,name={},mean_validation_ce={:.8},mean_validation_accuracy={:.6}", selected.name, candidate_means[0].1, candidate_means[0].2);

    // One final held-out evaluation, for the predeclared seed 42 and the validation-selected configuration.
    let mut representative = Heart006Model::with_config(REPRESENTATIVE_SEED, representative_config.unwrap()).unwrap();
    let mut best_model = None;
    let mut best_ce = f64::INFINITY;
    let mut stale = 0;
    let mut step = 0;
    while step < MAX_TRAINING_STEPS {
        representative.train(&split, EVALUATION_INTERVAL).unwrap();
        step += EVALUATION_INTERVAL;
        let ce = representative.evaluate(&split.validation).cross_entropy;
        if ce < best_ce - MIN_DELTA {
            best_ce = ce;
            best_model = Some(representative.clone());
            stale = 0;
        } else {
            stale += 1;
        }
        if stale >= PATIENCE { break; }
    }
    let final_model = best_model.unwrap();
    let test = final_model.evaluate(&split.held_out);
    println!("held_out_once,seed={},candidate={},best_step={},cross_entropy={:.8},accuracy={:.6}", REPRESENTATIVE_SEED, selected.name, final_model.training_steps(), test.cross_entropy, test.accuracy);
    for pattern in PatternId::ALL {
        let rows: Vec<_> = split.held_out.iter().copied().filter(|r| r.pattern == pattern).collect();
        let metrics = final_model.evaluate(&rows);
        println!("held_out_pattern_{:?},cross_entropy={:.8},accuracy={:.6}", pattern, metrics.cross_entropy, metrics.accuracy);
    }
    println!("elapsed_ms={}", started.elapsed().as_millis());
}
