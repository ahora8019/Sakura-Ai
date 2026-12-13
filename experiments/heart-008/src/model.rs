use super::{Example, MAX_SEQUENCE_LEN, MIN_SEQUENCE_LEN, OUTPUT_CLASSES, VOCAB_SIZE};

pub const TOKEN_EMBEDDING: usize = 4;
pub const TASK_EMBEDDING: usize = 2;
pub const POSITION_EMBEDDING: usize = 2;
pub const INPUT_EMBEDDING: usize = TOKEN_EMBEDDING + TASK_EMBEDDING + POSITION_EMBEDDING;
pub const HIDDEN_UNITS: usize = 16;
const TOKEN_START: usize = 0;
const TASK_START: usize = TOKEN_START + VOCAB_SIZE as usize * TOKEN_EMBEDDING;
const POSITION_START: usize = TASK_START + 3 * TASK_EMBEDDING;
const WZ: usize = POSITION_START + MAX_SEQUENCE_LEN * POSITION_EMBEDDING;
const WI: usize = INPUT_EMBEDDING * HIDDEN_UNITS;
const WH: usize = HIDDEN_UNITS * HIDDEN_UNITS;
const UZ: usize = WZ + WI;
const BZ: usize = UZ + WH;
const WR: usize = BZ + HIDDEN_UNITS;
const UR: usize = WR + WI;
const BR: usize = UR + WH;
const WN: usize = BR + HIDDEN_UNITS;
const UN: usize = WN + WI;
const BN: usize = UN + WH;
const WO: usize = BN + HIDDEN_UNITS;
const BO: usize = WO + HIDDEN_UNITS * OUTPUT_CLASSES as usize;
pub const PARAMETER_COUNT: usize = BO + OUTPUT_CLASSES as usize;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ModelError {
    InvalidInput,
    NonFiniteValue,
    InvalidConfiguration,
    EmptyBatch,
    StepBudgetExceeded,
}
impl std::fmt::Display for ModelError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { write!(f, "{self:?}") }
}
impl std::error::Error for ModelError {}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TrainingConfig {
    pub learning_rate: f64,
    pub weight_decay: f64,
    pub max_steps: u64,
}
impl Default for TrainingConfig {
    fn default() -> Self { Self { learning_rate: 3e-3, weight_decay: 1e-3, max_steps: 20_000 } }
}
impl TrainingConfig {
    pub fn new(learning_rate: f64, weight_decay: f64, max_steps: u64) -> Result<Self, ModelError> {
        if !learning_rate.is_finite() || learning_rate <= 0.0
            || !weight_decay.is_finite() || weight_decay < 0.0
            || learning_rate * weight_decay >= 1.0 || max_steps == 0 {
            return Err(ModelError::InvalidConfiguration);
        }
        Ok(Self { learning_rate, weight_decay, max_steps })
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Metrics {
    pub cross_entropy: f64,
    pub accuracy: f64,
}

#[derive(Clone)]
struct StepCache {
    input: [f64; INPUT_EMBEDDING],
    previous: [f64; HIDDEN_UNITS],
    update: [f64; HIDDEN_UNITS],
    reset: [f64; HIDDEN_UNITS],
    candidate: [f64; HIDDEN_UNITS],
    state: [f64; HIDDEN_UNITS],
    token: u8,
    position: u8,
}

#[derive(Debug, Clone)]
pub struct Heart008Model {
    pub(super) params: Vec<f64>,
    first_moment: Vec<f64>,
    second_moment: Vec<f64>,
    steps: u64,
    config: TrainingConfig,
}
impl Heart008Model {
    pub fn new(seed: u64) -> Result<Self, ModelError> {
        Self::with_config(seed, TrainingConfig::default())
    }

    pub fn with_config(seed: u64, config: TrainingConfig) -> Result<Self, ModelError> {
        TrainingConfig::new(config.learning_rate, config.weight_decay, config.max_steps)?;
        let mut rng = SplitMix64::new(seed);
        let mut params = vec![0.0; PARAMETER_COUNT];
        for value in params.iter_mut().take(TASK_START).skip(TOKEN_START) { *value = rng.symmetric(0.15); }
        for value in params.iter_mut().take(POSITION_START).skip(TASK_START) { *value = rng.symmetric(0.15); }
        for value in params.iter_mut().take(WZ).skip(POSITION_START) { *value = rng.symmetric(0.15); }
        for (start, fan_in, fan_out, count) in [
            (WZ, INPUT_EMBEDDING, HIDDEN_UNITS, WI),
            (UZ, HIDDEN_UNITS, HIDDEN_UNITS, WH),
            (WR, INPUT_EMBEDDING, HIDDEN_UNITS, WI),
            (UR, HIDDEN_UNITS, HIDDEN_UNITS, WH),
            (WN, INPUT_EMBEDDING, HIDDEN_UNITS, WI),
            (UN, HIDDEN_UNITS, HIDDEN_UNITS, WH),
            (WO, HIDDEN_UNITS, OUTPUT_CLASSES as usize, HIDDEN_UNITS * OUTPUT_CLASSES as usize),
        ] {
            let limit = (6.0 / (fan_in + fan_out) as f64).sqrt();
            for value in &mut params[start..start + count] { *value = rng.symmetric(limit); }
        }
        if params.iter().any(|value| !value.is_finite()) { return Err(ModelError::NonFiniteValue); }
        Ok(Self {
            first_moment: vec![0.0; PARAMETER_COUNT],
            second_moment: vec![0.0; PARAMETER_COUNT],
            params,
            steps: 0,
            config,
        })
    }

    pub const fn parameter_count(&self) -> usize { PARAMETER_COUNT }

    pub const fn training_steps(&self) -> u64 { self.steps }

    pub fn train_batch(&mut self, rows: &[Example]) -> Result<(), ModelError> {
        if rows.is_empty() { return Err(ModelError::EmptyBatch); }
        if self.steps >= self.config.max_steps { return Err(ModelError::StepBudgetExceeded); }
        let mut gradient = vec![0.0; PARAMETER_COUNT];
        for row in rows {
            let (_, sample_gradient) = self.loss_and_gradient(row)?;
            for (total, sample) in gradient.iter_mut().zip(sample_gradient) { *total += sample; }
        }
        let batch_scale = 1.0 / rows.len() as f64;
        for value in &mut gradient { *value *= batch_scale; }
        let norm = gradient.iter().map(|value| value * value).sum::<f64>().sqrt();
        if !norm.is_finite() { return Err(ModelError::NonFiniteValue); }
        if norm > 1.0 {
            let scale = 1.0 / norm;
            for value in &mut gradient { *value *= scale; }
        }
        self.adam_step(&gradient);
        self.steps += 1;
        if self.params.iter().any(|value| !value.is_finite()) { return Err(ModelError::NonFiniteValue); }
        Ok(())
    }

    pub fn evaluate(&self, rows: &[Example]) -> Result<Metrics, ModelError> {
        if rows.is_empty() { return Err(ModelError::EmptyBatch); }
        let mut total_loss = 0.0;
        let mut correct = 0usize;
        for row in rows {
            total_loss += self.loss(row)?;
            correct += usize::from(self.predict(row)? == row.target);
        }
        let count = rows.len() as f64;
        Ok(Metrics { cross_entropy: total_loss / count, accuracy: correct as f64 / count })
    }

    fn adam_step(&mut self, gradient: &[f64]) {
        const BETA1: f64 = 0.9;
        const BETA2: f64 = 0.999;
        const EPSILON: f64 = 1e-8;
        let time = (self.steps + 1) as f64;
        let correction1 = 1.0 - BETA1.powf(time);
        let correction2 = 1.0 - BETA2.powf(time);
        for (index, &value) in gradient.iter().enumerate() {
            self.first_moment[index] = BETA1 * self.first_moment[index] + (1.0 - BETA1) * value;
            self.second_moment[index] = BETA2 * self.second_moment[index] + (1.0 - BETA2) * value * value;
            let first = self.first_moment[index] / correction1;
            let second = self.second_moment[index] / correction2;
            self.params[index] -= self.config.learning_rate * first / (second.sqrt() + EPSILON);
            if is_weight_parameter(index) {
                self.params[index] *= 1.0 - self.config.learning_rate * self.config.weight_decay;
            }
        }
    }

    fn forward(&self, row: &Example) -> Result<([f64; OUTPUT_CLASSES as usize], Vec<StepCache>), ModelError> {
        if row.symbols.len() < MIN_SEQUENCE_LEN || row.symbols.len() > MAX_SEQUENCE_LEN
            || row.target >= OUTPUT_CLASSES || row.symbols.iter().any(|&v| v >= VOCAB_SIZE) {
            return Err(ModelError::InvalidInput);
        }
        let task = row.task as usize;
        if task >= 3 { return Err(ModelError::InvalidInput); }
        let mut state = [0.0; HIDDEN_UNITS];
        let mut caches = Vec::with_capacity(row.symbols.len());
        for (position, &token) in row.symbols.iter().enumerate() {
            let mut input = [0.0; INPUT_EMBEDDING];
            let token_offset = TOKEN_START + token as usize * TOKEN_EMBEDDING;
            let task_offset = TASK_START + task * TASK_EMBEDDING;
            input[..TOKEN_EMBEDDING].copy_from_slice(&self.params[token_offset..token_offset + TOKEN_EMBEDDING]);
            input[TOKEN_EMBEDDING..TOKEN_EMBEDDING + TASK_EMBEDDING].copy_from_slice(&self.params[task_offset..task_offset + TASK_EMBEDDING]);
            let position_offset = POSITION_START + position * POSITION_EMBEDDING;
            input[TOKEN_EMBEDDING + TASK_EMBEDDING..].copy_from_slice(&self.params[position_offset..position_offset + POSITION_EMBEDDING]);
            let previous = state;
            let update = self.gate(&input, &previous, WZ, UZ, BZ, true);
            let reset = self.gate(&input, &previous, WR, UR, BR, true);
            let mut reset_state = [0.0; HIDDEN_UNITS];
            for i in 0..HIDDEN_UNITS { reset_state[i] = reset[i] * previous[i]; }
            let candidate = self.candidate(&input, &reset_state);
            for i in 0..HIDDEN_UNITS { state[i] = (1.0 - update[i]) * previous[i] + update[i] * candidate[i]; }
            caches.push(StepCache { input, previous, update, reset, candidate, state, token, position: position as u8 });
        }
        let final_state = &state;
        let mut logits = [0.0; OUTPUT_CLASSES as usize];
        for class in 0..OUTPUT_CLASSES as usize {
            let mut value = self.params[BO + class];
            for hidden in 0..HIDDEN_UNITS { value += final_state[hidden] * self.params[WO + hidden * OUTPUT_CLASSES as usize + class]; }
            logits[class] = value;
        }
        if logits.iter().any(|value| !value.is_finite()) { return Err(ModelError::NonFiniteValue); }
        Ok((logits, caches))
    }

    fn gate(&self, input: &[f64; INPUT_EMBEDDING], previous: &[f64; HIDDEN_UNITS], wi: usize, wh: usize, bias: usize, sigmoid: bool) -> [f64; HIDDEN_UNITS] {
        let mut output = [0.0; HIDDEN_UNITS];
        for j in 0..HIDDEN_UNITS {
            let mut value = self.params[bias + j];
            for i in 0..INPUT_EMBEDDING { value += input[i] * self.params[wi + i * HIDDEN_UNITS + j]; }
            for i in 0..HIDDEN_UNITS { value += previous[i] * self.params[wh + i * HIDDEN_UNITS + j]; }
            output[j] = if sigmoid { logistic(value) } else { value.tanh() };
        }
        output
    }

    fn candidate(&self, input: &[f64; INPUT_EMBEDDING], reset_state: &[f64; HIDDEN_UNITS]) -> [f64; HIDDEN_UNITS] {
        let mut output = [0.0; HIDDEN_UNITS];
        for j in 0..HIDDEN_UNITS {
            let mut value = self.params[BN + j];
            for i in 0..INPUT_EMBEDDING { value += input[i] * self.params[WN + i * HIDDEN_UNITS + j]; }
            for i in 0..HIDDEN_UNITS { value += reset_state[i] * self.params[UN + i * HIDDEN_UNITS + j]; }
            output[j] = value.tanh();
        }
        output
    }

    pub fn probabilities(&self, row: &Example) -> Result<[f64; OUTPUT_CLASSES as usize], ModelError> {
        let (logits, _) = self.forward(row)?;
        let max = logits.iter().copied().fold(f64::NEG_INFINITY, f64::max);
        let mut probabilities = [0.0; OUTPUT_CLASSES as usize];
        let mut sum = 0.0;
        for i in 0..OUTPUT_CLASSES as usize { probabilities[i] = (logits[i] - max).exp(); sum += probabilities[i]; }
        for probability in &mut probabilities { *probability /= sum; }
        Ok(probabilities)
    }

    pub fn predict(&self, row: &Example) -> Result<u8, ModelError> {
        Ok(self.probabilities(row)?.iter().enumerate()
            .max_by(|a, b| a.1.total_cmp(b.1)).map(|(index, _)| index as u8).unwrap_or(0))
    }

    pub fn loss(&self, row: &Example) -> Result<f64, ModelError> {
        let (logits, _) = self.forward(row)?;
        let max = logits.iter().copied().fold(f64::NEG_INFINITY, f64::max);
        let sum: f64 = logits.iter().map(|value| (value - max).exp()).sum();
        Ok(max + sum.ln() - logits[row.target as usize])
    }

    pub fn loss_and_gradient(&self, row: &Example) -> Result<(f64, Vec<f64>), ModelError> {
        let (logits, caches) = self.forward(row)?;
        let max = logits.iter().copied().fold(f64::NEG_INFINITY, f64::max);
        let mut probabilities = [0.0; OUTPUT_CLASSES as usize];
        let mut sum = 0.0;
        for i in 0..OUTPUT_CLASSES as usize { probabilities[i] = (logits[i] - max).exp(); sum += probabilities[i]; }
        for probability in &mut probabilities { *probability /= sum; }
        let loss = max + sum.ln() - logits[row.target as usize];
        probabilities[row.target as usize] -= 1.0;

        let mut gradient = vec![0.0; PARAMETER_COUNT];
        let mut dh = [0.0; HIDDEN_UNITS];
        let final_state = &caches[caches.len() - 1].state;
        for class in 0..OUTPUT_CLASSES as usize {
            gradient[BO + class] += probabilities[class];
            for hidden in 0..HIDDEN_UNITS {
                gradient[WO + hidden * OUTPUT_CLASSES as usize + class] += final_state[hidden] * probabilities[class];
                dh[hidden] += self.params[WO + hidden * OUTPUT_CLASSES as usize + class] * probabilities[class];
            }
        }

        let task = row.task as usize;
        for step in (0..caches.len()).rev() {
            let cache = &caches[step];
            let mut d_previous = [0.0; HIDDEN_UNITS];
            let mut dz_pre = [0.0; HIDDEN_UNITS];
            let mut dr_pre = [0.0; HIDDEN_UNITS];
            let mut dn_pre = [0.0; HIDDEN_UNITS];
            let mut d_reset_state = [0.0; HIDDEN_UNITS];

            for h in 0..HIDDEN_UNITS {
                let d_candidate = dh[h] * cache.update[h];
                dz_pre[h] = dh[h] * (cache.candidate[h] - cache.previous[h]) * cache.update[h] * (1.0 - cache.update[h]);
                d_previous[h] = dh[h] * (1.0 - cache.update[h]);
                dn_pre[h] = d_candidate * (1.0 - cache.candidate[h] * cache.candidate[h]);
            }

            for h in 0..HIDDEN_UNITS {
                gradient[BN + h] += dn_pre[h];
                for i in 0..INPUT_EMBEDDING { gradient[WN + i * HIDDEN_UNITS + h] += cache.input[i] * dn_pre[h]; }
                for recurrent in 0..HIDDEN_UNITS {
                    let reset_previous = cache.reset[recurrent] * cache.previous[recurrent];
                    gradient[UN + recurrent * HIDDEN_UNITS + h] += reset_previous * dn_pre[h];
                    d_reset_state[recurrent] += self.params[UN + recurrent * HIDDEN_UNITS + h] * dn_pre[h];
                }
            }

            for recurrent in 0..HIDDEN_UNITS {
                let d_reset = d_reset_state[recurrent] * cache.previous[recurrent];
                d_previous[recurrent] += d_reset_state[recurrent] * cache.reset[recurrent];
                dr_pre[recurrent] = d_reset * cache.reset[recurrent] * (1.0 - cache.reset[recurrent]);
            }

            for h in 0..HIDDEN_UNITS {
                gradient[BZ + h] += dz_pre[h];
                gradient[BR + h] += dr_pre[h];
                for i in 0..INPUT_EMBEDDING {
                    gradient[WZ + i * HIDDEN_UNITS + h] += cache.input[i] * dz_pre[h];
                    gradient[WR + i * HIDDEN_UNITS + h] += cache.input[i] * dr_pre[h];
                }
                for recurrent in 0..HIDDEN_UNITS {
                    gradient[UZ + recurrent * HIDDEN_UNITS + h] += cache.previous[recurrent] * dz_pre[h];
                    gradient[UR + recurrent * HIDDEN_UNITS + h] += cache.previous[recurrent] * dr_pre[h];
                    d_previous[recurrent] += self.params[UZ + recurrent * HIDDEN_UNITS + h] * dz_pre[h]
                        + self.params[UR + recurrent * HIDDEN_UNITS + h] * dr_pre[h];
                }
            }

            let token_offset = TOKEN_START + cache.token as usize * TOKEN_EMBEDDING;
            for i in 0..TOKEN_EMBEDDING {
                for h in 0..HIDDEN_UNITS {
                    gradient[token_offset + i] += self.params[WZ + i * HIDDEN_UNITS + h] * dz_pre[h]
                        + self.params[WR + i * HIDDEN_UNITS + h] * dr_pre[h]
                        + self.params[WN + i * HIDDEN_UNITS + h] * dn_pre[h];
                }
            }
            let task_offset = TASK_START + task * TASK_EMBEDDING;
            for i in 0..TASK_EMBEDDING {
                let input_index = TOKEN_EMBEDDING + i;
                for h in 0..HIDDEN_UNITS {
                    gradient[task_offset + i] += self.params[WZ + input_index * HIDDEN_UNITS + h] * dz_pre[h]
                        + self.params[WR + input_index * HIDDEN_UNITS + h] * dr_pre[h]
                        + self.params[WN + input_index * HIDDEN_UNITS + h] * dn_pre[h];
                }
            }
            let position_offset = POSITION_START + cache.position as usize * POSITION_EMBEDDING;
            for i in 0..POSITION_EMBEDDING {
                let input_index = TOKEN_EMBEDDING + TASK_EMBEDDING + i;
                for h in 0..HIDDEN_UNITS {
                    gradient[position_offset + i] += self.params[WZ + input_index * HIDDEN_UNITS + h] * dz_pre[h]
                        + self.params[WR + input_index * HIDDEN_UNITS + h] * dr_pre[h]
                        + self.params[WN + input_index * HIDDEN_UNITS + h] * dn_pre[h];
                }
            }
            dh = d_previous;
        }
        if !loss.is_finite() || gradient.iter().any(|value| !value.is_finite()) { return Err(ModelError::NonFiniteValue); }
        Ok((loss, gradient))
    }
}


fn is_weight_parameter(index: usize) -> bool {
    (TOKEN_START..WZ).contains(&index)
        || (WZ..BZ).contains(&index)
        || (WR..BR).contains(&index)
        || (WN..BN).contains(&index)
        || (WO..BO).contains(&index)
}

fn logistic(value: f64) -> f64 {
    if value >= 0.0 { 1.0 / (1.0 + (-value).exp()) }
    else { let exp = value.exp(); exp / (1.0 + exp) }
}
struct SplitMix64(u64);
impl SplitMix64 {
    fn new(seed: u64) -> Self { Self(seed ^ 0xD1B5_4A32_D192_ED03) }
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut value = self.0;
        value = (value ^ (value >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        value = (value ^ (value >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        value ^ (value >> 31)
    }
    fn symmetric(&mut self, bound: f64) -> f64 {
        let unit = (self.next() >> 11) as f64 / ((1u64 << 53) as f64);
        (unit * 2.0 - 1.0) * bound
    }
}
