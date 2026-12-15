use heart008_benchmark::{generate_partition, Example, Heart008Model, Task, TrainingConfig, MAX_SEQUENCE_LEN, MIN_SEQUENCE_LEN, OUTPUT_CLASSES, VOCAB_SIZE};
use std::time::Instant;

const SEEDS: [u64; 6] = [0, 1, 7, 42, 2026, u64::MAX];
const BATCH_SIZE: usize = 32;
const MAX_STEPS: u64 = 30_000;
const EVALUATE_EVERY: u64 = 500;
const PATIENCE: usize = 8;
const LEARNING_RATE: f64 = 3e-3;
const WEIGHT_DECAY: f64 = 1e-2;

#[derive(Clone, Copy)]
struct Score { loss: f64, accuracy: f64, count: usize }

fn score(model: &Heart008Model, rows: &[Example]) -> Score {
    let metrics = model.evaluate(rows).expect("non-empty evaluation partition");
    Score { loss: metrics.cross_entropy, accuracy: metrics.accuracy, count: rows.len() }
}

fn majority_baseline(train: &[Example], rows: &[Example]) -> Score {
    let mut counts = [[0usize; OUTPUT_CLASSES as usize]; 3];
    for row in train { counts[row.task as usize][row.target as usize] += 1; }
    let mut loss = 0.0;
    let mut correct = 0usize;
    for row in rows {
        let task_counts = counts[row.task as usize];
        let total: usize = task_counts.iter().sum();
        let probability = (task_counts[row.target as usize] as f64 + 1.0)
            / (total as f64 + OUTPUT_CLASSES as f64);
        loss -= probability.ln();
        let prediction = task_counts.iter().enumerate()
            .max_by_key(|(_, count)| *count).map(|(index, _)| index as u8).unwrap_or(0);
        correct += usize::from(prediction == row.target);
    }
    Score { loss: loss / rows.len() as f64, accuracy: correct as f64 / rows.len() as f64, count: rows.len() }
}

struct CentroidBaseline { centers: Vec<Vec<[f64; VOCAB_SIZE as usize]>> }

impl CentroidBaseline {
    fn fit(rows: &[Example]) -> Self {
        let mut sums = vec![vec![[0.0; VOCAB_SIZE as usize]; OUTPUT_CLASSES as usize]; 3];
        let mut counts = vec![vec![0usize; OUTPUT_CLASSES as usize]; 3];
        for row in rows {
            let task = row.task as usize;
            let class = row.target as usize;
            counts[task][class] += 1;
            for &token in &row.symbols { sums[task][class][token as usize] += 1.0; }
        }
        let centers = sums.into_iter().enumerate().map(|(task, classes)| {
            classes.into_iter().enumerate().map(|(class, mut vector)| {
                let denominator = counts[task][class].max(1) as f64;
                for value in &mut vector { *value /= denominator; }
                vector
            }).collect()
        }).collect();
        Self { centers }
    }

    fn predict(&self, row: &Example) -> u8 {
        let mut histogram = [0.0; VOCAB_SIZE as usize];
        for &token in &row.symbols { histogram[token as usize] += 1.0; }
        let length = row.symbols.len() as f64;
        for value in &mut histogram { *value /= length; }
        self.centers[row.task as usize].iter().enumerate().min_by(|(_, left), (_, right)| {
            let distance = |center: &[f64; VOCAB_SIZE as usize]| center.iter().zip(histogram)
                .map(|(a, b)| (a - b) * (a - b)).sum::<f64>();
            distance(left).total_cmp(&distance(right))
        }).map(|(class, _)| class as u8).unwrap_or(0)
    }

    fn evaluate(&self, rows: &[Example]) -> Score {
        let correct = rows.iter().filter(|row| self.predict(row) == row.target).count();
        let accuracy = correct as f64 / rows.len() as f64;
        // A deterministic hard classifier is reported with accuracy only; CE is not defined
        // without an explicitly calibrated probability distribution.
        Score { loss: f64::NAN, accuracy, count: rows.len() }
    }
}

struct SplitMix64(u64);
impl SplitMix64 {
    fn new(seed: u64) -> Self { Self(seed ^ 0xA076_1D64_78BD_642F) }
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
}

