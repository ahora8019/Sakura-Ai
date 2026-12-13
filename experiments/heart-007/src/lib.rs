//! HEART-007: a compact, single-layer GRU for ordered three-symbol tasks.

use heart006_experiment::{Example, DatasetSplit};
use std::f64::consts::TAU;

pub const INPUT_SIZE: usize = 9;
pub const HIDDEN_UNITS: usize = 12;
pub const OUTPUT_CLASSES: usize = 6;
pub const PARAMETER_COUNT: usize = 870;
pub const BATCH_SIZE: usize = 16;
pub const MAX_TRAINING_STEPS: u32 = 100_000;

const WI: usize = INPUT_SIZE * HIDDEN_UNITS;
const WH: usize = HIDDEN_UNITS * HIDDEN_UNITS;
const WZ: usize = 0;
const UZ: usize = WZ + WI;
const BZ: usize = UZ + WH;
const WR: usize = BZ + HIDDEN_UNITS;
const UR: usize = WR + WI;
const BR: usize = UR + WH;
const WN: usize = BR + HIDDEN_UNITS;
const UN: usize = WN + WI;
const BN: usize = UN + WH;
const WO: usize = BN + HIDDEN_UNITS;
const BO: usize = WO + HIDDEN_UNITS * OUTPUT_CLASSES;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TrainingConfig {
    pub learning_rate: f64,
    pub weight_decay: f64,
}
impl Default for TrainingConfig {
    fn default() -> Self {
        Self { learning_rate: 3e-3, weight_decay: 1e-3 }
    }
}
impl TrainingConfig {
    pub fn new(learning_rate: f64, weight_decay: f64) -> Result<Self, ModelError> {
        if !learning_rate.is_finite() || learning_rate <= 0.0
            || !weight_decay.is_finite() || weight_decay < 0.0
            || learning_rate * weight_decay >= 1.0 {
            return Err(ModelError::InvalidConfiguration);
        }
        Ok(Self { learning_rate, weight_decay })
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ModelError { InvalidInput, StepBudgetExceeded, InvalidConfiguration, NonFiniteParameter }
impl std::fmt::Display for ModelError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { write!(f, "{self:?}") }
}
impl std::error::Error for ModelError {}

#[derive(Clone)]
struct StepCache {
    input: [f64; INPUT_SIZE],
    previous: [f64; HIDDEN_UNITS],
    update: [f64; HIDDEN_UNITS],
    reset: [f64; HIDDEN_UNITS],
    candidate: [f64; HIDDEN_UNITS],
    state: [f64; HIDDEN_UNITS],
}

#[derive(Debug, Clone)]
pub struct Heart007Model {
    params: Vec<f64>,
    first: Vec<f64>,
    second: Vec<f64>,
    steps: u64,
    config: TrainingConfig,
}
impl Heart007Model {
    pub fn new(seed: u64) -> Result<Self, ModelError> {
        Self::with_config(seed, TrainingConfig::default())
    }
    pub fn with_config(seed: u64, config: TrainingConfig) -> Result<Self, ModelError> {
        TrainingConfig::new(config.learning_rate, config.weight_decay)?;
        let mut rng = SplitMix64::new(seed);
        let mut params = vec![0.0; PARAMETER_COUNT];
        for (start, fan_in, fan_out, count) in [
            (WZ, INPUT_SIZE, HIDDEN_UNITS, WI),
            (UZ, HIDDEN_UNITS, HIDDEN_UNITS, WH),
            (WR, INPUT_SIZE, HIDDEN_UNITS, WI),
            (UR, HIDDEN_UNITS, HIDDEN_UNITS, WH),
            (WN, INPUT_SIZE, HIDDEN_UNITS, WI),
            (UN, HIDDEN_UNITS, HIDDEN_UNITS, WH),
            (WO, HIDDEN_UNITS, OUTPUT_CLASSES, HIDDEN_UNITS * OUTPUT_CLASSES),
        ] {
            let samples = xavier_normal(fan_in, fan_out, count, &mut rng)?;
            params[start..start + count].copy_from_slice(&samples);
        }
        debug_assert_eq!(BO + OUTPUT_CLASSES, PARAMETER_COUNT);
        Ok(Self { params, first: vec![0.0; PARAMETER_COUNT], second: vec![0.0; PARAMETER_COUNT], steps: 0, config })
    }
    pub const fn parameter_count(&self) -> usize { PARAMETER_COUNT }
    pub const fn training_steps(&self) -> u64 { self.steps }

