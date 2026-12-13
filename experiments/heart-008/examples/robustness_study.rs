use heart008_benchmark::{generate_partition, Example, Heart008Model, Task, TrainingConfig, OUTPUT_CLASSES};
use std::time::Instant;

// Preregistered robustness protocol: three independent train/validation partitions
// crossed with three fixed initialization seeds. The final_test field is never read.
const SPLIT_SEEDS: [u64; 3] = [13, 77, 2027];
const INIT_SEEDS: [u64; 3] = [0, 42, 2026];
const BATCH_SIZE: usize = 32;
const MAX_STEPS: u64 = 30_000;
const EVALUATE_EVERY: u64 = 500;
const PATIENCE: usize = 8;
const LEARNING_RATE: f64 = 3e-3;
const WEIGHT_DECAY: f64 = 1e-2;

#[derive(Clone, Copy, Default)]
struct Aggregate {
    loss: f64,
    accuracy: f64,
    runs: usize,
}

impl Aggregate {
    fn add(&mut self, loss: f64, accuracy: f64) {
        self.loss += loss;
        self.accuracy += accuracy;
        self.runs += 1;
    }

    fn mean(self) -> (f64, f64) {
        (self.loss / self.runs as f64, self.accuracy / self.runs as f64)
    }
}

fn metrics(model: &Heart008Model, rows: &[Example]) -> (f64, f64) {
    let result = model.evaluate(rows).expect("non-empty validation slice");
    (result.cross_entropy, result.accuracy)
}

fn train_one(
    seed: u64,
    train: &[Example],
    validation: &[Example],
    config: TrainingConfig,
) -> (Heart008Model, f64, u64) {
    let mut model = Heart008Model::with_config(seed, config).expect("valid configuration");
    let mut best_model = model.clone();
    let (mut best_loss, _) = metrics(&model, validation);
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
        let batch: Vec<Example> = order[cursor..cursor + BATCH_SIZE]
            .iter()
            .map(|&index| train[index].clone())
            .collect();
        model.train_batch(&batch).expect("bounded batch update");
        cursor += BATCH_SIZE;

        if model.training_steps().is_multiple_of(EVALUATE_EVERY) {
            let (loss, _) = metrics(&model, validation);
            if loss + 1e-5 < best_loss {
                best_loss = loss;
                best_model = model.clone();
                stale = 0;
            } else {
                stale += 1;
                if stale >= PATIENCE {
                    break;
                }
            }
        }
    }

    let selected_steps = best_model.training_steps();
    (best_model, best_loss, selected_steps)
}

fn main() {
    let started = Instant::now();
    let config = TrainingConfig::new(LEARNING_RATE, WEIGHT_DECAY, MAX_STEPS)
        .expect("pre-registered training configuration");
    let mut overall = Aggregate::default();
    let mut task_totals = [Aggregate::default(); 3];

    println!(
        "study=heart008-multisplit-v1 split_seeds={SPLIT_SEEDS:?} init_seeds={INIT_SEEDS:?}          lr={LEARNING_RATE} wd={WEIGHT_DECAY} max_steps={MAX_STEPS} final_test_accessed=false"
    );

    for split_seed in SPLIT_SEEDS {
        let (partition, manifest) =
            generate_partition(split_seed).expect("deterministic split generation");
        let train = &partition.train;
        let validation = &partition.validation;
        println!(
            "split={split_seed} train_count={} validation_count={} train_digest={:016x}              validation_digest={:016x} final_test_accessed=false",
            manifest.train_count,
            manifest.validation_count,
            manifest.train_digest,
            manifest.validation_digest
        );

        let mut split = Aggregate::default();
        for init_seed in INIT_SEEDS {
            let (model, selected_loss, selected_steps) =
                train_one(init_seed, train, validation, config);
            let (_, accuracy) = metrics(&model, validation);
            split.add(selected_loss, accuracy);
            overall.add(selected_loss, accuracy);
            println!(
                "run split={split_seed} init={init_seed} params={} selected_steps={}                  validation_ce={selected_loss:.6} validation_accuracy={accuracy:.4}",
                model.parameter_count(),
                selected_steps
            );

            for task in Task::ALL {
                let rows: Vec<Example> = validation
                    .iter()
                    .filter(|row| row.task == task)
                    .cloned()
                    .collect();
                let (loss, task_accuracy) = metrics(&model, &rows);
                task_totals[task as usize].add(loss, task_accuracy);
                println!(
                    "task split={split_seed} init={init_seed} task={task:?} n={}                      validation_ce={loss:.6} validation_accuracy={task_accuracy:.4}",
                    rows.len()
                );
            }
        }
        let (mean_loss, mean_accuracy) = split.mean();
        println!(
            "split_summary split={split_seed} runs={} mean_validation_ce={mean_loss:.6}              mean_validation_accuracy={mean_accuracy:.4}",
            split.runs
        );
    }

    let (mean_loss, mean_accuracy) = overall.mean();
    println!(
        "overall_summary runs={} mean_validation_ce={mean_loss:.6}          mean_validation_accuracy={mean_accuracy:.4}",
        overall.runs
    );
    for task in Task::ALL {
        let (loss, accuracy) = task_totals[task as usize].mean();
        println!(
            "overall_task_summary task={task:?} runs={} mean_validation_ce={loss:.6}              mean_validation_accuracy={accuracy:.4}",
            task_totals[task as usize].runs
        );
    }
    println!(
        "training_wall_seconds={:.3} final_test_accessed=false",
        started.elapsed().as_secs_f64()
    );
}

struct SplitMix64(u64);
impl SplitMix64 {
    fn new(seed: u64) -> Self {
        Self(seed ^ 0xA076_1D64_78BD_642F)
    }

    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
}
