//! HEART-004: deterministic, bounded character-level next-token experiment.

use serde::{Deserialize, Serialize};
use std::fs::{self, File, OpenOptions};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

const VOCABULARY: &[u8; 6] = b"abcdef";
const VOCAB_SIZE: usize = VOCABULARY.len();
const CONTEXT_LENGTH: usize = 2;
const EMBEDDING_DIM: usize = 4;
const LEARNING_RATE: f64 = 0.15;
const CHECKPOINT_VERSION: u32 = 2;
const MAX_CHECKPOINT_BYTES: u64 = 64 * 1024;
pub const MAX_TRAINING_STEPS: u32 = 10_000;
pub const MAX_GENERATION_STEPS: usize = 128;
static NEXT_TEMP_ID: AtomicU64 = AtomicU64::new(0);

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Evaluation {
    pub training_cross_entropy: f64,
    pub held_out_cross_entropy: f64,
    pub unigram_baseline_cross_entropy: f64,
    pub held_out_accuracy: f64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Heart004Error {
    InvalidCharacter,
    InvalidContextLength,
    GenerationTooLong,
    StepBudgetExceeded,
    InvalidCheckpoint,
    UnsupportedCheckpointVersion,
    CheckpointTooLarge,
    Io,
}

impl std::fmt::Display for Heart004Error {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "{self:?}")
    }
}

impl std::error::Error for Heart004Error {}

#[derive(Serialize, Deserialize)]
struct CheckpointV1 {
    version: u32,
    vocabulary: String,
    context_length: usize,
    embedding_dim: usize,
    seed: u64,
    training_steps: u64,
    embeddings: Vec<f64>,
    output_weights: Vec<f64>,
    output_bias: Vec<f64>,
}

#[derive(Debug, Clone)]
pub struct Heart004Model {
    seed: u64,
    training_steps: u64,
    embeddings: Vec<f64>,
    output_weights: Vec<f64>,
    output_bias: Vec<f64>,
}

impl Heart004Model {
    pub fn new(seed: u64) -> Result<Self, Heart004Error> {
        let mut rng = DeterministicRng::new(seed);
        let embeddings = (0..CONTEXT_LENGTH * VOCAB_SIZE * EMBEDDING_DIM)
            .map(|_| (rng.next_unit() * 2.0 - 1.0) * 0.05)
            .collect();
        let output_weights = (0..CONTEXT_LENGTH * EMBEDDING_DIM * VOCAB_SIZE)
            .map(|_| (rng.next_unit() * 2.0 - 1.0) * 0.05)
            .collect();

        Ok(Self {
            seed,
            training_steps: 0,
            embeddings,
            output_weights,
            output_bias: vec![0.0; VOCAB_SIZE],
        })
    }

    /// Trains on the fixed training split only. The full budget is checked
    /// before the first parameter update, so rejected calls are atomic.
    pub fn train(&mut self, steps: u32) -> Result<(), Heart004Error> {
        let next_steps = self
            .training_steps
            .checked_add(u64::from(steps))
            .ok_or(Heart004Error::StepBudgetExceeded)?;
        if next_steps > u64::from(MAX_TRAINING_STEPS) {
            return Err(Heart004Error::StepBudgetExceeded);
        }

        let pairs = training_pairs();
        for _ in 0..steps {
            let pair_index = (self.training_steps % pairs.len() as u64) as usize;
            let (input, target) = pairs[pair_index];
            self.train_one(input, target);
            self.training_steps += 1;
        }
        Ok(())
    }

    pub fn predict_next_context(&self, first: char, second: char) -> Result<char, Heart004Error> {
        let input = [vocabulary_index(first)?, vocabulary_index(second)?];
        let logits = self.logits(input);
        let predicted = logits
            .iter()
            .enumerate()
            .max_by(|left, right| left.1.total_cmp(right.1))
            .map(|(index, _)| index)
            .ok_or(Heart004Error::InvalidCheckpoint)?;
        Ok(char::from(VOCABULARY[predicted]))
    }

