use heart008_benchmark::{generate_disjoint_partitions, Example, Heart008Model, Task, TrainingConfig, MAX_SEQUENCE_LEN, MIN_SEQUENCE_LEN};
use std::collections::HashSet;
use std::time::Instant;

fn sequence_overlap(left: &[Example], right: &[Example]) -> usize {
    let left_sequences: HashSet<(Task, Vec<u8>)> = left
        .iter()
        .map(|row| (row.task, row.symbols.clone()))
        .collect();
    let right_sequences: HashSet<(Task, Vec<u8>)> = right
        .iter()
        .map(|row| (row.task, row.symbols.clone()))
        .collect();
    left_sequences.intersection(&right_sequences).count()
}

#[cfg(test)]
mod tests {
    use super::sequence_overlap;
    use heart008_benchmark::{Example, Heart008Model, Task, MAX_SEQUENCE_LEN, MIN_SEQUENCE_LEN};

    fn row(id: u64, task: Task, symbols: &[u8]) -> Example {
        Example { sample_id: id, task, symbols: symbols.to_vec(), target: task.target(symbols).unwrap() }
    }

    #[test]
    fn overlap_counts_unique_task_sequence_pairs_not_sample_ids() {
        let left = vec![row(1, Task::ModularSum8, &[1, 2, 3]), row(2, Task::ModularSum8, &[4, 5, 6])];
        let right = vec![row(99, Task::ModularSum8, &[1, 2, 3]), row(3, Task::AlternatingChecksum8, &[1, 2, 3])];
        assert_eq!(sequence_overlap(&left, &right), 1);
    }

    #[test]
    fn robustness_protocol_uses_six_distinct_initialization_seeds() {
        let unique: std::collections::HashSet<u64> =
            super::INIT_SEEDS.into_iter().collect();
        assert_eq!(super::INIT_SEEDS.len(), 6);
        assert_eq!(unique.len(), 6);
    }

    #[test]
    fn minibatch_order_is_deterministic_and_independent_of_initialization_seed() {
        let first = super::batch_order(77, 512);
        let repeated = super::batch_order(77, 512);
        let other_split = super::batch_order(2027, 512);
        assert_eq!(first, repeated);
        assert_ne!(first, other_split);
    }

    #[test]
    fn task_length_metrics_cover_all_non_empty_task_length_slices() {
        let rows: Vec<Example> = Task::ALL
            .into_iter()
            .flat_map(|task| {
                (MIN_SEQUENCE_LEN..=MAX_SEQUENCE_LEN).map(move |length| {
                    let symbols = vec![1; length];
                    Example {
                        sample_id: (task as u64) * 100 + length as u64,
                        task,
                        target: task.target(&symbols).unwrap(),
                        symbols,
                    }
                })
            })
            .collect();
        let model = Heart008Model::new(123).unwrap();
        let slices = super::task_length_metrics(&model, &rows);
        assert_eq!(slices.len(), 3 * (MAX_SEQUENCE_LEN - MIN_SEQUENCE_LEN + 1));
        assert!(slices.iter().all(|(_, _, count, loss, accuracy)| {
            *count == 1 && loss.is_finite() && (0.0..=1.0).contains(accuracy)
        }));
    }

    #[test]
    fn overlap_is_zero_for_disjoint_sequences() {
        let left = vec![row(1, Task::ModularSum8, &[1, 2, 3])];
        let right = vec![row(2, Task::ModularSum8, &[3, 2, 1])];
        assert_eq!(sequence_overlap(&left, &right), 0);
    }
}

// Preregistered robustness protocol: three independent train/validation partitions
// crossed with three fixed initialization seeds. The final_test field is never read.
const SPLIT_SEEDS: [u64; 3] = [13, 77, 2027];
const INIT_SEEDS: [u64; 6] = [0, 1, 7, 42, 2026, u64::MAX];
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

