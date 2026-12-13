//! HEART-005: deterministic multi-pattern compositional learning experiment.

use serde::{Deserialize, Serialize};
use std::fs::{self, File, OpenOptions};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

pub const VOCABULARY_SIZE: usize = 6;
pub const HIDDEN_SIZE: usize = 48;
pub const INPUT_SIZE: usize = 21;
pub const PARAMETER_COUNT: usize =
    INPUT_SIZE * HIDDEN_SIZE + HIDDEN_SIZE + HIDDEN_SIZE * VOCABULARY_SIZE + VOCABULARY_SIZE;
pub const MAX_TRAINING_STEPS: u32 = 100_000;
pub const MAX_CHECKPOINT_BYTES: u64 = 2 * 1024 * 1024;
pub const SELECTED_WEIGHT_DECAY: f64 = 1e-3;
const BATCH_SIZE: usize = 16;
pub const LEARNING_RATE: f64 = 0.01;
pub const WEIGHT_DECAY: f64 = 0.0;
pub const ACTIVATION_NAME: &str = "tanh";
pub const OPTIMIZER_NAME: &str = "adam";
const ADAM_BETA1: f64 = 0.9;
const ADAM_BETA2: f64 = 0.999;
const ADAM_EPSILON: f64 = 1e-8;
const CHECKPOINT_VERSION: u32 = 3;
const RULE_SET_VERSION: u32 = 1;
const VOCABULARY: &str = "abcdef";
static NEXT_TEMP_ID: AtomicU64 = AtomicU64::new(0);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[repr(u8)]
pub enum PatternId {
    ModularSum = 0,
    ModularProductOffset = 1,
    FoldedXor = 2,
}

impl PatternId {
    pub const ALL: [Self; 3] = [
        Self::ModularSum,
        Self::ModularProductOffset,
        Self::FoldedXor,
    ];