    /// Generates a bounded continuation from exactly two initial characters.
    /// Each generated character advances the two-character context by one.
    pub fn generate(&self, initial_context: &str, steps: usize) -> Result<String, Heart004Error> {
        if steps > MAX_GENERATION_STEPS {
            return Err(Heart004Error::GenerationTooLong);
        }

        let mut characters = initial_context.chars();
        let mut first = characters
            .next()
            .ok_or(Heart004Error::InvalidContextLength)?;
        let mut second = characters
            .next()
            .ok_or(Heart004Error::InvalidContextLength)?;
        if characters.next().is_some() {
            return Err(Heart004Error::InvalidContextLength);
        }
        vocabulary_index(first)?;
        vocabulary_index(second)?;

        let mut output = String::with_capacity(steps);
        for _ in 0..steps {
            let next = self.predict_next_context(first, second)?;
            output.push(next);
            first = second;
            second = next;
        }
        Ok(output)
    }

    #[must_use]
    pub fn evaluate(&self) -> Evaluation {
        let training = training_pairs();
        let held_out = held_out_pairs();
        Evaluation {
            training_cross_entropy: self.cross_entropy(&training),
            held_out_cross_entropy: self.cross_entropy(&held_out),
            unigram_baseline_cross_entropy: unigram_baseline_cross_entropy(&training, &held_out),
            held_out_accuracy: self.accuracy(&held_out),
        }
    }

    #[must_use]
    pub const fn training_steps(&self) -> u64 {
        self.training_steps
    }

    #[must_use]
    pub const fn parameter_count(&self) -> usize {
        CONTEXT_LENGTH * VOCAB_SIZE * EMBEDDING_DIM
            + CONTEXT_LENGTH * EMBEDDING_DIM * VOCAB_SIZE
            + VOCAB_SIZE
    }

    pub fn save_checkpoint(&self, path: impl AsRef<Path>) -> Result<(), Heart004Error> {
        let checkpoint = CheckpointV1 {
            version: CHECKPOINT_VERSION,
            vocabulary: String::from_utf8_lossy(VOCABULARY).into_owned(),
            context_length: CONTEXT_LENGTH,
            embedding_dim: EMBEDDING_DIM,
            seed: self.seed,
            training_steps: self.training_steps,
            embeddings: self.embeddings.clone(),
            output_weights: self.output_weights.clone(),
            output_bias: self.output_bias.clone(),
        };
        let bytes =
            serde_json::to_vec(&checkpoint).map_err(|_| Heart004Error::InvalidCheckpoint)?;
        if bytes.len() as u64 > MAX_CHECKPOINT_BYTES {
            return Err(Heart004Error::CheckpointTooLarge);
        }
        atomic_write(path.as_ref(), &bytes)
    }

    pub fn load_checkpoint(path: impl AsRef<Path>) -> Result<Self, Heart004Error> {
        let path = path.as_ref();
        let metadata = fs::metadata(path).map_err(|_| Heart004Error::Io)?;
        if metadata.len() > MAX_CHECKPOINT_BYTES {
            return Err(Heart004Error::CheckpointTooLarge);
        }

        let file = File::open(path).map_err(|_| Heart004Error::Io)?;
        let mut bytes = Vec::with_capacity(metadata.len() as usize);
        file.take(MAX_CHECKPOINT_BYTES + 1)
            .read_to_end(&mut bytes)
            .map_err(|_| Heart004Error::Io)?;
        if bytes.len() as u64 > MAX_CHECKPOINT_BYTES {
            return Err(Heart004Error::CheckpointTooLarge);
        }

        let value: serde_json::Value =
            serde_json::from_slice(&bytes).map_err(|_| Heart004Error::InvalidCheckpoint)?;
        let version = value
            .get("version")
            .and_then(serde_json::Value::as_u64)
            .ok_or(Heart004Error::InvalidCheckpoint)?;
        if version != u64::from(CHECKPOINT_VERSION) {
            return Err(Heart004Error::UnsupportedCheckpointVersion);
        }

        let checkpoint: CheckpointV1 =
            serde_json::from_value(value).map_err(|_| Heart004Error::InvalidCheckpoint)?;
        if checkpoint.vocabulary != String::from_utf8_lossy(VOCABULARY)
            || checkpoint.context_length != CONTEXT_LENGTH
            || checkpoint.embedding_dim != EMBEDDING_DIM
            || checkpoint.training_steps > u64::from(MAX_TRAINING_STEPS)
            || checkpoint.embeddings.len() != CONTEXT_LENGTH * VOCAB_SIZE * EMBEDDING_DIM
            || checkpoint.output_weights.len() != CONTEXT_LENGTH * EMBEDDING_DIM * VOCAB_SIZE
            || checkpoint.output_bias.len() != VOCAB_SIZE
            || checkpoint
                .embeddings
                .iter()
                .chain(checkpoint.output_weights.iter())
                .chain(checkpoint.output_bias.iter())
                .any(|value| !value.is_finite())
        {
            return Err(Heart004Error::InvalidCheckpoint);
        }

        Ok(Self {
            seed: checkpoint.seed,
            training_steps: checkpoint.training_steps,
            embeddings: checkpoint.embeddings,
            output_weights: checkpoint.output_weights,
            output_bias: checkpoint.output_bias,
        })
    }