fn evaluate_slices(model: &Heart008Model, rows: &[Example], label: &str) {
    for task in Task::ALL {
        let subset: Vec<_> = rows.iter().filter(|row| row.task == task).cloned().collect();
        let value = score(model, &subset);
        println!("slice={label} task={task:?} n={} ce={:.6} acc={:.4}", value.count, value.loss, value.accuracy);
    }
    for length in MIN_SEQUENCE_LEN..=MAX_SEQUENCE_LEN {
        let subset: Vec<_> = rows.iter().filter(|row| row.symbols.len() == length).cloned().collect();
        let value = score(model, &subset);
        println!("slice={label} length={length} n={} ce={:.6} acc={:.4}", value.count, value.loss, value.accuracy);
    }
}

fn train_one(seed: u64, train: &[Example], validation: &[Example], config: TrainingConfig) -> (Heart008Model, Score, u64) {
    let mut model = Heart008Model::with_config(seed, config).expect("valid training configuration");
    let mut best_model = model.clone();
    let mut best = score(&model, validation);
    let mut stale = 0usize;
    let mut rng = SplitMix64::new(seed ^ 0xE703_7ED1_A0B4_28DB);
    let mut order: Vec<usize> = (0..train.len()).collect();
    let mut cursor = 0usize;

    while model.training_steps() < MAX_STEPS {
        if cursor + BATCH_SIZE > order.len() {
            for index in (1..order.len()).rev() {
                let swap = (rng.next() as usize) % (index + 1);
                order.swap(index, swap);
            }
            cursor = 0;
        }
        let batch: Vec<Example> = order[cursor..cursor + BATCH_SIZE].iter()
            .map(|&index| train[index].clone()).collect();
        model.train_batch(&batch).expect("bounded batch update");
        cursor += BATCH_SIZE;

        if model.training_steps().is_multiple_of(EVALUATE_EVERY) {
            let current = score(&model, validation);
            if current.loss + 1e-5 < best.loss {
                best = current;
                best_model = model.clone();
                stale = 0;
            } else {
                stale += 1;
                if stale >= PATIENCE { break; }
            }
        }
    }
    let selected_steps = best_model.training_steps();
    (best_model, best, selected_steps)
}

fn main() {
    let started = Instant::now();
    let (data, manifest) = generate_partition(20261213).expect("benchmark generation");
    println!("benchmark=heart008-v1 generator={} train={} validation={} final_test_accessed=false", manifest.generator_version, manifest.train_count, manifest.validation_count);
    println!("train_digest={:016x} validation_digest={:016x}", manifest.train_digest, manifest.validation_digest);

    let config = TrainingConfig::new(LEARNING_RATE, WEIGHT_DECAY, MAX_STEPS).unwrap();
    let majority = majority_baseline(&data.train, &data.validation);
    let centroid = CentroidBaseline::fit(&data.train);
    let centroid_score = centroid.evaluate(&data.validation);
    println!("baseline=task_class_frequency train_only=true validation_ce={:.6} validation_accuracy={:.4}", majority.loss, majority.accuracy);
    println!("baseline=task_token_histogram_nearest_centroid train_only=true validation_ce=not_applicable validation_accuracy={:.4}", centroid_score.accuracy);

    let mut aggregate_loss = 0.0;
    let mut aggregate_accuracy = 0.0;
    for seed in SEEDS {
        let (model, validation_score, steps) = train_one(seed, &data.train, &data.validation, config);
        aggregate_loss += validation_score.loss;
        aggregate_accuracy += validation_score.accuracy;
        let train_score = score(&model, &data.train);
        println!("seed={seed} params={} selected_steps={} train_ce={:.6} train_accuracy={:.4} validation_ce={:.6} validation_accuracy={:.4}", model.parameter_count(), steps, train_score.loss, train_score.accuracy, validation_score.loss, validation_score.accuracy);
        evaluate_slices(&model, &data.train, "train");
        evaluate_slices(&model, &data.validation, "validation");
    }
    let count = SEEDS.len() as f64;
    println!("summary= six_seed_mean_validation_ce={:.6} six_seed_mean_validation_accuracy={:.4} majority_baseline_ce={:.6} majority_baseline_accuracy={:.4} centroid_baseline_accuracy={:.4}", aggregate_loss / count, aggregate_accuracy / count, majority.loss, majority.accuracy, centroid_score.accuracy);
    println!("training_wall_seconds={:.3} final_test_accessed=false", started.elapsed().as_secs_f64());
}
