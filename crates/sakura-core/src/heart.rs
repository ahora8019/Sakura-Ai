//! Minimal deterministic linear trainer used by the Heart-001 runtime proof.

use crate::{Worker, WorkerDescriptor, WorkerFailure, WorkerRequest};

const VOCABULARY_SIZE: usize = 256;
const TRAINING_TEXT: &[u8] = b"abcdabcd";
const PREDICTION_INPUT: u8 = b'a';
const LEARNING_RATE: f64 = 1.0;
const MAX_TRAINING_STEPS: u32 = 10_000;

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
        "expected 'seed=<u64> steps=<1..=10000>'",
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
        .filter(|steps| (1..=MAX_TRAINING_STEPS).contains(steps))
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

struct LinearModel {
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
