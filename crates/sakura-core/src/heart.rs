//! Minimal deterministic linear trainer and versioned checkpoint support.

use crate::{Worker, WorkerDescriptor, WorkerFailure, WorkerRequest};
use serde::{Deserialize, Serialize};
use std::fs::{self, File, OpenOptions};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

const VOCABULARY_SIZE: usize = 256;
const TRAINING_TEXT: &[u8] = b"abcdabcd";
const PREDICTION_INPUT: u8 = b'a';
const LEARNING_RATE: f64 = 1.0;
const CHECKPOINT_VERSION: u32 = 1;
const MAX_CHECKPOINT_BYTES: u64 = 2 * 1024 * 1024;
static NEXT_TEMP_ID: AtomicU64 = AtomicU64::new(0);

pub struct HeartTrainer;

impl Worker for HeartTrainer {
    fn descriptor(&self) -> WorkerDescriptor {
        WorkerDescriptor::new("heart.trainer", vec!["model.step".to_owned()])
    }

    fn execute(&mut self, request: WorkerRequest) -> Result<String, WorkerFailure> {
        self.train(request, &mut || Ok(()))
    }

    fn execute_with_step_budget(
        &mut self,
        request: WorkerRequest,
        consume_step: &mut dyn FnMut() -> Result<(), WorkerFailure>,
    ) -> Result<String, WorkerFailure> {
        self.train(request, consume_step)
    }
}

impl HeartTrainer {
    fn train(
        &self,
        request: WorkerRequest,
        consume_step: &mut dyn FnMut() -> Result<(), WorkerFailure>,
    ) -> Result<String, WorkerFailure> {
        if request.capability != "model.step" {
            return Err(invalid_request());
        }

        let (seed, steps) = parse_request(&request.input)?;
        let pairs = training_pairs();
        let mut model = LinearModel::new(seed);
        let loss_before = model.loss(&pairs);

        for step in 0..steps {
            consume_step()?;
            let (input, target) = pairs[step as usize % pairs.len()];
            model.train_one(input, target);
        }

        let loss_after = model.loss(&pairs);
        let prediction = model.predict(PREDICTION_INPUT);
        Ok(format!(
            "seed={seed} steps={steps} loss_before={loss_before:.6} loss_after={loss_after:.6} prediction={prediction}"
        ))
    }
}

fn invalid_request() -> WorkerFailure {
    WorkerFailure::new(
        "heart.invalid_request",
        "expected 'seed=<u64> steps=<positive-u32>'",
    )
}

fn parse_request(input: &str) -> Result<(u64, u32), WorkerFailure> {
    let mut fields = input.split_whitespace();
    let seed = fields
        .next()
        .and_then(|field| field.strip_prefix("seed="))
        .and_then(|value| value.parse::<u64>().ok())
        .ok_or_else(invalid_request)?;
    let steps = fields
        .next()
        .and_then(|field| field.strip_prefix("steps="))
        .and_then(|value| value.parse::<u32>().ok())
        .filter(|steps| *steps > 0)
        .ok_or_else(invalid_request)?;

    if fields.next().is_some() {
        return Err(invalid_request());
    }
    Ok((seed, steps))
}

fn training_pairs() -> Vec<(u8, u8)> {
    TRAINING_TEXT
        .windows(2)
        .map(|pair| (pair[0], pair[1]))
        .collect()
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HeartModelError {
    Io,
    InvalidCheckpoint,
    UnsupportedVersion,
    CheckpointTooLarge,
}

impl HeartModelError {
    #[must_use]
    pub const fn code(&self) -> &'static str {
        match self {
            Self::Io => "heart.checkpoint_io",
            Self::InvalidCheckpoint => "heart.checkpoint_invalid",
            Self::UnsupportedVersion => "heart.checkpoint_version_unsupported",
            Self::CheckpointTooLarge => "heart.checkpoint_too_large",
        }
    }
}

impl std::fmt::Display for HeartModelError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(self.code())
    }
}

impl std::error::Error for HeartModelError {}

#[derive(Serialize, Deserialize)]
struct CheckpointV1 {
    version: u32,
    vocabulary_size: usize,
    seed: u64,
    training_steps: u64,
    weights: Vec<f64>,
    bias: Vec<f64>,
}

#[derive(Debug)]
pub struct HeartModel {
    model: LinearModel,
    training_steps: u64,
}

impl HeartModel {
    #[must_use]
    pub fn new(seed: u64) -> Self {
        Self {
            model: LinearModel::new(seed),
            training_steps: 0,
        }
    }

    pub fn train_steps(&mut self, steps: u32) -> Result<(), HeartModelError> {
        // Validate the entire cursor advance before mutating any model parameter.
        self.training_steps
            .checked_add(u64::from(steps))
            .ok_or(HeartModelError::InvalidCheckpoint)?;

        let pairs = training_pairs();
        for _ in 0..steps {
            let pair_index = (self.training_steps % pairs.len() as u64) as usize;
            let (input, target) = pairs[pair_index];
            self.model.train_one(input, target);
            self.training_steps += 1;
        }
        Ok(())
    }

    #[must_use]
    pub fn predict(&self, input: u8) -> u8 {
        self.model.predict(input)
    }

    #[must_use]
    pub fn loss(&self) -> f64 {
        self.model.loss(&training_pairs())
    }

