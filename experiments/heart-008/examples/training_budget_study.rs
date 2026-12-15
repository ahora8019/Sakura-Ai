use heart008_benchmark::{
    generate_disjoint_partitions, Example, Heart008Model, Task, TrainingConfig,
    MAX_SEQUENCE_LEN, MIN_SEQUENCE_LEN,
};
use std::time::Instant;

const SPLIT_SEEDS: [u64; 3] = [13, 77, 2027];
const INIT_SEEDS: [u64; 6] = [0, 1, 7, 42, 2026, u64::MAX];
const BASELINE_STEPS: u64 = 30_000;
const EXTENDED_STEPS: u64 = 45_000;
const BATCH_SIZE: usize = 32;
const EVALUATE_EVERY: u64 = 500;
const LEARNING_RATE: f64 = 3e-3;
const WEIGHT_DECAY: f64 = 1e-2;

#[derive(Clone, Copy, Default)]
struct ScoreAggregate {
    loss: f64,
    accuracy: f64,
    runs: usize,
}

impl ScoreAggregate {
    fn add(&mut self, score: Score) {
        self.loss += score.loss;
        self.accuracy += score.accuracy;
        self.runs += 1;
    }

    fn mean(self) -> (f64, f64) {
        assert!(self.runs > 0, "aggregate must contain at least one run");
        (self.loss / self.runs as f64, self.accuracy / self.runs as f64)
    }
}

#[derive(Clone, Copy)]
struct Score {
    loss: f64,
    accuracy: f64,
}

fn score(model: &Heart008Model, rows: &[Example]) -> Score {
    let metrics = model.evaluate(rows).expect("non-empty validation data");
    Score {
        loss: metrics.cross_entropy,
        accuracy: metrics.accuracy,
    }
}