    fn forward(&self, row: Example) -> Result<([f64; OUTPUT_CLASSES], Vec<StepCache>), ModelError> {
        if row.x >= 6 || row.y >= 6 || row.z >= 6 || row.target >= OUTPUT_CLASSES as u8 {
            return Err(ModelError::InvalidInput);
        }
        let symbols = [row.x, row.y, row.z];
        let mut state = [0.0; HIDDEN_UNITS];
        let mut caches = Vec::with_capacity(3);
        for symbol in symbols {
            let mut input = [0.0; INPUT_SIZE];
            input[row.pattern as usize] = 1.0;
            input[3 + symbol as usize] = 1.0;
            let previous = state;
            let update = self.gate(&input, &previous, WZ, UZ, BZ, true);
            let reset = self.gate(&input, &previous, WR, UR, BR, true);
            let mut reset_state = [0.0; HIDDEN_UNITS];
            for i in 0..HIDDEN_UNITS { reset_state[i] = reset[i] * previous[i]; }
            let candidate = self.gate_candidate(&input, &reset_state);
            for i in 0..HIDDEN_UNITS {
                state[i] = (1.0 - update[i]) * previous[i] + update[i] * candidate[i];
            }
            caches.push(StepCache { input, previous, update, reset, candidate, state });
        }
        let mut logits = [0.0; OUTPUT_CLASSES];
        for c in 0..OUTPUT_CLASSES {
            let mut value = self.params[BO + c];
            for h in 0..HIDDEN_UNITS { value += state[h] * self.params[WO + h * OUTPUT_CLASSES + c]; }
            logits[c] = value;
        }
        if logits.iter().any(|v| !v.is_finite()) { return Err(ModelError::NonFiniteParameter); }
        Ok((logits, caches))
    }
    fn gate(&self, input: &[f64; INPUT_SIZE], previous: &[f64; HIDDEN_UNITS], wi: usize, wh: usize, bias: usize, sigmoid: bool) -> [f64; HIDDEN_UNITS] {
        let mut out = [0.0; HIDDEN_UNITS];
        for j in 0..HIDDEN_UNITS {
            let mut value = self.params[bias + j];
            for i in 0..INPUT_SIZE { value += input[i] * self.params[wi + i * HIDDEN_UNITS + j]; }
            for i in 0..HIDDEN_UNITS { value += previous[i] * self.params[wh + i * HIDDEN_UNITS + j]; }
            out[j] = if sigmoid { logistic(value) } else { value.tanh() };
        }
        out
    }
    fn gate_candidate(&self, input: &[f64; INPUT_SIZE], reset_state: &[f64; HIDDEN_UNITS]) -> [f64; HIDDEN_UNITS] {
        let mut out = [0.0; HIDDEN_UNITS];
        for j in 0..HIDDEN_UNITS {
            let mut value = self.params[BN + j];
            for i in 0..INPUT_SIZE { value += input[i] * self.params[WN + i * HIDDEN_UNITS + j]; }
            for i in 0..HIDDEN_UNITS { value += reset_state[i] * self.params[UN + i * HIDDEN_UNITS + j]; }
            out[j] = value.tanh();
        }
        out
    }
    pub fn probabilities(&self, row: Example) -> [f64; OUTPUT_CLASSES] {
        let (logits, _) = self.forward(row).expect("valid example and finite model");
        let max = logits.iter().copied().fold(f64::NEG_INFINITY, f64::max);
        let mut p = [0.0; OUTPUT_CLASSES];
        let mut sum = 0.0;
        for i in 0..OUTPUT_CLASSES { p[i] = (logits[i] - max).exp(); sum += p[i]; }
        for value in &mut p { *value /= sum; }
        p
    }
    pub fn predict(&self, row: Example) -> u8 {
        self.probabilities(row).iter().enumerate()
            .max_by(|a,b| a.1.total_cmp(b.1)).map(|(i,_)| i as u8).unwrap_or(0)
    }
    pub fn evaluate(&self, rows: &[Example]) -> Metrics {
        if rows.is_empty() { return Metrics { cross_entropy: f64::NAN, accuracy: f64::NAN }; }
        let mut loss = 0.0;
        let mut correct = 0usize;
        for row in rows {
            let p = self.probabilities(*row);
            loss -= p[row.target as usize].max(1e-15).ln();
            correct += usize::from(self.predict(*row) == row.target);
        }
        Metrics { cross_entropy: loss / rows.len() as f64, accuracy: correct as f64 / rows.len() as f64 }
    }

    #[cfg(test)]
    fn loss(&self, row: Example) -> Result<f64, ModelError> {
        let (logits, _) = self.forward(row)?;
        let max = logits.iter().copied().fold(f64::NEG_INFINITY, f64::max);
        let sum: f64 = logits.iter().map(|value| (value - max).exp()).sum();
        let log_partition = max + sum.ln();
        Ok(log_partition - logits[row.target as usize])
    }