    pub fn save_checkpoint(&self, path: impl AsRef<Path>) -> Result<(), HeartModelError> {
        let checkpoint = CheckpointV1 {
            version: CHECKPOINT_VERSION,
            vocabulary_size: VOCABULARY_SIZE,
            seed: self.model.seed,
            training_steps: self.training_steps,
            weights: self.model.weights.clone(),
            bias: self.model.bias.to_vec(),
        };
        let bytes =
            serde_json::to_vec(&checkpoint).map_err(|_| HeartModelError::InvalidCheckpoint)?;
        if bytes.len() as u64 > MAX_CHECKPOINT_BYTES {
            return Err(HeartModelError::CheckpointTooLarge);
        }
        atomic_write(path.as_ref(), &bytes)
    }

    pub fn load_checkpoint(path: impl AsRef<Path>) -> Result<Self, HeartModelError> {
        let path = path.as_ref();
        let metadata = fs::metadata(path).map_err(|_| HeartModelError::Io)?;
        if metadata.len() > MAX_CHECKPOINT_BYTES {
            return Err(HeartModelError::CheckpointTooLarge);
        }

        let file = File::open(path).map_err(|_| HeartModelError::Io)?;
        let mut bytes = Vec::with_capacity(metadata.len() as usize);
        file.take(MAX_CHECKPOINT_BYTES + 1)
            .read_to_end(&mut bytes)
            .map_err(|_| HeartModelError::Io)?;
        if bytes.len() as u64 > MAX_CHECKPOINT_BYTES {
            return Err(HeartModelError::CheckpointTooLarge);
        }

        let value: serde_json::Value =
            serde_json::from_slice(&bytes).map_err(|_| HeartModelError::InvalidCheckpoint)?;
        let version = value
            .get("version")
            .and_then(serde_json::Value::as_u64)
            .ok_or(HeartModelError::InvalidCheckpoint)?;
        if version != u64::from(CHECKPOINT_VERSION) {
            return Err(HeartModelError::UnsupportedVersion);
        }

        let checkpoint: CheckpointV1 =
            serde_json::from_value(value).map_err(|_| HeartModelError::InvalidCheckpoint)?;
        if checkpoint.vocabulary_size != VOCABULARY_SIZE
            || checkpoint.weights.len() != VOCABULARY_SIZE * VOCABULARY_SIZE
            || checkpoint.bias.len() != VOCABULARY_SIZE
            || checkpoint
                .weights
                .iter()
                .chain(checkpoint.bias.iter())
                .any(|value| !value.is_finite())
        {
            return Err(HeartModelError::InvalidCheckpoint);
        }

        let bias: [f64; VOCABULARY_SIZE] = checkpoint
            .bias
            .try_into()
            .map_err(|_| HeartModelError::InvalidCheckpoint)?;
        Ok(Self {
            model: LinearModel {
                seed: checkpoint.seed,
                weights: checkpoint.weights,
                bias,
            },
            training_steps: checkpoint.training_steps,
        })
    }
}

fn atomic_write(path: &Path, bytes: &[u8]) -> Result<(), HeartModelError> {
    let parent = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let file_name = path.file_name().ok_or(HeartModelError::Io)?;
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
            Err(_) => return Err(HeartModelError::Io),
        }
    }

    let mut file = temp_file.ok_or(HeartModelError::Io)?;
    let result = (|| {
        file.write_all(bytes).map_err(|_| HeartModelError::Io)?;
        file.sync_all().map_err(|_| HeartModelError::Io)?;
        drop(file);
        fs::rename(&temp_path, path).map_err(|_| HeartModelError::Io)?;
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

#[derive(Debug)]
struct LinearModel {
    seed: u64,
    weights: Vec<f64>,
    bias: [f64; VOCABULARY_SIZE],
}

impl LinearModel {
    fn new(seed: u64) -> Self {
        let mut rng = DeterministicRng::new(seed);
        let weights = (0..VOCABULARY_SIZE * VOCABULARY_SIZE)
            .map(|_| (rng.next_unit() * 2.0 - 1.0) * 0.01)
            .collect();
        Self {
            seed,
            weights,
            bias: [0.0; VOCABULARY_SIZE],
        }
    }

    fn logits(&self, input: u8) -> [f64; VOCABULARY_SIZE] {
        let start = usize::from(input) * VOCABULARY_SIZE;
        std::array::from_fn(|index| self.weights[start + index] + self.bias[index])
    }

    fn loss(&self, pairs: &[(u8, u8)]) -> f64 {
        let total = pairs
            .iter()
            .map(|(input, target)| {
                let logits = self.logits(*input);
                logits
                    .iter()
                    .enumerate()
                    .map(|(index, value)| {
                        let expected = if index == usize::from(*target) {
                            1.0
                        } else {
                            0.0
                        };
                        let difference = value - expected;
                        difference * difference
                    })
                    .sum::<f64>()
                    / VOCABULARY_SIZE as f64
            })
            .sum::<f64>();
        total / pairs.len() as f64
    }

    fn train_one(&mut self, input: u8, target: u8) {
        let start = usize::from(input) * VOCABULARY_SIZE;
        for index in 0..VOCABULARY_SIZE {
            let output = self.weights[start + index] + self.bias[index];
            let expected = if index == usize::from(target) {
                1.0
            } else {
                0.0
            };
            let gradient = 2.0 * (output - expected) / VOCABULARY_SIZE as f64;
            self.weights[start + index] -= LEARNING_RATE * gradient;
            self.bias[index] -= LEARNING_RATE * gradient;
        }
    }

    fn predict(&self, input: u8) -> u8 {
        let logits = self.logits(input);
        logits
            .iter()
            .enumerate()
            .max_by(|left, right| left.1.total_cmp(right.1))
            .map_or(0, |(index, _)| index as u8)
    }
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
        (value >> 11) as f64 / ((1_u64 << 53) as f64)
    }
}
