use crate::{
    encode_example, gelu, gelu_derivative, stable_softmax, PatternId, HIDDEN_UNITS, INPUT_FEATURES,
    OUTPUT_CLASSES, PARAMETER_COUNT,
};

pub const MAX_TRAINING_STEPS: u32 = 100_000;
pub const BATCH_SIZE: usize = 16;
pub const LEARNING_RATE: f64 = 0.01;
pub const WEIGHT_DECAY: f64 = 1e-3;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TrainingConfig {
    pub learning_rate: f64,
    pub weight_decay: f64,
}

impl TrainingConfig {
    pub fn new(learning_rate: f64, weight_decay: f64) -> Result<Self, ModelError> {
        let config = Self { learning_rate, weight_decay };
        if !config.learning_rate.is_finite()
            || config.learning_rate <= 0.0
            || !config.weight_decay.is_finite()
            || config.weight_decay < 0.0
            || config.learning_rate * config.weight_decay >= 1.0
        {
            return Err(ModelError::InvalidConfiguration);
        }
        Ok(config)
    }

    fn validate(self) -> Result<Self, ModelError> {
        Self::new(self.learning_rate, self.weight_decay)
    }
}

const BETA1: f64 = 0.9;
const BETA2: f64 = 0.999;
const EPSILON: f64 = 1e-8;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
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

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Metrics {
    pub cross_entropy: f64,
    pub accuracy: f64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ModelError {
    InvalidInput,
    StepBudgetExceeded,
    NonFiniteParameter,
    InvalidConfiguration,
}

impl std::fmt::Display for ModelError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}
impl std::error::Error for ModelError {}

pub fn target_for(pattern: PatternId, x: u8, y: u8, z: u8) -> u8 {
    match pattern {
        PatternId::ModularSum => (x + y + z) % 6,
        PatternId::ModularProductOffset => (x * y + z) % 6,
        PatternId::FoldedXor => (x ^ y ^ z) % 6,
    }
}

pub fn generate_dataset() -> Vec<Example> {
    let mut rows = Vec::with_capacity(648);
    for pattern in PatternId::ALL {
        for x in 0..6 {
            for y in 0..6 {
                for z in 0..6 {
                    rows.push(Example {
                        pattern,
                        x,
                        y,
                        z,
                        target: target_for(pattern, x, y, z),
                    });
                }
            }
        }
    }
    rows
}

pub fn split_dataset(seed: u64) -> Result<DatasetSplit, ModelError> {
    let all = generate_dataset();
    let mut train = Vec::with_capacity(390);
    let mut validation = Vec::with_capacity(96);
    let mut held_out = Vec::with_capacity(162);
    for pattern in PatternId::ALL {
        let mut rows: Vec<_> = all
            .iter()
            .copied()
            .filter(|row| row.pattern == pattern)
            .collect();
        let mut rng = SplitMix64::new(seed ^ ((pattern as u64 + 1) * 0x9E37_79B9));
        shuffle(&mut rows, &mut rng);
        train.extend_from_slice(&rows[..130]);
        validation.extend_from_slice(&rows[130..162]);
        held_out.extend_from_slice(&rows[162..]);
    }
    let mut rng = SplitMix64::new(seed ^ 0xA076_1D64_78BD_642F);
    shuffle(&mut train, &mut rng);
    let mut rng = SplitMix64::new(seed ^ 0x8EBC_6AF0_9C88_C6E3);
    shuffle(&mut validation, &mut rng);
    let mut rng = SplitMix64::new(seed ^ 0xE703_7ED1_A0B4_28DB);
    shuffle(&mut held_out, &mut rng);
    Ok(DatasetSplit {
        train,
        validation,
        held_out,
    })
}

#[derive(Debug, Clone)]
pub struct Heart006Model {
    training_steps: u64,
    input_weights: Vec<f64>,
    hidden_bias: Vec<f64>,
    output_weights: Vec<f64>,
    output_bias: Vec<f64>,
    first_moments: Vec<f64>,
    second_moments: Vec<f64>,
    config: TrainingConfig,
}

impl Heart006Model {
    pub fn new(seed: u64) -> Result<Self, ModelError> {
        Self::with_config(seed, TrainingConfig {
            learning_rate: LEARNING_RATE,
            weight_decay: WEIGHT_DECAY,
        })
    }