fn task_length_metrics(
    model: &Heart008Model,
    rows: &[Example],
) -> Vec<(Task, usize, usize, f64, f64)> {
    let mut slices = Vec::new();
    for task in Task::ALL {
        for length in MIN_SEQUENCE_LEN..=MAX_SEQUENCE_LEN {
            let group: Vec<Example> = rows
                .iter()
                .filter(|row| row.task == task && row.symbols.len() == length)
                .cloned()
                .collect();
            if !group.is_empty() {
                let (loss, accuracy) = metrics(model, &group);
                slices.push((task, length, group.len(), loss, accuracy));
            }
        }
    }
    slices
}

fn train_one(
    initialization_seed: u64,
    batch_order_seed: u64,
    train: &[Example],
    validation: &[Example],
    config: TrainingConfig,
) -> (Heart008Model, f64, u64) {
    let mut model = Heart008Model::with_config(initialization_seed, config).expect("valid configuration");
    let mut best_model = model.clone();
    let (mut best_loss, _) = metrics(&model, validation);
    let mut stale = 0usize;
    let mut rng = SplitMix64::new(batch_order_seed ^ 0x5899_65CC_7537_4CC3);
    let mut order = batch_order(batch_order_seed, train.len());
    let mut cursor = 0usize;

    while model.training_steps() < MAX_STEPS {
        if cursor + BATCH_SIZE > order.len() {
            shuffle_indices(&mut order, &mut rng);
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
    let mut prior_splits: Vec<(u64, Vec<Example>, Vec<Example>)> = Vec::new();

    println!(
        "study=heart008-multisplit-v1 split_seeds={SPLIT_SEEDS:?} init_seeds={INIT_SEEDS:?}          lr={LEARNING_RATE} wd={WEIGHT_DECAY} max_steps={MAX_STEPS} final_test_accessed=false"
    );

    let partitions = generate_disjoint_partitions(&SPLIT_SEEDS)
        .expect("deterministic globally disjoint split generation");
    for (split_seed, (partition, manifest)) in SPLIT_SEEDS.into_iter().zip(partitions) {
        let train = &partition.train;
        let validation = &partition.validation;
        for (prior_seed, prior_train, prior_validation) in &prior_splits {
            let train_overlap = sequence_overlap(prior_train, train);
            let validation_overlap = sequence_overlap(prior_validation, validation);
            let cross_overlap = sequence_overlap(prior_train, validation)
                + sequence_overlap(prior_validation, train);
            println!(
                "split_overlap prior_split={prior_seed} current_split={split_seed} train_train={train_overlap} validation_validation={validation_overlap} train_validation_both_directions={cross_overlap} overlap_unit=unique_task_sequence_pairs"
            );
        }
        prior_splits.push((split_seed, train.clone(), validation.clone()));
        println!(
            "split={split_seed} train_count={} validation_count={} train_digest={:016x}              validation_digest={:016x} final_test_accessed=false",
            manifest.train_count,
            manifest.validation_count,
            manifest.train_digest,
            manifest.validation_digest
        );

        let mut split = Aggregate::default();
        for init_seed in INIT_SEEDS {
            let batch_order_seed = split_seed ^ 0x8EBC_6AF0_9C88_C6E3;
            let (model, selected_loss, selected_steps) =
                train_one(init_seed, batch_order_seed, train, validation, config);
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

            for (task, length, count, loss, accuracy) in task_length_metrics(&model, validation) {
                println!(
                    "task_length split={split_seed} init={init_seed} task={task:?} length={length} n={count} validation_ce={loss:.6} validation_accuracy={accuracy:.4}"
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

fn batch_order(seed: u64, length: usize) -> Vec<usize> {
    let mut order: Vec<usize> = (0..length).collect();
    let mut rng = SplitMix64::new(seed ^ 0xE703_7ED1_A0B4_28DB);
    shuffle_indices(&mut order, &mut rng);
    order
}

fn shuffle_indices(order: &mut [usize], rng: &mut SplitMix64) {
    for index in (1..order.len()).rev() {
        let swap = (rng.next() as usize) % (index + 1);
        order.swap(index, swap);
    }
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