    fn logits(&self, input: [usize; CONTEXT_LENGTH]) -> Vec<f64> {
        let mut logits = self.output_bias.clone();
        for (class, logit) in logits.iter_mut().enumerate() {
            for (position, character) in input.iter().copied().enumerate() {
                let embedding_start = (position * VOCAB_SIZE + character) * EMBEDDING_DIM;
                for dimension in 0..EMBEDDING_DIM {
                    let embedding = self.embeddings[embedding_start + dimension];
                    let weight_index = (position * EMBEDDING_DIM + dimension) * VOCAB_SIZE + class;
                    *logit += embedding * self.output_weights[weight_index];
                }
            }
        }
        logits
    }

    fn train_one(&mut self, input: [usize; CONTEXT_LENGTH], target: usize) {
        let logits = self.logits(input);
        let mut probabilities = softmax(&logits);
        probabilities[target] -= 1.0;

        let mut embedding_gradients = [[0.0; EMBEDDING_DIM]; CONTEXT_LENGTH];
        for (position, _character) in input.iter().copied().enumerate() {
            for (dimension, gradient) in embedding_gradients[position].iter_mut().enumerate() {
                for (class, probability) in probabilities.iter().copied().enumerate() {
                    let weight_index = (position * EMBEDDING_DIM + dimension) * VOCAB_SIZE + class;
                    *gradient += self.output_weights[weight_index] * probability;
                }
            }
        }

        for (position, character) in input.iter().copied().enumerate() {
            let embedding_start = (position * VOCAB_SIZE + character) * EMBEDDING_DIM;
            for dimension in 0..EMBEDDING_DIM {
                let embedding = self.embeddings[embedding_start + dimension];
                for (class, probability) in probabilities.iter().copied().enumerate() {
                    let weight_index = (position * EMBEDDING_DIM + dimension) * VOCAB_SIZE + class;
                    self.output_weights[weight_index] -= LEARNING_RATE * embedding * probability;
                }
                self.embeddings[embedding_start + dimension] -=
                    LEARNING_RATE * embedding_gradients[position][dimension];
            }
        }
        for (bias, gradient) in self.output_bias.iter_mut().zip(probabilities) {
            *bias -= LEARNING_RATE * gradient;
        }
    }

    fn cross_entropy(&self, pairs: &[([usize; CONTEXT_LENGTH], usize)]) -> f64 {
        pairs
            .iter()
            .map(|(input, target)| {
                let logits = self.logits(*input);
                let maximum = logits.iter().copied().fold(f64::NEG_INFINITY, f64::max);
                let log_sum_exp = maximum
                    + logits
                        .iter()
                        .map(|value| (value - maximum).exp())
                        .sum::<f64>()
                        .ln();
                log_sum_exp - logits[*target]
            })
            .sum::<f64>()
            / pairs.len() as f64
    }