    pub fn with_config(seed: u64, config: TrainingConfig) -> Result<Self, ModelError> {
        let config = config.validate()?;
        let mut rng = SplitMix64::new(seed);
        let mut uniform = || rng.next_unit();
        let input_weights = crate::xavier_normal(
            INPUT_FEATURES,
            HIDDEN_UNITS,
            INPUT_FEATURES * HIDDEN_UNITS,
            &mut uniform,
        )
        .map_err(|_| ModelError::InvalidInput)?;
        let output_weights = crate::xavier_normal(
            HIDDEN_UNITS,
            OUTPUT_CLASSES,
            HIDDEN_UNITS * OUTPUT_CLASSES,
            &mut uniform,
        )
        .map_err(|_| ModelError::InvalidInput)?;
        Ok(Self {
            training_steps: 0,
            input_weights,
            hidden_bias: vec![0.0; HIDDEN_UNITS],
            output_weights,
            output_bias: vec![0.0; OUTPUT_CLASSES],
            first_moments: vec![0.0; PARAMETER_COUNT],
            second_moments: vec![0.0; PARAMETER_COUNT],
            config,
        })
    }

    pub const fn config(&self) -> TrainingConfig {
        self.config
    }

    pub const fn parameter_count(&self) -> usize {
        PARAMETER_COUNT
    }
    pub const fn training_steps(&self) -> u64 {
        self.training_steps
    }

    fn forward(
        &self,
        row: Example,
    ) -> Result<([f64; HIDDEN_UNITS], [f64; OUTPUT_CLASSES]), ModelError> {
        if row.target as usize >= OUTPUT_CLASSES || row.x >= 6 || row.y >= 6 || row.z >= 6 {
            return Err(ModelError::InvalidInput);
        }
        let input = encode_example(row.pattern as u8, [row.x, row.y, row.z])
            .map_err(|_| ModelError::InvalidInput)?;
        let mut hidden = [0.0; HIDDEN_UNITS];
        for unit in 0..HIDDEN_UNITS {
            let mut value = self.hidden_bias[unit];
            for feature in 0..INPUT_FEATURES {
                value += input[feature] * self.input_weights[feature * HIDDEN_UNITS + unit];
            }
            hidden[unit] = gelu(value);
        }
        let mut logits = [0.0; OUTPUT_CLASSES];
        for class in 0..OUTPUT_CLASSES {
            let mut value = self.output_bias[class];
            for unit in 0..HIDDEN_UNITS {
                value += hidden[unit] * self.output_weights[unit * OUTPUT_CLASSES + class];
            }
            logits[class] = value;
        }
        if hidden.iter().chain(logits.iter()).any(|v| !v.is_finite()) {
            return Err(ModelError::NonFiniteParameter);
        }
        Ok((hidden, logits))
    }

    pub fn probabilities(&self, row: Example) -> [f64; OUTPUT_CLASSES] {
        let (_, logits) = self
            .forward(row)
            .expect("model parameters and example are valid");
        stable_softmax(&logits)
            .expect("forward pass produces finite logits")
            .try_into()
            .expect("six output classes")
    }

    pub fn predict(&self, row: Example) -> u8 {
        self.probabilities(row)
            .iter()
            .enumerate()
            .max_by(|a, b| a.1.total_cmp(b.1))
            .map(|(i, _)| i as u8)
            .unwrap_or(0)
    }

    pub fn evaluate(&self, rows: &[Example]) -> Metrics {
        if rows.is_empty() {
            return Metrics {
                cross_entropy: f64::NAN,
                accuracy: f64::NAN,
            };
        }
        let mut loss = 0.0;
        let mut correct = 0usize;
        for row in rows {
            let probabilities = self.probabilities(*row);
            loss -= probabilities[row.target as usize].max(1e-15).ln();
            correct += usize::from(self.predict(*row) == row.target);
        }
        Metrics {
            cross_entropy: loss / rows.len() as f64,
            accuracy: correct as f64 / rows.len() as f64,
        }
    }

