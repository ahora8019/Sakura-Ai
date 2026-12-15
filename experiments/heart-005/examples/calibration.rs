use heart005_experiment::{
    evaluate_temperature, fit_temperature, split_dataset, split_validation_for_calibration,
    EarlyStopping, Heart005Model, MAX_TRAINING_STEPS, SELECTED_WEIGHT_DECAY,
};
use std::time::Instant;

const SEEDS: [u64; 6] = [0, 1, 7, 42, 2026, u64::MAX];
const REPRESENTATIVE_SEED: u64 = 42;
const EVALUATION_INTERVAL: u32 = 1_000;
const PATIENCE: u32 = 5;
const MIN_DELTA: f64 = 1e-4;

fn main() {
    let split = split_dataset(42).expect("deterministic dataset split");
    let partitions =
        split_validation_for_calibration(&split).expect("stratified validation partitions");
    println!(
        "partition,train={},selection={},calibration={},held_out={}",
        split.train.len(),
        partitions.early_stopping.len(),
        partitions.calibration.len(),
        split.held_out.len()
    );
    println!("calibration,seed,temperature,before_nll,after_nll,before_brier,after_brier,before_ece,after_ece,accuracy");
    let started = Instant::now();
    let mut representative: Option<(Heart005Model, f64, u32)> = None;
    let mut mean_temp = 0.0;
    let mut mean_nll_before = 0.0;
    let mut mean_nll_after = 0.0;
    let mut mean_brier_before = 0.0;
    let mut mean_brier_after = 0.0;
    let mut mean_ece_before = 0.0;
    let mut mean_ece_after = 0.0;

    for seed in SEEDS {
        let mut selection_split = split.clone();
        selection_split.validation = partitions.early_stopping.clone();
        let mut model = Heart005Model::new(seed).expect("model");
        let mut stopping = EarlyStopping::new(PATIENCE, MIN_DELTA).expect("policy");
        let mut step = 0;
        while step < MAX_TRAINING_STEPS {
            model
                .train_with_weight_decay(
                    &selection_split,
                    EVALUATION_INTERVAL,
                    SELECTED_WEIGHT_DECAY,
                )
                .expect("bounded training");
            step += EVALUATION_INTERVAL;
            let metrics = model.evaluate_validation(&selection_split);
            stopping
                .observe(step, metrics.validation_cross_entropy, model.clone())
                .expect("valid observation");
            if stopping.should_stop() {
                break;
            }
        }
        let best_step = stopping.best_step().expect("best step");
        let best_model = stopping.best_value().expect("best snapshot").clone();
        let fitted =
            fit_temperature(&best_model, &partitions.calibration).expect("calibration fit");
        println!(
            "calibration,{seed},{:.8},{:.8},{:.8},{:.8},{:.8},{:.8},{:.8},{:.6}",
            fitted.temperature,
            fitted.before_cross_entropy,
            fitted.after_cross_entropy,
            fitted.before_brier_score,
            fitted.after_brier_score,
            fitted.before_ece,
            fitted.after_ece,
            fitted.accuracy
        );
        mean_temp += fitted.temperature;
        mean_nll_before += fitted.before_cross_entropy;
        mean_nll_after += fitted.after_cross_entropy;
        mean_brier_before += fitted.before_brier_score;
        mean_brier_after += fitted.after_brier_score;
        mean_ece_before += fitted.before_ece;
        mean_ece_after += fitted.after_ece;
        if seed == REPRESENTATIVE_SEED {
            representative = Some((best_model, fitted.temperature, best_step));
        }
    }

    let n = SEEDS.len() as f64;
    println!("six_seed_mean,temperature={:.8},nll_before={:.8},nll_after={:.8},brier_before={:.8},brier_after={:.8},ece_before={:.8},ece_after={:.8}",
        mean_temp/n, mean_nll_before/n, mean_nll_after/n, mean_brier_before/n,
        mean_brier_after/n, mean_ece_before/n, mean_ece_after/n);

    let (selected, temperature, best_step) = representative.expect("seed 42 result");
    // Final test is evaluated once; its labels are never used to fit temperature.
    let test =
        evaluate_temperature(&selected, &split.held_out, temperature).expect("test diagnostics");
    println!("final_test,seed={REPRESENTATIVE_SEED},best_step={best_step},temperature={temperature:.8},nll_before={:.8},nll_after={:.8},brier_before={:.8},brier_after={:.8},ece_before={:.8},ece_after={:.8},accuracy={:.6},accuracy_after={:.6}",
        test.before_cross_entropy, test.after_cross_entropy, test.before_brier_score,
        test.after_brier_score, test.before_ece, test.after_ece, test.accuracy,
        test.accuracy_after_scaling);
    println!("runtime,elapsed_ms={}", started.elapsed().as_millis());
}