    fn accuracy(&self, pairs: &[([usize; CONTEXT_LENGTH], usize)]) -> f64 {
        let correct = pairs
            .iter()
            .filter(|(input, target)| {
                let logits = self.logits(*input);
                logits
                    .iter()
                    .enumerate()
                    .max_by(|left, right| left.1.total_cmp(right.1))
                    .is_some_and(|(predicted, _)| predicted == *target)
            })
            .count();
        correct as f64 / pairs.len() as f64
    }
}

fn vocabulary_index(character: char) -> Result<usize, Heart004Error> {
    VOCABULARY
        .iter()
        .position(|value| char::from(*value) == character)
        .ok_or(Heart004Error::InvalidCharacter)
}

fn training_pairs() -> Vec<([usize; CONTEXT_LENGTH], usize)> {
    let mut pairs = Vec::new();
    for first in 0..VOCAB_SIZE {
        for second in 0..VOCAB_SIZE {
            if second != (first + 1) % VOCAB_SIZE {
                pairs.push(([first, second], first));
            }
        }
    }
    pairs
}

fn held_out_pairs() -> Vec<([usize; CONTEXT_LENGTH], usize)> {
    (0..VOCAB_SIZE)
        .map(|first| ([first, (first + 1) % VOCAB_SIZE], first))
        .collect()
}

fn unigram_baseline_cross_entropy(
    training: &[([usize; CONTEXT_LENGTH], usize)],
    held_out: &[([usize; CONTEXT_LENGTH], usize)],
) -> f64 {
    let mut counts = [0usize; VOCAB_SIZE];
    for (_, target) in training {
        counts[*target] += 1;
    }
    let total = training.len() as f64;
    let floor = 1.0 / (total + VOCAB_SIZE as f64);
    held_out
        .iter()
        .map(|(_, target)| {
            let probability = (counts[*target] as f64 + 1.0) / (total + VOCAB_SIZE as f64);
            -probability.max(floor).ln()
        })
        .sum::<f64>()
        / held_out.len() as f64
}

fn softmax(logits: &[f64]) -> Vec<f64> {
    let maximum = logits.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    let mut probabilities: Vec<f64> = logits.iter().map(|value| (value - maximum).exp()).collect();
    let sum = probabilities.iter().sum::<f64>();
    for probability in &mut probabilities {
        *probability /= sum;
    }
    probabilities
}

fn atomic_write(path: &Path, bytes: &[u8]) -> Result<(), Heart004Error> {
    let parent = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let file_name = path.file_name().ok_or(Heart004Error::Io)?;
    let mut temp_path = PathBuf::from(parent);
    let mut temp_file = None;

    for _ in 0..16 {
        let id = NEXT_TEMP_ID.fetch_add(1, Ordering::Relaxed);
        let mut name = file_name.to_os_string();
        name.push(format!(".tmp-{}-{id}", std::process::id()));
        temp_path = parent.join(name);
        match OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&temp_path)
        {
            Ok(file) => {
                temp_file = Some(file);
                break;
            }
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(_) => return Err(Heart004Error::Io),
        }
    }

    let mut file = temp_file.ok_or(Heart004Error::Io)?;
    let result = (|| {
        file.write_all(bytes).map_err(|_| Heart004Error::Io)?;
        file.sync_all().map_err(|_| Heart004Error::Io)?;
        drop(file);
        fs::rename(&temp_path, path).map_err(|_| Heart004Error::Io)?;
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

struct DeterministicRng {
    state: u64,
}

impl DeterministicRng {
    fn new(seed: u64) -> Self {
        Self {
            state: seed ^ 0x9E37_79B9_7F4A_7C15,
        }
    }

    fn next_unit(&mut self) -> f64 {
        self.state = self.state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut value = self.state;
        value = (value ^ (value >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        value = (value ^ (value >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        value ^= value >> 31;
        (value >> 11) as f64 / ((1u64 << 53) as f64)
    }
}
