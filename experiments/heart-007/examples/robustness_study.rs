use heart006_experiment::{split_dataset, DatasetSplit, PatternId};
use heart007_gru_experiment::{Heart007Model, TrainingConfig, MAX_TRAINING_STEPS};
use std::time::Instant;

// Fixed after the prior validation-only sweep. No re-selection occurs in this study.
const MODEL_SEEDS: [u64; 6] = [0, 1, 7, 42, 2026, u64::MAX];
const SPLIT_SEEDS: [u64; 5] = [13, 77, 2027, 9001, 65535];
const CONFIG: (f64, f64) = (3e-3, 1e-2);
const INTERVAL: u32 = 1_000;
const PATIENCE: u32 = 5;
const MIN_DELTA: f64 = 1e-4;

fn train_only_baseline_ce(split: &DatasetSplit) -> f64 {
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
    let config = TrainingConfig::new(CONFIG.0, CONFIG.1).unwrap();
    println!("protocol=multi_split_validation_robustness,config_lr={},config_wd={},model_seeds={},split_seeds={},held_out_accessed=false",
        CONFIG.0, CONFIG.1, MODEL_SEEDS.len(), SPLIT_SEEDS.len());
    println!("split_seed,model_seed,best_step,stopped_at,validation_ce,validation_accuracy,baseline_ce");
    let started = Instant::now();
    let mut all_ce = Vec::new();
    let mut all_accuracy = Vec::new();

    for split_seed in SPLIT_SEEDS {
        let split = split_dataset(split_seed).expect("deterministic partition");
        let baseline = train_only_baseline_ce(&split);
        let mut split_ce = Vec::new();
        let mut split_accuracy = Vec::new();

        for model_seed in MODEL_SEEDS {
            let mut model = Heart007Model::with_config(model_seed, config).unwrap();
            let mut best_model = None;
            let mut best_ce = f64::INFINITY;
            let mut best_step = 0;
            let mut stale = 0;
            let mut step = 0;

            while step < MAX_TRAINING_STEPS {
                model.train(&split, INTERVAL).expect("bounded training");
                step += INTERVAL;
                let validation = model.evaluate(&split.validation);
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
            println!("{split_seed},{model_seed},{best_step},{step},{:.8},{:.6},{baseline:.8}",
                metrics.cross_entropy, metrics.accuracy);
            split_ce.push(metrics.cross_entropy);
            split_accuracy.push(metrics.accuracy);
            all_ce.push(metrics.cross_entropy);
            all_accuracy.push(metrics.accuracy);
        }

        let mean_ce = split_ce.iter().sum::<f64>() / split_ce.len() as f64;
        let mean_accuracy = split_accuracy.iter().sum::<f64>() / split_accuracy.len() as f64;
        println!("split_summary,seed={split_seed},mean_validation_ce={mean_ce:.8},mean_validation_accuracy={mean_accuracy:.6},baseline_ce={baseline:.8}");
    }

    let mean_ce = all_ce.iter().sum::<f64>() / all_ce.len() as f64;
    let mean_accuracy = all_accuracy.iter().sum::<f64>() / all_accuracy.len() as f64;
    let min_ce = all_ce.iter().copied().fold(f64::INFINITY, f64::min);
    let max_ce = all_ce.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    println!("overall_summary,runs={},mean_validation_ce={mean_ce:.8},mean_validation_accuracy={mean_accuracy:.6},min_validation_ce={min_ce:.8},max_validation_ce={max_ce:.8},elapsed_ms={}",
        all_ce.len(), started.elapsed().as_millis());
    println!("held_out_accessed=false");
    println!("interpretation=partition_sensitivity_only; same_finite_synthetic_corpus; not_an_independent_generalization_test");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn protocol_uses_a_frozen_single_configuration_and_distinct_split_seeds() {
        assert_eq!(CONFIG, (3e-3, 1e-2));
        let mut sorted = SPLIT_SEEDS.to_vec();
        sorted.sort_unstable();
        sorted.dedup();
        assert_eq!(sorted.len(), SPLIT_SEEDS.len());
        assert_eq!(MODEL_SEEDS.len(), 6);
    }

    #[test]
    fn split_seeds_change_partition_membership_without_changing_corpus_size() {
        let first = split_dataset(SPLIT_SEEDS[0]).unwrap();
        let second = split_dataset(SPLIT_SEEDS[1]).unwrap();
        assert_eq!((first.train.len(), first.validation.len(), first.held_out.len()), (390, 96, 162));
        assert_eq!((second.train.len(), second.validation.len(), second.held_out.len()), (390, 96, 162));
        assert_ne!(first.train, second.train);
    }
}