fn is_better(candidate: f64, incumbent: f64) -> bool {
    candidate.is_finite() && candidate + 1e-5 < incumbent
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
        let mut value = self.0;
        value = (value ^ (value >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        value = (value ^ (value >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        value ^ (value >> 31)
    }
}

fn task_scores(model: &Heart008Model, rows: &[Example]) -> Vec<(Task, Score)> {
    Task::ALL
        .into_iter()
        .map(|task| {
            let subset: Vec<Example> = rows.iter().filter(|row| row.task == task).cloned().collect();
            (task, score(model, &subset))
        })
        .collect()
}

fn task_length_scores(
    model: &Heart008Model,
    rows: &[Example],
) -> Vec<(Task, usize, usize, Score)> {
    let mut result = Vec::new();
    for task in Task::ALL {
        for length in MIN_SEQUENCE_LEN..=MAX_SEQUENCE_LEN {
            let subset: Vec<Example> = rows
                .iter()
                .filter(|row| row.task == task && row.symbols.len() == length)
                .cloned()
                .collect();
            if !subset.is_empty() {
                result.push((task, length, subset.len(), score(model, &subset)));
            }
        }
    }
    result
}

fn train_one(
    initialization_seed: u64,
    batch_order_seed: u64,
    train: &[Example],
    validation: &[Example],
) -> (Heart008Model, u64, Heart008Model, u64) {
    let config = TrainingConfig::new(LEARNING_RATE, WEIGHT_DECAY, EXTENDED_STEPS)
        .expect("frozen training configuration");
    let mut model = Heart008Model::with_config(initialization_seed, config)
        .expect("valid model initialization");
    let initial_score = score(&model, validation);

    let mut best_before = model.clone();
    let mut best_before_loss = initial_score.loss;
    let mut best_before_step = 0;
    let mut best_extended = model.clone();
    let mut best_extended_loss = initial_score.loss;
    let mut best_extended_step = 0;

    let mut rng = SplitMix64::new(batch_order_seed ^ 0x5899_65CC_7537_4CC3);
    let mut order = batch_order(batch_order_seed, train.len());
    let mut cursor = 0usize;

    while model.training_steps() < EXTENDED_STEPS {
        if cursor + BATCH_SIZE > order.len() {
            shuffle_indices(&mut order, &mut rng);
            cursor = 0;
        }
        let batch: Vec<Example> = order[cursor..cursor + BATCH_SIZE]
            .iter()
            .map(|&index| train[index].clone())
            .collect();
        model.train_batch(&batch).expect("within the fixed update budget");
        cursor += BATCH_SIZE;

        if model.training_steps() % EVALUATE_EVERY == 0 {
            let validation_score = score(&model, validation);
            if is_better(validation_score.loss, best_extended_loss) {
                best_extended = model.clone();
                best_extended_loss = validation_score.loss;
                best_extended_step = model.training_steps();
            }
            if model.training_steps() <= BASELINE_STEPS
                && is_better(validation_score.loss, best_before_loss)
            {
                best_before = model.clone();
                best_before_loss = validation_score.loss;
                best_before_step = model.training_steps();
            }
        }
    }

    (
        best_before,
        best_before_step,
        best_extended,
        best_extended_step,
    )
}

fn initialization_seed_index(seed: u64) -> usize {
    INIT_SEEDS
        .iter()
        .position(|&candidate| candidate == seed)
        .expect("initialization seed belongs to the preregistered matrix")
}

fn main() {
    let started = Instant::now();
    println!(
        "study=heart008-training-budget-v1 split_seeds={SPLIT_SEEDS:?} init_seeds={INIT_SEEDS:?} baseline_steps={BASELINE_STEPS} extended_steps={EXTENDED_STEPS} lr={LEARNING_RATE} wd={WEIGHT_DECAY} final_test_accessed=false"
    );

    let partitions = generate_disjoint_partitions(&SPLIT_SEEDS)
        .expect("globally disjoint train/validation partitions");
    let mut run_count = 0usize;
    let mut split_task_baseline = [[ScoreAggregate::default(); 3]; 3];
    let mut split_task_extended = [[ScoreAggregate::default(); 3]; 3];
    let mut init_task_baseline = [[ScoreAggregate::default(); 3]; 6];
    let mut init_task_extended = [[ScoreAggregate::default(); 3]; 6];

    for (split_index, (split_seed, (partition, manifest))) in
        SPLIT_SEEDS.into_iter().zip(partitions).enumerate()
    {
        let batch_order_seed = split_seed ^ 0x8EBC_6AF0_9C88_C6E3;
        println!(
            "split={split_seed} train_count={} validation_count={} train_digest={:016x} validation_digest={:016x} final_test_accessed=false",
            manifest.train_count,
            manifest.validation_count,
            manifest.train_digest,
            manifest.validation_digest
        );

        for initialization_seed in INIT_SEEDS {
            let (baseline, baseline_step, extended, extended_step) = train_one(
                initialization_seed,
                batch_order_seed,
                &partition.train,
                &partition.validation,
            );
            let baseline_score = score(&baseline, &partition.validation);
            let extended_score = score(&extended, &partition.validation);
            println!(
                "run split={split_seed} init={initialization_seed} params={} baseline_selected_step={baseline_step} baseline_validation_ce={:.6} baseline_accuracy={:.4} extended_selected_step={extended_step} extended_validation_ce={:.6} extended_accuracy={:.4} ce_delta={:.6} accuracy_delta={:.4} final_test_accessed=false",
                extended.parameter_count(),
                baseline_score.loss,
                baseline_score.accuracy,
                extended_score.loss,
                extended_score.accuracy,
                extended_score.loss - baseline_score.loss,
                extended_score.accuracy - baseline_score.accuracy
            );

            for (phase_index, (phase, model)) in
                [("baseline_30k", &baseline), ("extended_45k", &extended)].into_iter().enumerate()
            {
                for (task_index, (task, task_score)) in
                    task_scores(model, &partition.validation).into_iter().enumerate()
                {
                    let (split_aggregate, init_aggregate) = if phase_index == 0 {
                        (&mut split_task_baseline, &mut init_task_baseline)
                    } else {
                        (&mut split_task_extended, &mut init_task_extended)
                    };
                    split_aggregate[split_index][task_index].add(task_score);
                    init_aggregate[initialization_seed_index(initialization_seed)][task_index]
                        .add(task_score);
                    println!(
                        "task phase={phase} split={split_seed} init={initialization_seed} task={task:?} validation_ce={:.6} validation_accuracy={:.4} final_test_accessed=false",
                        task_score.loss,
                        task_score.accuracy
                    );
                }
                for (task, length, count, slice_score) in
                    task_length_scores(model, &partition.validation)
                {
                    println!(
                        "task_length phase={phase} split={split_seed} init={initialization_seed} task={task:?} length={length} count={count} validation_ce={:.6} validation_accuracy={:.4} final_test_accessed=false",
                        slice_score.loss,
                        slice_score.accuracy
                    );
                }
            }
            run_count += 1;
        }
    }

    for (phase, split_aggregates, init_aggregates) in [
        ("baseline_30k", &split_task_baseline, &init_task_baseline),
        ("extended_45k", &split_task_extended, &init_task_extended),
    ] {
        for (split_index, split_seed) in SPLIT_SEEDS.into_iter().enumerate() {
            for (task_index, task) in Task::ALL.into_iter().enumerate() {
                let (loss, accuracy) = split_aggregates[split_index][task_index].mean();
                println!(
                    "split_task_summary phase={phase} split={split_seed} task={task:?} mean_validation_ce={loss:.6} mean_validation_accuracy={accuracy:.4} final_test_accessed=false"
                );
            }
        }
        for (init_index, initialization_seed) in INIT_SEEDS.into_iter().enumerate() {
            for (task_index, task) in Task::ALL.into_iter().enumerate() {
                let (loss, accuracy) = init_aggregates[init_index][task_index].mean();
                println!(
                    "init_task_summary phase={phase} init={initialization_seed} task={task:?} mean_validation_ce={loss:.6} mean_validation_accuracy={accuracy:.4} final_test_accessed=false"
                );
            }
        }
    }

    println!(
        "summary runs={run_count} expected_runs={} elapsed_seconds={:.3} final_test_accessed=false",
        SPLIT_SEEDS.len() * INIT_SEEDS.len(),
        started.elapsed().as_secs_f64()
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn diagnostic_budget_is_strictly_larger_than_the_existing_cap() {
        assert_eq!(BASELINE_STEPS, 30_000);
        assert_eq!(EXTENDED_STEPS, 45_000);
        assert!(EXTENDED_STEPS > BASELINE_STEPS);
    }

    #[test]
    fn checkpoint_selection_requires_a_finite_meaningful_improvement() {
        assert!(is_better(0.9, 1.0));
        assert!(!is_better(1.0, 1.0));
        assert!(!is_better(0.999_995, 1.0));
        assert!(!is_better(f64::NAN, 1.0));
        assert!(!is_better(f64::INFINITY, 1.0));
    }

    #[test]
    fn minibatch_order_is_deterministic_for_a_split_and_changes_between_splits() {
        let first = batch_order(77, 512);
        let repeated = batch_order(77, 512);
        let other_split = batch_order(2027, 512);
        assert_eq!(first, repeated);
        assert_ne!(first, other_split);
    }

    #[test]
    fn score_aggregate_reports_the_arithmetic_mean_over_runs() {
        let mut aggregate = ScoreAggregate::default();
        aggregate.add(Score { loss: 0.8, accuracy: 0.5 });
        aggregate.add(Score { loss: 0.4, accuracy: 0.75 });
        let (loss, accuracy) = aggregate.mean();
        assert!((loss - 0.6).abs() < 1e-12);
        assert!((accuracy - 0.625).abs() < 1e-12);
    }

    #[test]
    fn initialization_seed_index_maps_every_preregistered_seed() {
        for (index, seed) in INIT_SEEDS.into_iter().enumerate() {
            assert_eq!(initialization_seed_index(seed), index);
        }
    }

    #[test]
    fn split_and_initialization_matrix_contains_eighteen_unique_runs() {
        assert_eq!(SPLIT_SEEDS.len() * INIT_SEEDS.len(), 18);
        let unique_splits: std::collections::HashSet<u64> =
            SPLIT_SEEDS.into_iter().collect();
        let unique_initializations: std::collections::HashSet<u64> =
            INIT_SEEDS.into_iter().collect();
        assert_eq!(unique_splits.len(), SPLIT_SEEDS.len());
        assert_eq!(unique_initializations.len(), INIT_SEEDS.len());
    }
}