    fn loss_and_gradient(&self, row: Example) -> Result<(f64, Vec<f64>), ModelError> {
        let (logits, cache) = self.forward(row)?;
        let max = logits.iter().copied().fold(f64::NEG_INFINITY, f64::max);
        let mut probs = [0.0; OUTPUT_CLASSES];
        let mut sum = 0.0;
        for i in 0..OUTPUT_CLASSES {
            probs[i] = (logits[i] - max).exp();
            sum += probs[i];
        }
        for probability in &mut probs { *probability /= sum; }
        let loss = max + sum.ln() - logits[row.target as usize];
        probs[row.target as usize] -= 1.0;

        let mut gradient = vec![0.0; PARAMETER_COUNT];
        let mut dh = [0.0; HIDDEN_UNITS];
        let final_state = &cache[2].state;
        for class in 0..OUTPUT_CLASSES {
            gradient[BO + class] += probs[class];
            for hidden in 0..HIDDEN_UNITS {
                gradient[WO + hidden * OUTPUT_CLASSES + class] += final_state[hidden] * probs[class];
                dh[hidden] += self.params[WO + hidden * OUTPUT_CLASSES + class] * probs[class];
            }
        }

        for step in (0..3).rev() {
            let state = &cache[step];
            let mut d_previous = [0.0; HIDDEN_UNITS];
            let mut d_update_pre = [0.0; HIDDEN_UNITS];
            let mut d_reset_pre = [0.0; HIDDEN_UNITS];
            let mut d_candidate_pre = [0.0; HIDDEN_UNITS];
            let mut d_reset_state = [0.0; HIDDEN_UNITS];

            for hidden in 0..HIDDEN_UNITS {
                let d_candidate = dh[hidden] * state.update[hidden];
                d_update_pre[hidden] = dh[hidden]
                    * (state.candidate[hidden] - state.previous[hidden])
                    * state.update[hidden] * (1.0 - state.update[hidden]);
                d_previous[hidden] = dh[hidden] * (1.0 - state.update[hidden]);
                d_candidate_pre[hidden] =
                    d_candidate * (1.0 - state.candidate[hidden] * state.candidate[hidden]);
            }

            for hidden in 0..HIDDEN_UNITS {
                gradient[BN + hidden] += d_candidate_pre[hidden];
                for input in 0..INPUT_SIZE {
                    gradient[WN + input * HIDDEN_UNITS + hidden] +=
                        state.input[input] * d_candidate_pre[hidden];
                }
                for recurrent in 0..HIDDEN_UNITS {
                    let reset_previous = state.reset[recurrent] * state.previous[recurrent];
                    gradient[UN + recurrent * HIDDEN_UNITS + hidden] +=
                        reset_previous * d_candidate_pre[hidden];
                    d_reset_state[recurrent] +=
                        self.params[UN + recurrent * HIDDEN_UNITS + hidden] * d_candidate_pre[hidden];
                }
            }

            for recurrent in 0..HIDDEN_UNITS {
                let d_reset = d_reset_state[recurrent] * state.previous[recurrent];
                d_previous[recurrent] += d_reset_state[recurrent] * state.reset[recurrent];
                d_reset_pre[recurrent] =
                    d_reset * state.reset[recurrent] * (1.0 - state.reset[recurrent]);
            }

            for hidden in 0..HIDDEN_UNITS {
                gradient[BZ + hidden] += d_update_pre[hidden];
                gradient[BR + hidden] += d_reset_pre[hidden];
                for input in 0..INPUT_SIZE {
                    gradient[WZ + input * HIDDEN_UNITS + hidden] +=
                        state.input[input] * d_update_pre[hidden];
                    gradient[WR + input * HIDDEN_UNITS + hidden] +=
                        state.input[input] * d_reset_pre[hidden];
                }
                for recurrent in 0..HIDDEN_UNITS {
                    gradient[UZ + recurrent * HIDDEN_UNITS + hidden] +=
                        state.previous[recurrent] * d_update_pre[hidden];
                    gradient[UR + recurrent * HIDDEN_UNITS + hidden] +=
                        state.previous[recurrent] * d_reset_pre[hidden];
                    d_previous[recurrent] +=
                        self.params[UZ + recurrent * HIDDEN_UNITS + hidden] * d_update_pre[hidden]
                        + self.params[UR + recurrent * HIDDEN_UNITS + hidden] * d_reset_pre[hidden];
                }
            }
            dh = d_previous;
        }
        if !loss.is_finite() || gradient.iter().any(|value| !value.is_finite()) {
            return Err(ModelError::NonFiniteParameter);
        }
        Ok((loss, gradient))
    }

