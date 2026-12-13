use super::{Example, MAX_SEQUENCE_LEN, MIN_SEQUENCE_LEN, OUTPUT_CLASSES, VOCAB_SIZE};

pub const TOKEN_EMBEDDING: usize = 4;
pub const TASK_EMBEDDING: usize = 2;
pub const INPUT_EMBEDDING: usize = TOKEN_EMBEDDING + TASK_EMBEDDING;
pub const HIDDEN_UNITS: usize = 8;
const TOKEN_START: usize = 0;
const TASK_START: usize = TOKEN_START + VOCAB_SIZE as usize * TOKEN_EMBEDDING;
const WZ: usize = TASK_START + 3 * TASK_EMBEDDING;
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
}
impl std::fmt::Display for ModelError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { write!(f, "{self:?}") }
}
impl std::error::Error for ModelError {}

#[derive(Clone)]
struct StepCache {
    input: [f64; INPUT_EMBEDDING],
    previous: [f64; HIDDEN_UNITS],
    update: [f64; HIDDEN_UNITS],
    reset: [f64; HIDDEN_UNITS],
    candidate: [f64; HIDDEN_UNITS],
    state: [f64; HIDDEN_UNITS],
    token: u8,
}

#[derive(Debug, Clone)]
pub struct Heart008Model {
    pub(super) params: Vec<f64>,
}
impl Heart008Model {
    pub fn new(seed: u64) -> Result<Self, ModelError> {
        let mut rng = SplitMix64::new(seed);
        let mut params = vec![0.0; PARAMETER_COUNT];
        for value in params.iter_mut().take(TASK_START).skip(TOKEN_START) { *value = rng.symmetric(0.15); }
        for value in params.iter_mut().take(WZ).skip(TASK_START) { *value = rng.symmetric(0.15); }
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
        Ok(Self { params })
    }

    pub const fn parameter_count(&self) -> usize { PARAMETER_COUNT }

    fn forward(&self, row: &Example) -> Result<([f64; OUTPUT_CLASSES as usize], Vec<StepCache>), ModelError> {
        if row.symbols.len() < MIN_SEQUENCE_LEN || row.symbols.len() > MAX_SEQUENCE_LEN
            || row.target >= OUTPUT_CLASSES || row.symbols.iter().any(|&v| v >= VOCAB_SIZE) {
            return Err(ModelError::InvalidInput);
        }
        let task = row.task as usize;
        if task >= 3 { return Err(ModelError::InvalidInput); }
        let mut state = [0.0; HIDDEN_UNITS];
        let mut caches = Vec::with_capacity(row.symbols.len());
        for &token in &row.symbols {
            let mut input = [0.0; INPUT_EMBEDDING];
            let token_offset = TOKEN_START + token as usize * TOKEN_EMBEDDING;
            let task_offset = TASK_START + task * TASK_EMBEDDING;
            input[..TOKEN_EMBEDDING].copy_from_slice(&self.params[token_offset..token_offset + TOKEN_EMBEDDING]);
            input[TOKEN_EMBEDDING..].copy_from_slice(&self.params[task_offset..task_offset + TASK_EMBEDDING]);
            let previous = state;
            let update = self.gate(&input, &previous, WZ, UZ, BZ, true);
            let reset = self.gate(&input, &previous, WR, UR, BR, true);
            let mut reset_state = [0.0; HIDDEN_UNITS];
            for i in 0..HIDDEN_UNITS { reset_state[i] = reset[i] * previous[i]; }
            let candidate = self.candidate(&input, &reset_state);
            for i in 0..HIDDEN_UNITS { state[i] = (1.0 - update[i]) * previous[i] + update[i] * candidate[i]; }
            caches.push(StepCache { input, previous, update, reset, candidate, state, token });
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
            dh = d_previous;
        }
        if !loss.is_finite() || gradient.iter().any(|value| !value.is_finite()) { return Err(ModelError::NonFiniteValue); }
        Ok((loss, gradient))
    }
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
