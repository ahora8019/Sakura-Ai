use heart005_experiment::{
    evaluate_temperature, fit_temperature, split_dataset, split_validation_for_calibration,
    EarlyStopping, Example, Heart005Model, PatternId, MAX_TRAINING_STEPS, SELECTED_WEIGHT_DECAY,
    VOCABULARY_SIZE,
};
use std::collections::BTreeMap;
use std::time::Instant;

const SEEDS: [u64; 6] = [0, 1, 7, 42, 2026, u64::MAX];
const REPRESENTATIVE_SEED: u64 = 42;
const EVALUATION_INTERVAL: u32 = 1_000;
const PATIENCE: u32 = 5;
const MIN_DELTA: f64 = 1e-4;

fn confusion_for_pattern<F>(rows: &[Example], pattern: PatternId, predict: F) -> Vec<Vec<usize>>
where
    F: Fn(Example) -> u8,
{
    let mut matrix = vec![vec![0; VOCABULARY_SIZE]; VOCABULARY_SIZE];
    for row in rows.iter().filter(|row| row.pattern == pattern) {
        matrix[row.target as usize][predict(*row) as usize] += 1;
    }
    matrix
}

fn print_matrix(label: &str, matrix: &[Vec<usize>]) {
    println!("{label},rows=true_classes,columns=predicted_classes");
    for (class, row) in matrix.iter().enumerate() {
        println!("matrix_row,{label},{class},{row:?}");
    }
}

fn print_confidence_diagnostics(
    model: &Heart005Model,
    rows: &[Example],
    temperature: f64,
    label: &str,
) {
    let mut bins = [(0usize, 0.0_f64, 0usize); 10];
    let mut correct = 0usize;
    let mut mean_entropy = 0.0;
    let mut mean_target_probability = 0.0;
    let mut mean_error_margin = 0.0;
    for row in rows {
        let probabilities = model
            .probabilities_at_temperature(*row, temperature)
            .expect("valid diagnostic temperature");
        let (predicted, confidence) = probabilities
            .iter()
            .enumerate()
            .max_by(|a, b| a.1.total_cmp(b.1))
            .map(|(index, probability)| (index, *probability))
            .expect("non-empty vocabulary");
        let target_probability = probabilities[row.target as usize];
        let is_correct = predicted == row.target as usize;
        correct += usize::from(is_correct);
        let bin = ((confidence * 10.0) as usize).min(9);
        bins[bin].0 += 1;
        bins[bin].1 += confidence;
        bins[bin].2 += usize::from(is_correct);
        mean_target_probability += target_probability;
        mean_error_margin += confidence - target_probability;
        mean_entropy -= probabilities
            .iter()
            .map(|p| if *p > 0.0 { p * p.ln() } else { 0.0 })
            .sum::<f64>();
    }
    let count = rows.len() as f64;
    println!(
        "confidence_summary,{label},temperature={temperature:.8},accuracy={:.6},mean_target_probability={:.6},mean_top1_minus_target={:.6},mean_entropy={:.6}",
        correct as f64 / count,
        mean_target_probability / count,
        mean_error_margin / count,
        mean_entropy / count
    );
    for (index, (n, confidence_sum, correct_count)) in bins.iter().enumerate() {
        if *n > 0 {
            println!(
                "confidence_bin,{label},{:.1}-{:.1},count={},mean_confidence={:.6},accuracy={:.6}",
                index as f64 / 10.0,
                (index + 1) as f64 / 10.0,
                n,
                confidence_sum / *n as f64,
                *correct_count as f64 / *n as f64
            );
        }
    }
}