    pub fn train(&mut self, split: &DatasetSplit, count: u32) -> Result<(), ModelError> {
        if split.train.is_empty() || split.validation.is_empty() || split.held_out.is_empty() { return Err(ModelError::InvalidInput); }
        let end = self.steps.checked_add(u64::from(count)).ok_or(ModelError::StepBudgetExceeded)?;
        if end > u64::from(MAX_TRAINING_STEPS) { return Err(ModelError::StepBudgetExceeded); }
        for _ in 0..count {
            let mut gradient = vec![0.0; PARAMETER_COUNT];
            let start = (self.steps as usize * BATCH_SIZE) % split.train.len();
            for offset in 0..BATCH_SIZE {
                let row = split.train[(start + offset) % split.train.len()];
                let (_, sample_gradient) = self.loss_and_gradient(row)?;
                for (total, sample) in gradient.iter_mut().zip(sample_gradient) {
                    *total += sample;
                }
            }
            self.adam_step(&gradient);
            self.steps += 1;
            if self.params.iter().any(|v| !v.is_finite()) { return Err(ModelError::NonFiniteParameter); }
        }
        Ok(())
    }
    fn adam_step(&mut self, gradient: &[f64]) {
        let t = self.steps + 1;
        let b1 = 0.9_f64;
        let b2 = 0.999_f64;
        let correction1 = 1.0 - b1.powf(t as f64);
        let correction2 = 1.0 - b2.powf(t as f64);
        for i in 0..PARAMETER_COUNT {
            let g = gradient[i] / BATCH_SIZE as f64;
            self.first[i] = b1 * self.first[i] + (1.0 - b1) * g;
            self.second[i] = b2 * self.second[i] + (1.0 - b2) * g * g;
            let update = (self.first[i] / correction1) / ((self.second[i] / correction2).sqrt() + 1e-8);
            self.params[i] -= self.config.learning_rate * update;
            if i < BZ || (WR..BR).contains(&i) || (WN..BN).contains(&i) || (WO..BO).contains(&i) { self.params[i] *= 1.0 - self.config.learning_rate * self.config.weight_decay; }
        }
    }
}
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Metrics { pub cross_entropy: f64, pub accuracy: f64 }

fn logistic(x: f64) -> f64 {
    if x >= 0.0 { 1.0 / (1.0 + (-x).exp()) } else { let e = x.exp(); e / (1.0 + e) }
}
fn xavier_normal(fan_in: usize, fan_out: usize, count: usize, rng: &mut SplitMix64) -> Result<Vec<f64>, ModelError> {
    let std = (2.0 / (fan_in + fan_out) as f64).sqrt();
    let mut values = Vec::with_capacity(count);
    while values.len() < count {
        let u1 = rng.next_unit().max(f64::MIN_POSITIVE);
        let u2 = rng.next_unit();
        let radius = (-2.0 * u1.ln()).sqrt();
        let angle = TAU * u2;
        values.push(radius * angle.cos() * std);
        if values.len() < count { values.push(radius * angle.sin() * std); }
    }
    if values.iter().any(|v| !v.is_finite()) { return Err(ModelError::NonFiniteParameter); }
    Ok(values)
}
struct SplitMix64 { state: u64 }
impl SplitMix64 {
    fn new(seed: u64) -> Self { Self { state: seed ^ 0xA076_1D64_78BD_642F } }
    fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    fn next_unit(&mut self) -> f64 { ((self.next_u64() >> 11) as f64 + 0.5) / ((1u64 << 53) as f64) }
}


#[cfg(test)]
mod gradient_tests {
    use super::*;
    use heart006_experiment::split_dataset;

    #[test]
    fn bptt_gradients_match_central_finite_differences_across_all_gru_gate_families() {
        let split = split_dataset(42).unwrap();
        let row = split.train[17];
        let model = Heart007Model::new(123).unwrap();
        let (_, analytical) = model.loss_and_gradient(row).unwrap();
        let indexes = [
            WZ + 3 * HIDDEN_UNITS + 2,
            UZ + 4 * HIDDEN_UNITS + 5,
            BZ + 1,
            WR + 2 * HIDDEN_UNITS + 4,
            UR + 3 * HIDDEN_UNITS + 6,
            BR + 2,
            WN + 5 * HIDDEN_UNITS + 7,
            UN + 2 * HIDDEN_UNITS + 8,
            BN + 3,
            WO + 4 * OUTPUT_CLASSES + 2,
            BO + 1,
        ];
        let epsilon = 1e-6;
        for index in indexes {
            let mut plus = model.clone();
            plus.params[index] += epsilon;
            let mut minus = model.clone();
            minus.params[index] -= epsilon;
            let numerical = (plus.loss(row).unwrap() - minus.loss(row).unwrap()) / (2.0 * epsilon);
            let error = (analytical[index] - numerical).abs();
            let scale = analytical[index].abs().max(numerical.abs()).max(1e-7);
            assert!(
                error / scale < 2e-4 || error < 2e-7,
                "gradient mismatch at parameter {index}: analytical={}, numerical={}, relative_error={}",
                analytical[index], numerical, error / scale
            );
        }
    }
}