    pub fn train(&mut self, split: &DatasetSplit, steps: u32) -> Result<(), ModelError> {
        if split.train.is_empty() || split.validation.is_empty() || split.held_out.is_empty() {
            return Err(ModelError::InvalidInput);
        }
        let next = self
            .training_steps
            .checked_add(u64::from(steps))
            .ok_or(ModelError::StepBudgetExceeded)?;
        if next > u64::from(MAX_TRAINING_STEPS) {
            return Err(ModelError::StepBudgetExceeded);
        }

        for _ in 0..steps {
            let start = (self.training_steps as usize * BATCH_SIZE) % split.train.len();
            let mut grad_i = vec![0.0; self.input_weights.len()];
            let mut grad_hb = vec![0.0; HIDDEN_UNITS];
            let mut grad_o = vec![0.0; self.output_weights.len()];
            let mut grad_ob = vec![0.0; OUTPUT_CLASSES];

            for offset in 0..BATCH_SIZE {
                let row = split.train[(start + offset) % split.train.len()];
                let (hidden, logits) = self.forward(row)?;
                let input = encode_example(row.pattern as u8, [row.x, row.y, row.z])
                    .map_err(|_| ModelError::InvalidInput)?;
                let probs: [f64; OUTPUT_CLASSES] = stable_softmax(&logits)
                    .map_err(|_| ModelError::NonFiniteParameter)?
                    .try_into()
                    .map_err(|_| ModelError::InvalidInput)?;
                let mut output_delta = probs;
                output_delta[row.target as usize] -= 1.0;
                let mut hidden_delta = [0.0; HIDDEN_UNITS];
                for unit in 0..HIDDEN_UNITS {
                    let mut delta = 0.0;
                    for class in 0..OUTPUT_CLASSES {
                        grad_o[unit * OUTPUT_CLASSES + class] += hidden[unit] * output_delta[class];
                        delta += self.output_weights[unit * OUTPUT_CLASSES + class]
                            * output_delta[class];
                    }
                    let mut preactivation = self.hidden_bias[unit];
                    for feature in 0..INPUT_FEATURES {
                        preactivation +=
                            input[feature] * self.input_weights[feature * HIDDEN_UNITS + unit];
                    }
                    hidden_delta[unit] = delta * gelu_derivative(preactivation);
                    grad_hb[unit] += hidden_delta[unit];
                }
                for feature in 0..INPUT_FEATURES {
                    for unit in 0..HIDDEN_UNITS {
                        grad_i[feature * HIDDEN_UNITS + unit] +=
                            input[feature] * hidden_delta[unit];
                    }
                }
                for class in 0..OUTPUT_CLASSES {
                    grad_ob[class] += output_delta[class];
                }
            }

            let step = self.training_steps + 1;
            let mut cursor = 0;
            let end = cursor + self.input_weights.len();
            adam_update(
                &mut self.input_weights,
                &grad_i,
                &mut self.first_moments[cursor..end],
                &mut self.second_moments[cursor..end],
                step,
                self.config.learning_rate,
                self.config.weight_decay,
            );
            cursor = end;
            let end = cursor + self.hidden_bias.len();
            adam_update(
                &mut self.hidden_bias,
                &grad_hb,
                &mut self.first_moments[cursor..end],
                &mut self.second_moments[cursor..end],
                step,
                self.config.learning_rate,
                0.0,
            );
            cursor = end;
            let end = cursor + self.output_weights.len();
            adam_update(
                &mut self.output_weights,
                &grad_o,
                &mut self.first_moments[cursor..end],
                &mut self.second_moments[cursor..end],
                step,
                self.config.learning_rate,
                self.config.weight_decay,
            );
            cursor = end;
            adam_update(
                &mut self.output_bias,
                &grad_ob,
                &mut self.first_moments[cursor..],
                &mut self.second_moments[cursor..],
                step,
                self.config.learning_rate,
                0.0,
            );
            self.training_steps += 1;
            if self
                .input_weights
                .iter()
                .chain(self.hidden_bias.iter())
                .chain(self.output_weights.iter())
                .chain(self.output_bias.iter())
                .any(|v| !v.is_finite())
            {
                return Err(ModelError::NonFiniteParameter);
            }
        }
        Ok(())
    }
}

fn adam_update(
    parameters: &mut [f64],
    gradients: &[f64],
    first: &mut [f64],
    second: &mut [f64],
    step: u64,
    learning_rate: f64,
    weight_decay: f64,
) {
    let correction1 = 1.0 - BETA1.powf(step as f64);
    let correction2 = 1.0 - BETA2.powf(step as f64);
    for i in 0..parameters.len() {
        let gradient = gradients[i] / BATCH_SIZE as f64;
        first[i] = BETA1 * first[i] + (1.0 - BETA1) * gradient;
        second[i] = BETA2 * second[i] + (1.0 - BETA2) * gradient * gradient;
        let m_hat = first[i] / correction1;
        let v_hat = second[i] / correction2;
        parameters[i] -= learning_rate * m_hat / (v_hat.sqrt() + EPSILON);
        if weight_decay > 0.0 {
            parameters[i] *= 1.0 - learning_rate * weight_decay;
        }
    }
}

struct SplitMix64 {
    state: u64,
}
impl SplitMix64 {
    fn new(seed: u64) -> Self {
        Self {
            state: seed ^ 0xA076_1D64_78BD_642F,
        }
    }
    fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    fn next_unit(&mut self) -> f64 {
        ((self.next_u64() >> 11) as f64 + 0.5) / ((1u64 << 53) as f64)
    }
}
fn shuffle<T>(values: &mut [T], rng: &mut SplitMix64) {
    for i in (1..values.len()).rev() {
        let j = (rng.next_u64() % (i as u64 + 1)) as usize;
        values.swap(i, j);
    }
}