fn main() {
    let started = Instant::now();
    let split = split_dataset(42).expect("deterministic train/validation/test split");
    let partitions = split_validation_for_calibration(&split).expect("validation partitions");
    println!(
        "protocol,train={},selection={},calibration={},held_out={},seeds={}",
        split.train.len(),
        partitions.early_stopping.len(),
        partitions.calibration.len(),
        split.held_out.len(),
        SEEDS.len()
    );
    println!("seed_stability,seed,best_step,stopped_at,validation_ce,validation_accuracy");

    let mut representative: Option<(Heart005Model, f64, u32)> = None;
    for seed in SEEDS {
        let mut selection_split = split.clone();
        selection_split.validation = partitions.early_stopping.clone();
        let mut model = Heart005Model::new(seed).expect("valid model");
        let mut stopping = EarlyStopping::new(PATIENCE, MIN_DELTA).expect("valid policy");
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
                .expect("valid validation observation");
            if stopping.should_stop() {
                break;
            }
        }
        let best_step = stopping.best_step().expect("best step");
        let best_model = stopping.best_value().expect("best model snapshot").clone();
        let metrics = best_model.evaluate_validation(&selection_split);
        println!(
            "seed_stability,{seed},{best_step},{step},{:.8},{:.6}",
            metrics.validation_cross_entropy, metrics.validation_accuracy
        );
        if seed == REPRESENTATIVE_SEED {
            let fitted = fit_temperature(&best_model, &partitions.calibration)
                .expect("fit temperature on calibration partition only");
            representative = Some((best_model, fitted.temperature, best_step));
        }
    }

    let (model, temperature, best_step) = representative.expect("representative seed 42");
    // This is a supplemental diagnostic of the already predeclared seed-42 test run.
    // Test results are reported only; they do not select a model, seed, or hyperparameter.
    let evaluation = model.evaluate(&split);
    println!(
        "held_out_overall,seed={REPRESENTATIVE_SEED},best_step={best_step},ce={:.8},accuracy={:.6},errors={}",
        evaluation.held_out_cross_entropy,
        evaluation.held_out_accuracy,
        evaluation.incorrect_examples.len()
    );
    for (index, metric) in evaluation.per_pattern.iter().enumerate() {
        println!(
            "held_out_pattern,{:?},train_ce={:.8},test_ce={:.8},test_accuracy={:.6}",
            PatternId::ALL[index],
            metric.training_cross_entropy,
            metric.held_out_cross_entropy,
            metric.held_out_accuracy
        );
    }

    println!("confusion_matrix,global,rows=true_classes,columns=predicted_classes");
    for (class, row) in evaluation.confusion_matrix.iter().enumerate() {
        println!("matrix_row,global,{class},{row:?}");
    }
    for pattern in PatternId::ALL {
        let matrix = confusion_for_pattern(&split.held_out, pattern, |row| model.predict(row));
        print_matrix(&format!("pattern_{pattern:?}"), &matrix);
    }

    let mut clusters: BTreeMap<(u8, u8), Vec<_>> = BTreeMap::new();
    for error in &evaluation.incorrect_examples {
        clusters
            .entry((error.expected, error.predicted))
            .or_default()
            .push(*error);
    }
    println!("error_cluster,pattern,expected,predicted,count,examples_xyz");
    for ((expected, predicted), errors) in &clusters {
        for pattern in PatternId::ALL {
            let matching: Vec<_> = errors
                .iter()
                .filter(|error| error.pattern == pattern)
                .collect();
            if !matching.is_empty() {
                let examples = matching
                    .iter()
                    .map(|error| format!("{}{}{}", error.x, error.y, error.z))
                    .collect::<Vec<_>>()
                    .join(";");
                println!(
                    "error_cluster,{pattern:?},{expected},{predicted},{},{}",
                    matching.len(),
                    examples
                );
            }
        }
    }

    println!("misclassified_examples,pattern,x,y,z,expected,predicted,top1_confidence,target_probability,margin,entropy");
    for error in &evaluation.incorrect_examples {
        let row = split
            .held_out
            .iter()
            .find(|row| {
                row.pattern == error.pattern
                    && row.x == error.x
                    && row.y == error.y
                    && row.z == error.z
                    && row.target == error.expected
            })
            .expect("error row exists");
        let probabilities = model
            .probabilities_at_temperature(*row, 1.0)
            .expect("raw probabilities");
        let (predicted, confidence) = probabilities
            .iter()
            .enumerate()
            .max_by(|a, b| a.1.total_cmp(b.1))
            .map(|(index, probability)| (index, *probability))
            .expect("non-empty vocabulary");
        let entropy = -probabilities
            .iter()
            .map(|p| if *p > 0.0 { p * p.ln() } else { 0.0 })
            .sum::<f64>();
        println!(
            "error,{:?},{},{},{},{},{},{:.6},{:.6},{:.6},{:.6}",
            error.pattern,
            error.x,
            error.y,
            error.z,
            error.expected,
            predicted,
            confidence,
            probabilities[error.expected as usize],
            confidence - probabilities[error.expected as usize],
            entropy
        );
    }

    print_confidence_diagnostics(&model, &split.held_out, 1.0, "raw");
    print_confidence_diagnostics(&model, &split.held_out, temperature, "temperature_scaled");
    let calibration = evaluate_temperature(&model, &split.held_out, temperature)
        .expect("held-out calibration metrics");
    println!(
        "held_out_calibration,temperature={temperature:.8},nll_before={:.8},nll_after={:.8},brier_before={:.8},brier_after={:.8},ece_before={:.8},ece_after={:.8},accuracy_before={:.6},accuracy_after={:.6}",
        calibration.before_cross_entropy,
        calibration.after_cross_entropy,
        calibration.before_brier_score,
        calibration.after_brier_score,
        calibration.before_ece,
        calibration.after_ece,
        calibration.accuracy,
        calibration.accuracy_after_scaling
    );
    println!("runtime,elapsed_ms={}", started.elapsed().as_millis());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn confusion_matrix_counts_only_the_requested_pattern_and_preserves_totals() {
        let rows = vec![
            Example {
                pattern: PatternId::ModularSum,
                x: 0,
                y: 0,
                z: 0,
                target: 0,
            },
            Example {
                pattern: PatternId::ModularSum,
                x: 0,
                y: 0,
                z: 1,
                target: 1,
            },
            Example {
                pattern: PatternId::FoldedXor,
                x: 0,
                y: 0,
                z: 1,
                target: 1,
            },
        ];
        let matrix =
            confusion_for_pattern(
                &rows,
                PatternId::ModularSum,
                |row| {
                    if row.z == 0 {
                        0
                    } else {
                        2
                    }
                },
            );
        assert_eq!(matrix[0][0], 1);
        assert_eq!(matrix[1][2], 1);
        assert_eq!(matrix.iter().flatten().sum::<usize>(), 2);
    }

    #[test]
    fn confidence_bucket_places_exact_one_in_last_bin() {
        let confidence = 1.0_f64;
        let bin = ((confidence * 10.0) as usize).min(9);
        assert_eq!(bin, 9);
    }
}

// Consolidated diagnostics: validation stability, error structure, and confidence.