    pub const fn index(self) -> usize {
        self as usize
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Example {
    pub pattern: PatternId,
    pub x: u8,
    pub y: u8,
    pub z: u8,
    pub target: u8,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DatasetSplit {
    pub train: Vec<Example>,
    pub validation: Vec<Example>,
    pub held_out: Vec<Example>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ValidationPartitions {
    pub early_stopping: Vec<Example>,
    pub calibration: Vec<Example>,
}

pub fn split_validation_for_calibration(
    split: &DatasetSplit,
) -> Result<ValidationPartitions, Heart005Error> {
    let mut early_stopping = Vec::with_capacity(48);
    let mut calibration = Vec::with_capacity(48);
    for pattern in PatternId::ALL {
        let rows: Vec<_> = split
            .validation
            .iter()
            .copied()
            .filter(|row| row.pattern == pattern)
            .collect();
        if rows.len() != 32 {
            return Err(Heart005Error::InvalidCalibrationInput);
        }
        early_stopping.extend_from_slice(&rows[..16]);
        calibration.extend_from_slice(&rows[16..]);
    }
    let mut selection_rng = DeterministicRng::new(0x4341_4C49_4252_4154);
    let mut calibration_rng = DeterministicRng::new(0x5445_4D50_4552_4154);
    shuffle(&mut early_stopping, &mut selection_rng);
    shuffle(&mut calibration, &mut calibration_rng);
    Ok(ValidationPartitions {
        early_stopping,
        calibration,
    })
}

impl DatasetSplit {
    pub fn training_batches(&self) -> impl Iterator<Item = &[Example]> {
        self.train.chunks(BATCH_SIZE)
    }
}

pub fn generate_dataset() -> Vec<Example> {
    let mut examples = Vec::with_capacity(3 * VOCABULARY_SIZE.pow(3));
    for pattern in PatternId::ALL {
        for x in 0..VOCABULARY_SIZE as u8 {
            for y in 0..VOCABULARY_SIZE as u8 {
                for z in 0..VOCABULARY_SIZE as u8 {
                    examples.push(Example {
                        pattern,
                        x,
                        y,
                        z,
                        target: reference_target(pattern, x, y, z),
                    });
                }
            }
        }
    }
    examples
}

pub fn reference_target(pattern: PatternId, x: u8, y: u8, z: u8) -> u8 {
    match pattern {
        PatternId::ModularSum => (x + y + z) % VOCABULARY_SIZE as u8,
        PatternId::ModularProductOffset => (x * y + z) % VOCABULARY_SIZE as u8,
        PatternId::FoldedXor => (x ^ y ^ z) % VOCABULARY_SIZE as u8,
    }
}

pub fn split_dataset(seed: u64) -> Result<DatasetSplit, Heart005Error> {
    let mut train = Vec::with_capacity(390);
    let mut validation = Vec::with_capacity(96);
    let mut held_out = Vec::with_capacity(162);
    let generated = generate_dataset();

    for pattern in PatternId::ALL {
        let mut rows: Vec<_> = generated
            .iter()
            .copied()
            .filter(|row| row.pattern == pattern)
            .collect();
        let mut rng = DeterministicRng::new(seed ^ ((pattern.index() as u64 + 1) * 0x9E37_79B9));
        shuffle(&mut rows, &mut rng);

        // First reserve the original 25% test partition. Split only the
        // remaining 75% into approximately 80% train / 20% validation.
        train.extend_from_slice(&rows[..130]);
        validation.extend_from_slice(&rows[130..162]);
        held_out.extend_from_slice(&rows[162..]);
    }

    let mut train_rng = DeterministicRng::new(seed ^ 0xA076_1D64_78BD_642F);
    shuffle(&mut train, &mut train_rng);
    let mut validation_rng = DeterministicRng::new(seed ^ 0x8EBC_6AF0_9C88_C6E3);
    shuffle(&mut validation, &mut validation_rng);
    let mut held_out_rng = DeterministicRng::new(seed ^ 0xE703_7ED1_A0B4_28DB);
    shuffle(&mut held_out, &mut held_out_rng);

    Ok(DatasetSplit {
        train,
        validation,
        held_out,
    })
}

#[derive(Debug, Clone, PartialEq)]
pub struct PatternBaseline {
    pub cross_entropy: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct BaselineMetrics {
    pub overall_cross_entropy: f64,
    pub per_pattern: Vec<PatternBaseline>,
}

impl BaselineMetrics {
    pub fn from_training(split: &DatasetSplit) -> Self {
        let mut counts = [[0usize; VOCABULARY_SIZE]; 3];
        let mut totals = [0usize; 3];
        for row in &split.train {
            counts[row.pattern.index()][row.target as usize] += 1;
            totals[row.pattern.index()] += 1;
        }

        let per_pattern: Vec<_> = PatternId::ALL
            .iter()
            .map(|pattern| {
                let index = pattern.index();
                let denominator = (totals[index] + VOCABULARY_SIZE) as f64;
                let loss = split
                    .validation
                    .iter()
                    .filter(|row| row.pattern == *pattern)
                    .map(|row| {
                        let probability =
                            (counts[index][row.target as usize] + 1) as f64 / denominator;
                        -probability.ln()
                    })
                    .sum::<f64>()
                    / split
                        .validation
                        .iter()
                        .filter(|row| row.pattern == *pattern)
                        .count() as f64;
                PatternBaseline {
                    cross_entropy: loss,
                }
            })
            .collect();

        let overall_cross_entropy = per_pattern
            .iter()
            .map(|metric| metric.cross_entropy)
            .sum::<f64>()
            / per_pattern.len() as f64;
        Self {
            overall_cross_entropy,
            per_pattern,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct PatternEvaluation {
    pub training_cross_entropy: f64,
    pub held_out_cross_entropy: f64,
    pub held_out_accuracy: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ValidationEvaluation {
    pub training_cross_entropy: f64,
    pub validation_cross_entropy: f64,
    pub validation_accuracy: f64,
    pub confusion_matrix: Vec<Vec<usize>>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IncorrectExample {
    pub pattern: PatternId,
    pub x: u8,
    pub y: u8,
    pub z: u8,
    pub expected: u8,
    pub predicted: u8,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Evaluation {
    pub training_cross_entropy: f64,
    pub held_out_cross_entropy: f64,
    pub held_out_accuracy: f64,
    pub per_pattern: Vec<PatternEvaluation>,
    pub confusion_matrix: Vec<Vec<usize>>,
    pub incorrect_examples: Vec<IncorrectExample>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Heart005Error {
    InvalidInput,
    StepBudgetExceeded,
    InvalidCheckpoint,
    UnsupportedCheckpointVersion,
    CheckpointTooLarge,
    InvalidEarlyStoppingConfiguration,
    InvalidEarlyStoppingObservation,
    InvalidCalibrationInput,
    Io,
}

impl std::fmt::Display for Heart005Error {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "{self:?}")
    }
}

impl std::error::Error for Heart005Error {}

/// Validation-driven checkpoint selection with a bounded patience window.
/// The retained value is a clone of the best model snapshot, not the latest model.
#[derive(Debug, Clone)]
pub struct EarlyStopping<T: Clone> {
    patience: u32,
    min_delta: f64,
    stale_evaluations: u32,
    last_step: Option<u32>,
    best_loss: Option<f64>,
    best_step: Option<u32>,
    best_value: Option<T>,
}

impl<T: Clone> EarlyStopping<T> {
    pub fn new(patience: u32, min_delta: f64) -> Result<Self, Heart005Error> {
        if patience == 0 || !min_delta.is_finite() || min_delta < 0.0 {
            return Err(Heart005Error::InvalidEarlyStoppingConfiguration);
        }
        Ok(Self {
            patience,
            min_delta,
            stale_evaluations: 0,
            last_step: None,
            best_loss: None,
            best_step: None,
            best_value: None,
        })
    }

    /// Records a validation result and snapshots the value only on a meaningful
    /// improvement. Steps must be positive and strictly increasing.
    pub fn observe(
        &mut self,
        step: u32,
        validation_loss: f64,
        value: T,
    ) -> Result<bool, Heart005Error> {
        if step == 0
            || !validation_loss.is_finite()
            || self.last_step.is_some_and(|previous| step <= previous)
        {
            return Err(Heart005Error::InvalidEarlyStoppingObservation);
        }
        self.last_step = Some(step);
        let improved = self
            .best_loss
            .map(|best| validation_loss < best - self.min_delta)
            .unwrap_or(true);
        if improved {
            self.best_loss = Some(validation_loss);
            self.best_step = Some(step);
            self.best_value = Some(value);
            self.stale_evaluations = 0;
        } else {
            self.stale_evaluations += 1;
        }
        Ok(improved)
    }

    pub const fn should_stop(&self) -> bool {
        self.stale_evaluations >= self.patience
    }

    pub const fn stale_evaluations(&self) -> u32 {
        self.stale_evaluations
    }

    pub const fn best_loss(&self) -> Option<f64> {
        self.best_loss
    }

    pub const fn best_step(&self) -> Option<u32> {
        self.best_step
    }

    pub fn best_value(&self) -> Option<&T> {
        self.best_value.as_ref()
    }
}

#[derive(Serialize, Deserialize)]
struct CheckpointV3 {
    version: u32,
    vocabulary: String,
    input_size: usize,
    hidden_size: usize,
    output_size: usize,
    rule_set_version: u32,
    seed: u64,
    training_steps: u64,
    input_weights: Vec<f64>,
    hidden_bias: Vec<f64>,
    output_weights: Vec<f64>,
    output_bias: Vec<f64>,
    first_moments: Vec<f64>,
    second_moments: Vec<f64>,
    weight_decay: f64,
}

#[derive(Debug, Clone)]
pub struct Heart005Model {
    seed: u64,
    training_steps: u64,
    input_weights: Vec<f64>,
    hidden_bias: Vec<f64>,
    output_weights: Vec<f64>,
    output_bias: Vec<f64>,
    first_moments: Vec<f64>,
    second_moments: Vec<f64>,
    weight_decay: f64,
}

impl Heart005Model {
    pub fn new(seed: u64) -> Result<Self, Heart005Error> {
        let mut rng = DeterministicRng::new(seed);
        let input_scale = (6.0 / (INPUT_SIZE + HIDDEN_SIZE) as f64).sqrt();
        let output_scale = (6.0 / (HIDDEN_SIZE + VOCABULARY_SIZE) as f64).sqrt();
        let input_weights = (0..INPUT_SIZE * HIDDEN_SIZE)
            .map(|_| (rng.next_unit() * 2.0 - 1.0) * input_scale)
            .collect();
        let output_weights = (0..HIDDEN_SIZE * VOCABULARY_SIZE)
            .map(|_| (rng.next_unit() * 2.0 - 1.0) * output_scale)
            .collect();

        Ok(Self {
            seed,
            training_steps: 0,
            input_weights,
            hidden_bias: vec![0.0; HIDDEN_SIZE],
            output_weights,
            output_bias: vec![0.0; VOCABULARY_SIZE],
            first_moments: vec![0.0; PARAMETER_COUNT],
            second_moments: vec![0.0; PARAMETER_COUNT],
            weight_decay: WEIGHT_DECAY,
        })
    }

    pub const fn parameter_count(&self) -> usize {
        PARAMETER_COUNT
    }

    pub const fn training_steps(&self) -> u64 {
        self.training_steps
    }

    pub fn predict(&self, example: Example) -> u8 {
        argmax(&self.probabilities(example))
    }

    /// Raw class logits before softmax, exposed for post-hoc calibration.
    pub fn logits(&self, example: Example) -> [f64; VOCABULARY_SIZE] {
        let input = encode_features(example);
        let mut hidden = [0.0; HIDDEN_SIZE];
        for (unit, value) in hidden.iter_mut().enumerate() {
            let mut activation = self.hidden_bias[unit];
            for (feature, input_value) in input.iter().enumerate() {
                activation += input_value * self.input_weights[feature * HIDDEN_SIZE + unit];
            }
            *value = activation.tanh();
        }
        let mut logits = [0.0; VOCABULARY_SIZE];
        for (class, logit) in logits.iter_mut().enumerate() {
            let mut value = self.output_bias[class];
            for (unit, activation) in hidden.iter().enumerate() {
                value += activation * self.output_weights[unit * VOCABULARY_SIZE + class];
            }
            *logit = value;
        }
        logits
    }

    pub fn probabilities_at_temperature(
        &self,
        example: Example,
        temperature: f64,
    ) -> Result<[f64; VOCABULARY_SIZE], Heart005Error> {
        if !temperature.is_finite() || !(0.05..=20.0).contains(&temperature) {
            return Err(Heart005Error::InvalidCalibrationInput);
        }
        let mut logits = self.logits(example);
        for value in &mut logits {
            *value /= temperature;
        }
        Ok(softmax(logits))
    }

    /// One optimizer step is one deterministic mini-batch update. The full
    /// requested budget is validated before any parameter mutation.
    pub fn weight_decay(&self) -> f64 {
        self.weight_decay
    }

    pub fn train(&mut self, split: &DatasetSplit, steps: u32) -> Result<(), Heart005Error> {
        let weight_decay = self.weight_decay;
        self.train_with_weight_decay(split, steps, weight_decay)
    }

    pub fn train_with_weight_decay(
        &mut self,
        split: &DatasetSplit,
        steps: u32,
        weight_decay: f64,
    ) -> Result<(), Heart005Error> {
        if split.train.is_empty()
            || split.validation.is_empty()
            || split.held_out.is_empty()
            || !weight_decay.is_finite()
            || weight_decay < 0.0
            || (self.training_steps > 0 && self.weight_decay != weight_decay)
        {
            return Err(Heart005Error::InvalidInput);
        }
        let next_steps = self
            .training_steps
            .checked_add(u64::from(steps))
            .ok_or(Heart005Error::StepBudgetExceeded)?;
        if next_steps > u64::from(MAX_TRAINING_STEPS) {
            return Err(Heart005Error::StepBudgetExceeded);
        }
        self.weight_decay = weight_decay;

        for _ in 0..steps {
            let start = (self.training_steps as usize * BATCH_SIZE) % split.train.len();
            let mut input_gradient = vec![0.0; self.input_weights.len()];
            let mut hidden_bias_gradient = [0.0; HIDDEN_SIZE];
            let mut output_gradient = vec![0.0; self.output_weights.len()];
            let mut output_bias_gradient = [0.0; VOCABULARY_SIZE];

            for offset in 0..BATCH_SIZE {
                let row = &split.train[(start + offset) % split.train.len()];
                self.accumulate_gradient(
                    *row,
                    &mut input_gradient,
                    &mut hidden_bias_gradient,
                    &mut output_gradient,
                    &mut output_bias_gradient,
                );
            }

            let mut cursor = 0;
            let input_end = cursor + self.input_weights.len();
            adam_update(
                &mut self.input_weights,
                &input_gradient,
                &mut self.first_moments[cursor..input_end],
                &mut self.second_moments[cursor..input_end],
                self.training_steps + 1,
                weight_decay,
            );
            cursor = input_end;
            let hidden_end = cursor + self.hidden_bias.len();
            adam_update(
                &mut self.hidden_bias,
                &hidden_bias_gradient,
                &mut self.first_moments[cursor..hidden_end],
                &mut self.second_moments[cursor..hidden_end],
                self.training_steps + 1,
                0.0,
            );
            cursor = hidden_end;
            let output_end = cursor + self.output_weights.len();
            adam_update(
                &mut self.output_weights,
                &output_gradient,
                &mut self.first_moments[cursor..output_end],
                &mut self.second_moments[cursor..output_end],
                self.training_steps + 1,
                weight_decay,
            );
            cursor = output_end;
            adam_update(
                &mut self.output_bias,
                &output_bias_gradient,
                &mut self.first_moments[cursor..],
                &mut self.second_moments[cursor..],
                self.training_steps + 1,
                0.0,
            );
            self.training_steps += 1;
        }
        Ok(())
    }

    /// Evaluates only the validation partition; held-out examples are never read.
    pub fn evaluate_validation(&self, split: &DatasetSplit) -> ValidationEvaluation {
        let validation_cross_entropy = mean_loss(&split.validation, |row| self.probabilities(*row));
        let correct = split
            .validation
            .iter()
            .filter(|row| self.predict(**row) == row.target)
            .count();
        let validation_accuracy = correct as f64 / split.validation.len() as f64;
        let mut confusion_matrix = vec![vec![0usize; VOCABULARY_SIZE]; VOCABULARY_SIZE];
        for row in &split.validation {
            let predicted = self.predict(*row);
            confusion_matrix[row.target as usize][predicted as usize] += 1;
        }
        ValidationEvaluation {
            training_cross_entropy: mean_loss(&split.train, |row| self.probabilities(*row)),
            validation_cross_entropy,
            validation_accuracy,
            confusion_matrix,
        }
    }

    /// Final test evaluation. Use only after selecting hyperparameters on validation.
    pub fn evaluate(&self, split: &DatasetSplit) -> Evaluation {
        self.evaluate_rows(split)
    }

    fn evaluate_rows(&self, split: &DatasetSplit) -> Evaluation {
        let training_cross_entropy = mean_loss(&split.train, |row| self.probabilities(*row));
        let held_out_cross_entropy = mean_loss(&split.held_out, |row| self.probabilities(*row));
        let correct = split
            .held_out
            .iter()
            .filter(|row| self.predict(**row) == row.target)
            .count();
        let held_out_accuracy = correct as f64 / split.held_out.len() as f64;

        let mut per_pattern = Vec::with_capacity(3);
        for pattern in PatternId::ALL {
            let train_rows: Vec<_> = split
                .train
                .iter()
                .filter(|row| row.pattern == pattern)
                .copied()
                .collect();
            let held_rows: Vec<_> = split
                .held_out
                .iter()
                .filter(|row| row.pattern == pattern)
                .copied()
                .collect();
            let pattern_correct = held_rows
                .iter()
                .filter(|row| self.predict(**row) == row.target)
                .count();
            per_pattern.push(PatternEvaluation {
                training_cross_entropy: mean_loss(&train_rows, |row| self.probabilities(*row)),
                held_out_cross_entropy: mean_loss(&held_rows, |row| self.probabilities(*row)),
                held_out_accuracy: pattern_correct as f64 / held_rows.len() as f64,
            });
        }

        let mut confusion_matrix = vec![vec![0usize; VOCABULARY_SIZE]; VOCABULARY_SIZE];
        let mut incorrect_examples = Vec::new();
        for row in &split.held_out {
            let predicted = self.predict(*row);
            confusion_matrix[row.target as usize][predicted as usize] += 1;
            if predicted != row.target {
                incorrect_examples.push(IncorrectExample {
                    pattern: row.pattern,
                    x: row.x,
                    y: row.y,
                    z: row.z,
                    expected: row.target,
                    predicted,
                });
            }
        }

        Evaluation {
            training_cross_entropy,
            held_out_cross_entropy,
            held_out_accuracy,
            per_pattern,
            confusion_matrix,
            incorrect_examples,
        }
    }

    pub fn save_checkpoint(&self, path: impl AsRef<Path>) -> Result<(), Heart005Error> {
        let checkpoint = CheckpointV3 {
            version: CHECKPOINT_VERSION,
            vocabulary: VOCABULARY.to_owned(),
            input_size: INPUT_SIZE,
            hidden_size: HIDDEN_SIZE,
            output_size: VOCABULARY_SIZE,
            rule_set_version: RULE_SET_VERSION,
            seed: self.seed,
            training_steps: self.training_steps,
            input_weights: self.input_weights.clone(),
            hidden_bias: self.hidden_bias.clone(),
            output_weights: self.output_weights.clone(),
            output_bias: self.output_bias.clone(),
            first_moments: self.first_moments.clone(),
            second_moments: self.second_moments.clone(),
            weight_decay: self.weight_decay,
        };
        let bytes =
            serde_json::to_vec(&checkpoint).map_err(|_| Heart005Error::InvalidCheckpoint)?;
        if bytes.len() as u64 > MAX_CHECKPOINT_BYTES {
            return Err(Heart005Error::CheckpointTooLarge);
        }

        let path = path.as_ref();
        let parent = path
            .parent()
            .filter(|parent| !parent.as_os_str().is_empty())
            .unwrap_or(Path::new("."));
        let file_name = path.file_name().ok_or(Heart005Error::Io)?.to_string_lossy();
        let temp_path = temporary_path(parent, &file_name);
        let result = (|| {
            let mut file = OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&temp_path)
                .map_err(|_| Heart005Error::Io)?;
            file.write_all(&bytes).map_err(|_| Heart005Error::Io)?;
            file.flush().map_err(|_| Heart005Error::Io)?;
            file.sync_all().map_err(|_| Heart005Error::Io)?;
            fs::rename(&temp_path, path).map_err(|_| Heart005Error::Io)?;
            if let Ok(directory) = File::open(parent) {
                let _ = directory.sync_all();
            }
            Ok(())
        })();
        if result.is_err() {
            let _ = fs::remove_file(&temp_path);
        }
        result
    }

    pub fn load_checkpoint(path: impl AsRef<Path>) -> Result<Self, Heart005Error> {
        let path = path.as_ref();
        let metadata = fs::metadata(path).map_err(|_| Heart005Error::Io)?;
        if metadata.len() > MAX_CHECKPOINT_BYTES {
            return Err(Heart005Error::CheckpointTooLarge);
        }
        let file = File::open(path).map_err(|_| Heart005Error::Io)?;
        let mut bytes = Vec::with_capacity(metadata.len() as usize);
        file.take(MAX_CHECKPOINT_BYTES + 1)
            .read_to_end(&mut bytes)
            .map_err(|_| Heart005Error::Io)?;
        if bytes.len() as u64 > MAX_CHECKPOINT_BYTES {
            return Err(Heart005Error::CheckpointTooLarge);
        }

        let checkpoint: CheckpointV3 =
            serde_json::from_slice(&bytes).map_err(|_| Heart005Error::InvalidCheckpoint)?;
        if checkpoint.version != CHECKPOINT_VERSION {
            return Err(Heart005Error::UnsupportedCheckpointVersion);
        }
        if checkpoint.vocabulary != VOCABULARY
            || checkpoint.input_size != INPUT_SIZE
            || checkpoint.hidden_size != HIDDEN_SIZE
            || checkpoint.output_size != VOCABULARY_SIZE
            || checkpoint.rule_set_version != RULE_SET_VERSION
            || checkpoint.training_steps > u64::from(MAX_TRAINING_STEPS)
            || !checkpoint.weight_decay.is_finite()
            || checkpoint.weight_decay < 0.0
            || checkpoint.first_moments.len() != PARAMETER_COUNT
            || checkpoint.second_moments.len() != PARAMETER_COUNT
            || checkpoint.input_weights.len() != INPUT_SIZE * HIDDEN_SIZE
            || checkpoint.hidden_bias.len() != HIDDEN_SIZE
            || checkpoint.output_weights.len() != HIDDEN_SIZE * VOCABULARY_SIZE
            || checkpoint.output_bias.len() != VOCABULARY_SIZE
            || !checkpoint
                .input_weights
                .iter()
                .chain(checkpoint.hidden_bias.iter())
                .chain(checkpoint.output_weights.iter())
                .chain(checkpoint.output_bias.iter())
                .chain(checkpoint.first_moments.iter())
                .chain(checkpoint.second_moments.iter())
                .all(|value| value.is_finite())
        {
            return Err(Heart005Error::InvalidCheckpoint);
        }

        Ok(Self {
            seed: checkpoint.seed,
            training_steps: checkpoint.training_steps,
            input_weights: checkpoint.input_weights,
            hidden_bias: checkpoint.hidden_bias,
            output_weights: checkpoint.output_weights,
            output_bias: checkpoint.output_bias,
            first_moments: checkpoint.first_moments,
            second_moments: checkpoint.second_moments,
            weight_decay: checkpoint.weight_decay,
        })
    }

    fn probabilities(&self, example: Example) -> [f64; VOCABULARY_SIZE] {
        softmax(self.logits(example))
    }

    fn accumulate_gradient(
        &self,
        example: Example,
        input_gradient: &mut [f64],
        hidden_bias_gradient: &mut [f64; HIDDEN_SIZE],
        output_gradient: &mut [f64],
        output_bias_gradient: &mut [f64; VOCABULARY_SIZE],
    ) {
        let input = encode_features(example);
        let mut hidden = [0.0; HIDDEN_SIZE];
        for unit in 0..HIDDEN_SIZE {
            let mut activation = self.hidden_bias[unit];
            for feature in 0..INPUT_SIZE {
                activation += input[feature] * self.input_weights[feature * HIDDEN_SIZE + unit];
            }
            hidden[unit] = activation.tanh();
        }

        let mut logits = [0.0; VOCABULARY_SIZE];
        for class in 0..VOCABULARY_SIZE {
            let mut value = self.output_bias[class];
            for unit in 0..HIDDEN_SIZE {
                value += hidden[unit] * self.output_weights[unit * VOCABULARY_SIZE + class];
            }
            logits[class] = value;
        }
        let probabilities = softmax(logits);
        let mut output_delta = probabilities;
        output_delta[example.target as usize] -= 1.0;

        let mut hidden_delta = [0.0; HIDDEN_SIZE];
        for unit in 0..HIDDEN_SIZE {
            let mut delta = 0.0;
            for class in 0..VOCABULARY_SIZE {
                output_gradient[unit * VOCABULARY_SIZE + class] +=
                    hidden[unit] * output_delta[class];
                delta += self.output_weights[unit * VOCABULARY_SIZE + class] * output_delta[class];
            }
            let derivative = 1.0 - hidden[unit] * hidden[unit];
            hidden_delta[unit] = delta * derivative;
            hidden_bias_gradient[unit] += hidden_delta[unit];
        }

        for feature in 0..INPUT_SIZE {
            for unit in 0..HIDDEN_SIZE {
                input_gradient[feature * HIDDEN_SIZE + unit] += input[feature] * hidden_delta[unit];
            }
        }
        for class in 0..VOCABULARY_SIZE {
            output_bias_gradient[class] += output_delta[class];
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct TemperatureScalingResult {
    pub temperature: f64,
    pub before_cross_entropy: f64,
    pub after_cross_entropy: f64,
    pub before_brier_score: f64,
    pub after_brier_score: f64,
    pub before_ece: f64,
    pub after_ece: f64,
    pub accuracy: f64,
    pub accuracy_after_scaling: f64,
}

/// Fit one scalar temperature on calibration rows only, minimizing NLL in log-temperature space.
pub fn fit_temperature(
    model: &Heart005Model,
    rows: &[Example],
) -> Result<TemperatureScalingResult, Heart005Error> {
    if rows.is_empty()
        || rows
            .iter()
            .any(|row| row.target as usize >= VOCABULARY_SIZE)
    {
        return Err(Heart005Error::InvalidCalibrationInput);
    }
    let before = calibration_diagnostics(model, rows, 1.0)?;
    let mut low = 0.05_f64.ln();
    let mut high = 20.0_f64.ln();
    let ratio = (5.0_f64.sqrt() - 1.0) / 2.0;
    let mut left = high - ratio * (high - low);
    let mut right = low + ratio * (high - low);
    let mut left_loss = calibration_nll(model, rows, left.exp())?;
    let mut right_loss = calibration_nll(model, rows, right.exp())?;
    for _ in 0..96 {
        if left_loss <= right_loss {
            high = right;
            right = left;
            right_loss = left_loss;
            left = high - ratio * (high - low);
            left_loss = calibration_nll(model, rows, left.exp())?;
        } else {
            low = left;
            left = right;
            left_loss = right_loss;
            right = low + ratio * (high - low);
            right_loss = calibration_nll(model, rows, right.exp())?;
        }
    }
    let temperature = ((low + high) * 0.5).exp();
    evaluate_temperature(model, rows, temperature)
}

pub fn evaluate_temperature(
    model: &Heart005Model,
    rows: &[Example],
    temperature: f64,
) -> Result<TemperatureScalingResult, Heart005Error> {
    let before = calibration_diagnostics(model, rows, 1.0)?;
    let after = calibration_diagnostics(model, rows, temperature)?;
    Ok(TemperatureScalingResult {
        temperature,
        before_cross_entropy: before.0,
        after_cross_entropy: after.0,
        before_brier_score: before.1,
        after_brier_score: after.1,
        before_ece: before.2,
        after_ece: after.2,
        accuracy: before.3,
        accuracy_after_scaling: after.3,
    })
}

fn calibration_nll(
    model: &Heart005Model,
    rows: &[Example],
    temperature: f64,
) -> Result<f64, Heart005Error> {
    Ok(calibration_diagnostics(model, rows, temperature)?.0)
}

fn calibration_diagnostics(
    model: &Heart005Model,
    rows: &[Example],
    temperature: f64,
) -> Result<(f64, f64, f64, f64), Heart005Error> {
    if rows.is_empty() || !temperature.is_finite() || !(0.05..=20.0).contains(&temperature) {
        return Err(Heart005Error::InvalidCalibrationInput);
    }
    let mut nll = 0.0;
    let mut brier = 0.0;
    let mut correct = 0usize;
    let mut bin_counts = [0usize; 10];
    let mut bin_confidence = [0.0; 10];
    let mut bin_accuracy = [0.0; 10];
    for row in rows {
        let probabilities = model.probabilities_at_temperature(*row, temperature)?;
        let target = row.target as usize;
        nll -= probabilities[target].max(1e-15).ln();
        for class in 0..VOCABULARY_SIZE {
            let expected = if class == target { 1.0 } else { 0.0 };
            brier += (probabilities[class] - expected).powi(2);
        }
        let (predicted, confidence) = probabilities
            .iter()
            .enumerate()
            .max_by(|a, b| a.1.total_cmp(b.1))
            .map(|(i, p)| (i, *p))
            .unwrap();
        let is_correct = predicted == target;
        correct += usize::from(is_correct);
        let bin = ((confidence * 10.0) as usize).min(9);
        bin_counts[bin] += 1;
        bin_confidence[bin] += confidence;
        bin_accuracy[bin] += if is_correct { 1.0 } else { 0.0 };
    }
    let count = rows.len() as f64;
    let mut ece = 0.0;
    for bin in 0..10 {
        if bin_counts[bin] > 0 {
            let bin_count = bin_counts[bin] as f64;
            ece += bin_count / count
                * (bin_accuracy[bin] / bin_count - bin_confidence[bin] / bin_count).abs();
        }
    }
    Ok((nll / count, brier / count, ece, correct as f64 / count))
}

fn adam_update(
    parameters: &mut [f64],
    gradients: &[f64],
    first_moments: &mut [f64],
    second_moments: &mut [f64],
    step: u64,
    weight_decay: f64,
) {
    debug_assert_eq!(parameters.len(), gradients.len());
    debug_assert_eq!(parameters.len(), first_moments.len());
    debug_assert_eq!(parameters.len(), second_moments.len());
    let beta1_correction = 1.0 - ADAM_BETA1.powf(step as f64);
    let beta2_correction = 1.0 - ADAM_BETA2.powf(step as f64);
    for index in 0..parameters.len() {
        let gradient = gradients[index] / BATCH_SIZE as f64;
        first_moments[index] = ADAM_BETA1 * first_moments[index] + (1.0 - ADAM_BETA1) * gradient;
        second_moments[index] =
            ADAM_BETA2 * second_moments[index] + (1.0 - ADAM_BETA2) * gradient * gradient;
        let first_hat = first_moments[index] / beta1_correction;
        let second_hat = second_moments[index] / beta2_correction;
        parameters[index] -= LEARNING_RATE * first_hat / (second_hat.sqrt() + ADAM_EPSILON);
        if weight_decay > 0.0 {
            parameters[index] *= 1.0 - LEARNING_RATE * weight_decay;
        }
    }
}

pub fn encode_features(example: Example) -> [f64; INPUT_SIZE] {
    let mut input = [0.0; INPUT_SIZE];
    input[example.pattern.index()] = 1.0;
    input[3 + example.x as usize] = 1.0;
    input[3 + VOCABULARY_SIZE + example.y as usize] = 1.0;
    input[3 + 2 * VOCABULARY_SIZE + example.z as usize] = 1.0;
    input
}

fn softmax(mut logits: [f64; VOCABULARY_SIZE]) -> [f64; VOCABULARY_SIZE] {
    let maximum = logits.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    let mut total = 0.0;
    for value in &mut logits {
        *value = (*value - maximum).exp();
        total += *value;
    }
    for value in &mut logits {
        *value /= total;
    }
    logits
}

fn argmax(probabilities: &[f64; VOCABULARY_SIZE]) -> u8 {
    probabilities
        .iter()
        .enumerate()
        .max_by(|left, right| left.1.total_cmp(right.1))
        .map(|(index, _)| index as u8)
        .unwrap_or(0)
}

fn mean_loss<F>(rows: &[Example], mut probabilities: F) -> f64
where
    F: FnMut(&Example) -> [f64; VOCABULARY_SIZE],
{
    if rows.is_empty() {
        return f64::NAN;
    }
    rows.iter()
        .map(|row| -probabilities(row)[row.target as usize].max(1e-15).ln())
        .sum::<f64>()
        / rows.len() as f64
}

fn shuffle<T>(values: &mut [T], rng: &mut DeterministicRng) {
    for index in (1..values.len()).rev() {
        let other = (rng.next_u64() % (index as u64 + 1)) as usize;
        values.swap(index, other);
    }
}

fn temporary_path(parent: &Path, file_name: &str) -> PathBuf {
    let id = NEXT_TEMP_ID.fetch_add(1, Ordering::Relaxed);
    parent.join(format!(".{file_name}.{}.{}.tmp", std::process::id(), id))
}

struct DeterministicRng {
    state: u64,
}

impl DeterministicRng {
    fn new(seed: u64) -> Self {
        Self {
            state: seed ^ 0xA076_1D64_78BD_642F,
        }
    }

    fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut value = self.state;
        value = (value ^ (value >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        value = (value ^ (value >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        value ^ (value >> 31)
    }

    fn next_unit(&mut self) -> f64 {
        (self.next_u64() >> 11) as f64 / ((1u64 << 53) as f64)
    }
}
