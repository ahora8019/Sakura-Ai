use serde::{Deserialize, Serialize};
use sakura_transformer::AdamConfig;

pub const EXPERIMENT_EPOCHS: u32 = 20;
pub const BATCH_SIZE: usize = 4;
pub const CONTEXT_LENGTH: usize = 32;
pub const EXPERIMENT_SEED: u64 = 0x53414B555241012;
pub const SPLIT_SEED: u64 = 0x53414B555241013;
pub const VALIDATION_EPOCHS: [u32; 7] = [0, 1, 2, 5, 10, 15, 20];

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ModelConfigRecord {
    pub context_length: usize,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ExperimentConfig {
    pub epochs: u32,
    pub batch_size: usize,
    pub learning_rate: f64,
    pub context_length: usize,
    pub seed: u64,
    pub weight_decay: f64,
    pub split_seed: u64,
    pub model_config: ModelConfigRecord,
}

impl Default for ExperimentConfig {
    fn default() -> Self {
        let optimizer = AdamConfig::default();
        Self {
            epochs: EXPERIMENT_EPOCHS,
            batch_size: BATCH_SIZE,
            learning_rate: optimizer.learning_rate,
            context_length: CONTEXT_LENGTH,
            seed: EXPERIMENT_SEED,
            weight_decay: optimizer.weight_decay,
            split_seed: SPLIT_SEED,
            model_config: ModelConfigRecord {
                context_length: CONTEXT_LENGTH,
            },
        }
    }
}

impl ExperimentConfig {
    pub fn adam_config(&self) -> AdamConfig {
        let mut config = AdamConfig::default();
        config.learning_rate = self.learning_rate;
        config.weight_decay = self.weight_decay;
        config
    }
}
