//! HEART-011: a small, dependency-free, decoder-only Transformer inference prototype.
//! Token IDs follow HEART-009's byte-level base vocabulary (0..=255).

pub mod corpus_io;
pub mod data;
pub mod run_manifest;

pub const BYTE_VOCAB_SIZE: usize = 256;
/// Maximum number of bytes that one generation request may append.
pub const MAX_GENERATION_TOKENS: usize = 1024;
pub const HEART009_BYTE_TOKENIZER_ID: &str = "heart009.byte-only.v1";
pub const HEART009_BYTE_TOKENIZER_PROFILE: &str = "utf8-byte-bpe-v1";
pub const HEART009_BYTE_TOKENIZER_SHA256: [u8; 32] = [
    0xc6, 0xb6, 0x93, 0x71, 0x29, 0xe7, 0x2e, 0x5c, 0xca, 0x14, 0x69, 0x35, 0x77, 0x44, 0x13, 0x9c,
    0x91, 0xdd, 0x96, 0x20, 0x5a, 0x0d, 0x92, 0x2f, 0xd8, 0x10, 0xdd, 0x3c, 0x1d, 0x7f, 0xa9, 0x9c,
];
const HIDDEN: usize = 64;
const HEADS: usize = 4;
const FFN: usize = 128;
const CHECKPOINT_MAGIC: &[u8; 8] = b"SKH01101";
const TRAINING_CHECKPOINT_MAGIC: &[u8; 8] = b"SKT01101";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DecoderConfig {
    pub context_length: usize,
}

impl Default for DecoderConfig {
    fn default() -> Self {
        Self { context_length: 64 }
    }
}

/// Controls seeded categorical decoding over the byte vocabulary.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GenerationConfig {
    /// Positive finite divisor applied to logits before softmax.
    pub temperature: f64,
    /// Number of highest-scoring tokens retained before nucleus filtering (1..=256).
    pub top_k: usize,
    /// Minimum cumulative probability mass retained after top-k filtering (0, 1].
    pub top_p: f64,
}

impl Default for GenerationConfig {
    fn default() -> Self {
        Self {
            temperature: 1.0,
            top_k: 40,
            top_p: 1.0,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModelError {
    EmptyInput,
    ContextTooLong,
    TokenOutOfRange,
    InvalidConfiguration,
    InsufficientSequence,
    ShapeMismatch,
    TargetOutOfRange,
    InvalidLogits,
    InvalidCheckpoint,
    GenerationLimitExceeded,
}

impl std::fmt::Display for ModelError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let message = match self {
            Self::EmptyInput => "input must not be empty",
            Self::ContextTooLong => "input exceeds the configured context length",
            Self::TokenOutOfRange => "token ID is outside the byte vocabulary",
            Self::InvalidConfiguration => "invalid decoder configuration",
            Self::InsufficientSequence => "at least two tokens are required",
            Self::ShapeMismatch => "tensor or target dimensions do not match",
            Self::TargetOutOfRange => "target ID is outside the output vocabulary",
            Self::InvalidLogits => "model produced non-finite logits",
            Self::InvalidCheckpoint => "checkpoint format or contents are invalid",
            Self::GenerationLimitExceeded => {
                "requested generation exceeds the configured output limit"
            }
        };
        formatter.write_str(message)
    }
}

impl std::error::Error for ModelError {}

/// Builds next-byte labels from a byte-token sequence.
pub fn next_byte_targets(tokens: &[u16]) -> Result<Vec<u16>, ModelError> {
    if tokens.is_empty() {
        return Err(ModelError::EmptyInput);
    }
    if tokens.len() < 2 {
        return Err(ModelError::InsufficientSequence);
    }
    if tokens.iter().any(|&id| usize::from(id) >= BYTE_VOCAB_SIZE) {
        return Err(ModelError::TokenOutOfRange);
    }
    Ok(tokens[1..].to_vec())
}

/// Mean stable softmax cross-entropy over one 256-logit row per target byte.
pub fn next_byte_cross_entropy(logits: &[Vec<f64>], targets: &[u16]) -> Result<f64, ModelError> {
    if targets.is_empty() {
        return Err(ModelError::EmptyInput);
    }
    if logits.len() != targets.len() {
        return Err(ModelError::ShapeMismatch);
    }

    let mut total_loss = 0.0;
    for (row, &target) in logits.iter().zip(targets) {
        if row.len() != BYTE_VOCAB_SIZE {
            return Err(ModelError::ShapeMismatch);
        }
        let target_index = usize::from(target);
        if target_index >= BYTE_VOCAB_SIZE {
            return Err(ModelError::TargetOutOfRange);
        }
        if row.iter().any(|value| !value.is_finite()) {
            return Err(ModelError::InvalidLogits);
        }

        let max_logit = row.iter().copied().fold(f64::NEG_INFINITY, f64::max);
        let exp_sum: f64 = row.iter().map(|value| (value - max_logit).exp()).sum();
        let row_loss = max_logit - row[target_index] + exp_sum.ln();
        if !row_loss.is_finite() {
            return Err(ModelError::InvalidLogits);
        }
        total_loss += row_loss;
    }

    let mean_loss = total_loss / targets.len() as f64;
    if mean_loss.is_finite() {
        Ok(mean_loss)
    } else {
        Err(ModelError::InvalidLogits)
    }
}

/// Gradient of one softmax cross-entropy loss with respect to its 256 logits.
pub fn softmax_cross_entropy_gradient(logits: &[f64], target: u16) -> Result<Vec<f64>, ModelError> {
    if logits.len() != BYTE_VOCAB_SIZE {
        return Err(ModelError::ShapeMismatch);
    }
    let target_index = usize::from(target);
    if target_index >= BYTE_VOCAB_SIZE {
        return Err(ModelError::TargetOutOfRange);
    }
    if logits.iter().any(|value| !value.is_finite()) {
        return Err(ModelError::InvalidLogits);
    }

    let max_logit = logits.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    let exp_values: Vec<f64> = logits
        .iter()
        .map(|value| (value - max_logit).exp())
        .collect();
    let exp_sum: f64 = exp_values.iter().sum();
    let mut gradient: Vec<f64> = exp_values.iter().map(|value| value / exp_sum).collect();
    gradient[target_index] -= 1.0;

    if gradient.iter().all(|value| value.is_finite()) {
        Ok(gradient)
    } else {
        Err(ModelError::InvalidLogits)
    }
}

/// Multi-head causal-attention dimensions.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AttentionConfig {
    pub hidden_size: usize,
    pub heads: usize,
}

/// Borrowed row-major Q/K/V/output projection matrices.
#[derive(Debug, Clone, Copy)]
pub struct AttentionParameters<'a> {
    pub wq: &'a [f64],
    pub wk: &'a [f64],
    pub wv: &'a [f64],
    pub wo: &'a [f64],
}

/// Gradients for a pre-LayerNorm causal multi-head attention residual block.
#[derive(Debug, Clone, PartialEq)]
pub struct AttentionGradients {
    /// Input gradients include the residual identity path.
    pub inputs: Vec<Vec<f64>>,
    pub wq: Vec<f64>,
    pub wk: Vec<f64>,
    pub wv: Vec<f64>,
    pub wo: Vec<f64>,
}

fn validate_attention(
    inputs: &[Vec<f64>],
    parameters: AttentionParameters<'_>,
    config: AttentionConfig,
) -> Result<(), ModelError> {
    if config.hidden_size == 0
        || config.heads == 0
        || !config.hidden_size.is_multiple_of(config.heads)
    {
        return Err(ModelError::InvalidConfiguration);
    }
    if inputs.is_empty() {
        return Err(ModelError::EmptyInput);
    }
    let expected = config
        .hidden_size
        .checked_mul(config.hidden_size)
        .ok_or(ModelError::ShapeMismatch)?;
    if inputs.iter().any(|row| row.len() != config.hidden_size)
        || parameters.wq.len() != expected
        || parameters.wk.len() != expected
        || parameters.wv.len() != expected
        || parameters.wo.len() != expected
    {
        return Err(ModelError::ShapeMismatch);
    }
    if inputs
        .iter()
        .flatten()
        .chain(parameters.wq)
        .chain(parameters.wk)
        .chain(parameters.wv)
        .chain(parameters.wo)
        .any(|value| !value.is_finite())
    {
        return Err(ModelError::InvalidLogits);
    }
    Ok(())
}

/// Computes a pre-LayerNorm multi-head causal self-attention projection.
/// Each query position attends only to keys at that position or earlier.
pub fn causal_attention_forward(
    normalized_inputs: &[Vec<f64>],
    parameters: AttentionParameters<'_>,
    config: AttentionConfig,
) -> Result<Vec<Vec<f64>>, ModelError> {
    validate_attention(normalized_inputs, parameters, config)?;
    let hidden = config.hidden_size;
    let head_dim = hidden / config.heads;
    let q = project(normalized_inputs, parameters.wq, hidden, hidden);
    let k = project(normalized_inputs, parameters.wk, hidden, hidden);
    let v = project(normalized_inputs, parameters.wv, hidden, hidden);
    let mut attended = vec![vec![0.0; hidden]; normalized_inputs.len()];

    for (position, attended_row) in attended.iter_mut().enumerate() {
        for head in 0..config.heads {
            let start = head * head_dim;
            let mut scores = Vec::with_capacity(position + 1);
            for prior_key in k.iter().take(position + 1) {
                let dot: f64 = (0..head_dim)
                    .map(|dimension| q[position][start + dimension] * prior_key[start + dimension])
                    .sum();
                scores.push(dot / (head_dim as f64).sqrt());
            }
            let maximum = scores.iter().copied().fold(f64::NEG_INFINITY, f64::max);
            let mut weights: Vec<f64> =
                scores.iter().map(|score| (score - maximum).exp()).collect();
            let denominator: f64 = weights.iter().sum();
            for weight in &mut weights {
                *weight /= denominator;
            }
            for dimension in 0..head_dim {
                attended_row[start + dimension] = weights
                    .iter()
                    .enumerate()
                    .map(|(prior, weight)| weight * v[prior][start + dimension])
                    .sum();
            }
        }
    }

    let output = project(&attended, parameters.wo, hidden, hidden);
    if output.iter().flatten().all(|value| value.is_finite()) {
        Ok(output)
    } else {
        Err(ModelError::InvalidLogits)
    }
}

/// Backpropagates through causal attention, all four projections, LayerNorm,
/// and the residual identity path. Projection gradients sum over positions.
pub fn causal_attention_backward(
    inputs: &[Vec<f64>],
    parameters: AttentionParameters<'_>,
    upstream_gradients: &[Vec<f64>],
    config: AttentionConfig,
) -> Result<AttentionGradients, ModelError> {
    validate_attention(inputs, parameters, config)?;
    let hidden = config.hidden_size;
    if upstream_gradients.len() != inputs.len()
        || upstream_gradients.iter().any(|row| row.len() != hidden)
    {
        return Err(ModelError::ShapeMismatch);
    }
    if upstream_gradients
        .iter()
        .flatten()
        .any(|value| !value.is_finite())
    {
        return Err(ModelError::InvalidLogits);
    }

    let length = inputs.len();
    let head_dim = hidden / config.heads;
    let normalized: Vec<Vec<f64>> = inputs.iter().map(|row| layer_norm(row)).collect();
    let q = project(&normalized, parameters.wq, hidden, hidden);
    let k = project(&normalized, parameters.wk, hidden, hidden);
    let v = project(&normalized, parameters.wv, hidden, hidden);

    let mut attended = vec![vec![0.0; hidden]; length];
    let mut attention_weights = vec![vec![Vec::<f64>::new(); config.heads]; length];
    for (position, (attended_row, weights_by_head)) in
        attended.iter_mut().zip(&mut attention_weights).enumerate()
    {
        for (head, stored_weights) in weights_by_head.iter_mut().enumerate() {
            let start = head * head_dim;
            let mut scores = Vec::with_capacity(position + 1);
            for prior_key in k.iter().take(position + 1) {
                let dot: f64 = (0..head_dim)
                    .map(|dimension| q[position][start + dimension] * prior_key[start + dimension])
                    .sum();
                scores.push(dot / (head_dim as f64).sqrt());
            }
            let maximum = scores.iter().copied().fold(f64::NEG_INFINITY, f64::max);
            let mut weights: Vec<f64> =
                scores.iter().map(|score| (score - maximum).exp()).collect();
            let denominator: f64 = weights.iter().sum();
            for weight in &mut weights {
                *weight /= denominator;
            }
            for dimension in 0..head_dim {
                attended_row[start + dimension] = weights
                    .iter()
                    .enumerate()
                    .map(|(prior, weight)| weight * v[prior][start + dimension])
                    .sum();
            }
            *stored_weights = weights;
        }
    }

    let mut attended_gradient = vec![vec![0.0; hidden]; length];
    let mut wo_gradient = vec![0.0; hidden * hidden];
    for position in 0..length {
        for input_dimension in 0..hidden {
            for output_dimension in 0..hidden {
                attended_gradient[position][input_dimension] += parameters.wo
                    [input_dimension * hidden + output_dimension]
                    * upstream_gradients[position][output_dimension];
                wo_gradient[input_dimension * hidden + output_dimension] += attended[position]
                    [input_dimension]
                    * upstream_gradients[position][output_dimension];
            }
        }
    }

    let mut q_gradient = vec![vec![0.0; hidden]; length];
    let mut k_gradient = vec![vec![0.0; hidden]; length];
    let mut v_gradient = vec![vec![0.0; hidden]; length];
    let scale = (head_dim as f64).sqrt();
    for (position, weights_by_head) in attention_weights.iter().enumerate() {
        for (head, weights) in weights_by_head.iter().enumerate() {
            let start = head * head_dim;
            let mut weight_gradient = vec![0.0; position + 1];
            for prior in 0..=position {
                weight_gradient[prior] = (0..head_dim)
                    .map(|dimension| {
                        attended_gradient[position][start + dimension] * v[prior][start + dimension]
                    })
                    .sum();
                for dimension in 0..head_dim {
                    v_gradient[prior][start + dimension] +=
                        weights[prior] * attended_gradient[position][start + dimension];
                }
            }
            let weighted_mean: f64 = weights
                .iter()
                .zip(&weight_gradient)
                .map(|(weight, gradient)| weight * gradient)
                .sum();
            for prior in 0..=position {
                let score_gradient = weights[prior] * (weight_gradient[prior] - weighted_mean);
                for dimension in 0..head_dim {
                    q_gradient[position][start + dimension] +=
                        score_gradient * k[prior][start + dimension] / scale;
                    k_gradient[prior][start + dimension] +=
                        score_gradient * q[position][start + dimension] / scale;
                }
            }
        }
    }

    let mut normalized_gradient = vec![vec![0.0; hidden]; length];
    let mut wq_gradient = vec![0.0; hidden * hidden];
    let mut wk_gradient = vec![0.0; hidden * hidden];
    let mut wv_gradient = vec![0.0; hidden * hidden];
    for position in 0..length {
        for input_dimension in 0..hidden {
            for output_dimension in 0..hidden {
                let offset = input_dimension * hidden + output_dimension;
                wq_gradient[offset] +=
                    normalized[position][input_dimension] * q_gradient[position][output_dimension];
                wk_gradient[offset] +=
                    normalized[position][input_dimension] * k_gradient[position][output_dimension];
                wv_gradient[offset] +=
                    normalized[position][input_dimension] * v_gradient[position][output_dimension];
                normalized_gradient[position][input_dimension] += parameters.wq[offset]
                    * q_gradient[position][output_dimension]
                    + parameters.wk[offset] * k_gradient[position][output_dimension]
                    + parameters.wv[offset] * v_gradient[position][output_dimension];
            }
        }
    }

    let mut input_gradients = Vec::with_capacity(length);
    for position in 0..length {
        let norm_gradient = layer_norm_backward(&inputs[position], &normalized_gradient[position])?;
        input_gradients.push(
            upstream_gradients[position]
                .iter()
                .zip(norm_gradient)
                .map(|(residual, branch)| residual + branch)
                .collect::<Vec<_>>(),
        );
    }

    if input_gradients
        .iter()
        .flatten()
        .chain(&wq_gradient)
        .chain(&wk_gradient)
        .chain(&wv_gradient)
        .chain(&wo_gradient)
        .all(|value| value.is_finite())
    {
        Ok(AttentionGradients {
            inputs: input_gradients,
            wq: wq_gradient,
            wk: wk_gradient,
            wv: wv_gradient,
            wo: wo_gradient,
        })
    } else {
        Err(ModelError::InvalidLogits)
    }
}

#[derive(Debug, Clone)]
pub struct DecoderModel {
    config: DecoderConfig,
    token_embedding: Vec<f64>,
    position_embedding: Vec<f64>,
    wq: Vec<f64>,
    wk: Vec<f64>,
    wv: Vec<f64>,
    wo: Vec<f64>,
    w1: Vec<f64>,
    b1: Vec<f64>,
    w2: Vec<f64>,
    b2: Vec<f64>,
    output: Vec<f64>,
    output_bias: Vec<f64>,
}

impl DecoderModel {
    pub fn new(seed: u64, config: DecoderConfig) -> Result<Self, ModelError> {
        if config.context_length == 0 || config.context_length > 4096 {
            return Err(ModelError::InvalidConfiguration);
        }
        let mut rng = SplitMix64(seed);
        let mut init = |count: usize, fan_in: usize, fan_out: usize| {
            let bound = (6.0 / (fan_in + fan_out) as f64).sqrt();
            (0..count).map(|_| rng.symmetric(bound)).collect::<Vec<_>>()
        };
        Ok(Self {
            config,
            token_embedding: init(BYTE_VOCAB_SIZE * HIDDEN, HIDDEN, HIDDEN),
            position_embedding: init(config.context_length * HIDDEN, HIDDEN, HIDDEN),
            wq: init(HIDDEN * HIDDEN, HIDDEN, HIDDEN),
            wk: init(HIDDEN * HIDDEN, HIDDEN, HIDDEN),
            wv: init(HIDDEN * HIDDEN, HIDDEN, HIDDEN),
            wo: init(HIDDEN * HIDDEN, HIDDEN, HIDDEN),
            w1: init(HIDDEN * FFN, HIDDEN, FFN),
            b1: vec![0.0; FFN],
            w2: init(FFN * HIDDEN, FFN, HIDDEN),
            b2: vec![0.0; HIDDEN],
            output: init(HIDDEN * BYTE_VOCAB_SIZE, HIDDEN, BYTE_VOCAB_SIZE),
            output_bias: vec![0.0; BYTE_VOCAB_SIZE],
        })
    }

    /// Serialize every model parameter using the versioned HEART-011 binary format.
    pub fn to_checkpoint_bytes(&self) -> Result<Vec<u8>, ModelError> {
        let parameter_groups = [
            &self.token_embedding,
            &self.position_embedding,
            &self.wq,
            &self.wk,
            &self.wv,
            &self.wo,
            &self.w1,
            &self.b1,
            &self.w2,
            &self.b2,
            &self.output,
            &self.output_bias,
        ];
        if parameter_groups
            .iter()
            .flat_map(|group| group.iter())
            .any(|value| !value.is_finite())
        {
            return Err(ModelError::InvalidCheckpoint);
        }
        let mut bytes = Vec::new();
        bytes.extend_from_slice(CHECKPOINT_MAGIC);
        let context_length =
            u32::try_from(self.config.context_length).map_err(|_| ModelError::InvalidCheckpoint)?;
        bytes.extend_from_slice(&context_length.to_le_bytes());
        for group in parameter_groups {
            for value in group {
                bytes.extend_from_slice(&value.to_le_bytes());
            }
        }
        Ok(bytes)
    }

    /// Load a checkpoint only when its format, exact length, and all parameters validate.
    pub fn from_checkpoint_bytes(bytes: &[u8]) -> Result<Self, ModelError> {
        if bytes.len() < 12 || &bytes[..8] != CHECKPOINT_MAGIC {
            return Err(ModelError::InvalidCheckpoint);
        }
        let context_length = u32::from_le_bytes(
            bytes[8..12]
                .try_into()
                .map_err(|_| ModelError::InvalidCheckpoint)?,
        ) as usize;
        if context_length == 0 || context_length > 4096 {
            return Err(ModelError::InvalidCheckpoint);
        }
        let parameter_count = BYTE_VOCAB_SIZE * HIDDEN
            + context_length * HIDDEN
            + 4 * HIDDEN * HIDDEN
            + HIDDEN * FFN
            + FFN
            + FFN * HIDDEN
            + HIDDEN
            + HIDDEN * BYTE_VOCAB_SIZE
            + BYTE_VOCAB_SIZE;
        let expected_length = parameter_count
            .checked_mul(std::mem::size_of::<f64>())
            .and_then(|length| length.checked_add(12))
            .ok_or(ModelError::InvalidCheckpoint)?;
        if bytes.len() != expected_length {
            return Err(ModelError::InvalidCheckpoint);
        }

        let mut cursor = 12;
        let token_embedding = read_checkpoint_values(bytes, &mut cursor, BYTE_VOCAB_SIZE * HIDDEN)?;
        let position_embedding =
            read_checkpoint_values(bytes, &mut cursor, context_length * HIDDEN)?;
        let wq = read_checkpoint_values(bytes, &mut cursor, HIDDEN * HIDDEN)?;
        let wk = read_checkpoint_values(bytes, &mut cursor, HIDDEN * HIDDEN)?;
        let wv = read_checkpoint_values(bytes, &mut cursor, HIDDEN * HIDDEN)?;
        let wo = read_checkpoint_values(bytes, &mut cursor, HIDDEN * HIDDEN)?;
        let w1 = read_checkpoint_values(bytes, &mut cursor, HIDDEN * FFN)?;
        let b1 = read_checkpoint_values(bytes, &mut cursor, FFN)?;
        let w2 = read_checkpoint_values(bytes, &mut cursor, FFN * HIDDEN)?;
        let b2 = read_checkpoint_values(bytes, &mut cursor, HIDDEN)?;
        let output = read_checkpoint_values(bytes, &mut cursor, HIDDEN * BYTE_VOCAB_SIZE)?;
        let output_bias = read_checkpoint_values(bytes, &mut cursor, BYTE_VOCAB_SIZE)?;
        if cursor != bytes.len() {
            return Err(ModelError::InvalidCheckpoint);
        }
        Ok(Self {
            config: DecoderConfig { context_length },
            token_embedding,
            position_embedding,
            wq,
            wk,
            wv,
            wo,
            w1,
            b1,
            w2,
            b2,
            output,
            output_bias,
        })
    }

    pub const fn config(&self) -> DecoderConfig {
        self.config
    }

    /// Number of trainable scalar parameters in the current one-block architecture.
    pub fn parameter_count(&self) -> usize {
        self.token_embedding.len()
            + self.position_embedding.len()
            + self.wq.len()
            + self.wk.len()
            + self.wv.len()
            + self.wo.len()
            + self.w1.len()
            + self.b1.len()
            + self.w2.len()
            + self.b2.len()
            + self.output.len()
            + self.output_bias.len()
    }

    /// Returns next-byte logits for each prefix position. Row i can depend only on tokens 0..=i.
    pub fn forward(&self, tokens: &[u16]) -> Result<Vec<Vec<f64>>, ModelError> {
        self.forward_internal(tokens, false)
            .map(|(logits, _)| logits)
    }

    /// Generates a deterministic greedy continuation from a byte-token prompt.
    ///
    /// The returned vector contains only newly generated tokens, not the prompt.
    /// When the prompt or growing sequence exceeds the configured context, only
    /// the most recent context_length tokens are used for the next prediction.
    /// Ties are resolved in favor of the lowest token ID.
    pub fn generate_greedy(
        &self,
        prompt: &[u16],
        max_new_tokens: usize,
    ) -> Result<Vec<u16>, ModelError> {
        if prompt.is_empty() {
            return Err(ModelError::EmptyInput);
        }
        if prompt.iter().any(|&id| usize::from(id) >= BYTE_VOCAB_SIZE) {
            return Err(ModelError::TokenOutOfRange);
        }
        if max_new_tokens > MAX_GENERATION_TOKENS {
            return Err(ModelError::GenerationLimitExceeded);
        }

        // Retain only the active context window: a very long prompt must not be
        // copied wholesale or retained throughout autoregressive generation.
        let context_start = prompt.len().saturating_sub(self.config.context_length);
        let mut sequence = prompt[context_start..].to_vec();
        let mut generated = Vec::with_capacity(max_new_tokens);
        for _ in 0..max_new_tokens {
            let logits = self.forward(&sequence)?;
            let final_logits = logits.last().ok_or(ModelError::EmptyInput)?;
            let mut best_token = 0usize;
            for (token, &score) in final_logits.iter().enumerate().skip(1) {
                if score > final_logits[best_token] {
                    best_token = token;
                }
            }
            let next_token = u16::try_from(best_token).map_err(|_| ModelError::InvalidLogits)?;
            sequence.push(next_token);
            if sequence.len() > self.config.context_length {
                sequence.remove(0);
            }
            generated.push(next_token);
        }
        Ok(generated)
    }

    /// Generates a seeded top-k, temperature-scaled categorical continuation.
    ///
    /// The same prompt, configuration, and seed always produce the same output.
    /// Only newly generated byte IDs are returned. The most recent context window
    /// is used for each prediction; ties in top-k ranking prefer lower token IDs.
    pub fn generate_sampled(
        &self,
        prompt: &[u16],
        max_new_tokens: usize,
        generation: GenerationConfig,
        seed: u64,
    ) -> Result<Vec<u16>, ModelError> {
        if !generation.temperature.is_finite()
            || generation.temperature <= 0.0
            || generation.top_k == 0
            || generation.top_k > BYTE_VOCAB_SIZE
            || !generation.top_p.is_finite()
            || generation.top_p <= 0.0
            || generation.top_p > 1.0
        {
            return Err(ModelError::InvalidConfiguration);
        }
        if prompt.is_empty() {
            return Err(ModelError::EmptyInput);
        }
        if prompt.iter().any(|&id| usize::from(id) >= BYTE_VOCAB_SIZE) {
            return Err(ModelError::TokenOutOfRange);
        }
        if max_new_tokens > MAX_GENERATION_TOKENS {
            return Err(ModelError::GenerationLimitExceeded);
        }

        let mut rng = SplitMix64(seed);
        let context_start = prompt.len().saturating_sub(self.config.context_length);
        let mut sequence = prompt[context_start..].to_vec();
        let mut generated = Vec::with_capacity(max_new_tokens);
        for _ in 0..max_new_tokens {
            let logits = self.forward(&sequence)?;
            let final_logits = logits.last().ok_or(ModelError::EmptyInput)?;
            let mut candidates = final_logits
                .iter()
                .enumerate()
                .map(|(token, score)| (token, score / generation.temperature))
                .collect::<Vec<_>>();
            if candidates.iter().any(|(_, score)| !score.is_finite()) {
                return Err(ModelError::InvalidLogits);
            }
            candidates.sort_by(|left, right| {
                right
                    .1
                    .total_cmp(&left.1)
                    .then_with(|| left.0.cmp(&right.0))
            });
            candidates.truncate(generation.top_k);

            let maximum = candidates[0].1;
            let weights = candidates
                .iter()
                .map(|(_, score)| (score - maximum).exp())
                .collect::<Vec<_>>();
            let total_weight: f64 = weights.iter().sum();
            if !total_weight.is_finite() || total_weight <= 0.0 {
                return Err(ModelError::InvalidLogits);
            }

            // Keep the shortest highest-probability prefix whose cumulative
            // probability reaches top_p. Including the crossing token prevents
            // the retained mass from falling below the requested nucleus.
            let nucleus_target = total_weight * generation.top_p;
            let mut nucleus_count = 0usize;
            let mut nucleus_weight = 0.0;
            for weight in &weights {
                nucleus_count += 1;
                nucleus_weight += weight;
                if nucleus_weight >= nucleus_target {
                    break;
                }
            }
            if nucleus_count == 0 || !nucleus_weight.is_finite() || nucleus_weight <= 0.0 {
                return Err(ModelError::InvalidLogits);
            }

            let unit = (rng.next() >> 11) as f64 / ((1u64 << 53) as f64);
            let threshold = unit * nucleus_weight;
            let mut cumulative = 0.0;
            let mut selected = candidates[nucleus_count - 1].0;
            for ((token, _), weight) in candidates
                .iter()
                .take(nucleus_count)
                .zip(weights.iter().take(nucleus_count))
            {
                cumulative += weight;
                if threshold < cumulative {
                    selected = *token;
                    break;
                }
            }

            let next_token = u16::try_from(selected).map_err(|_| ModelError::InvalidLogits)?;
            sequence.push(next_token);
            if sequence.len() > self.config.context_length {
                sequence.remove(0);
            }
            generated.push(next_token);
        }
        Ok(generated)
    }

    fn forward_with_cache(
        &self,
        tokens: &[u16],
    ) -> Result<(Vec<Vec<f64>>, DecoderForwardCache), ModelError> {
        let (logits, cache) = self.forward_internal(tokens, true)?;
        Ok((logits, cache.expect("cache requested")))
    }

    fn forward_internal(
        &self,
        tokens: &[u16],
        capture_cache: bool,
    ) -> Result<(Vec<Vec<f64>>, Option<DecoderForwardCache>), ModelError> {
        if tokens.is_empty() {
            return Err(ModelError::EmptyInput);
        }
        if tokens.len() > self.config.context_length {
            return Err(ModelError::ContextTooLong);
        }
        if tokens.iter().any(|&id| usize::from(id) >= BYTE_VOCAB_SIZE) {
            return Err(ModelError::TokenOutOfRange);
        }

        let length = tokens.len();
        let mut x = vec![vec![0.0; HIDDEN]; length];
        for (position, &token) in tokens.iter().enumerate() {
            let token_start = usize::from(token) * HIDDEN;
            let position_start = position * HIDDEN;
            for dimension in 0..HIDDEN {
                x[position][dimension] = self.token_embedding[token_start + dimension]
                    + self.position_embedding[position_start + dimension];
            }
        }
        let embedding_states = capture_cache.then(|| x.clone());

        let normalized: Vec<Vec<f64>> = x.iter().map(|row| layer_norm(row)).collect();
        let attention_output = causal_attention_forward(
            &normalized,
            AttentionParameters {
                wq: &self.wq,
                wk: &self.wk,
                wv: &self.wv,
                wo: &self.wo,
            },
            AttentionConfig {
                hidden_size: HIDDEN,
                heads: HEADS,
            },
        )?;
        for position in 0..length {
            for dimension in 0..HIDDEN {
                x[position][dimension] += attention_output[position][dimension];
            }
        }
        let attention_states = capture_cache.then(|| x.clone());

        for row in &mut x {
            let normalized = layer_norm(row);
            let mut hidden = vec![0.0; FFN];
            for output_dimension in 0..FFN {
                let mut value = self.b1[output_dimension];
                for input_dimension in 0..HIDDEN {
                    value += normalized[input_dimension]
                        * self.w1[input_dimension * FFN + output_dimension];
                }
                hidden[output_dimension] = gelu(value);
            }
            for output_dimension in 0..HIDDEN {
                let mut value = self.b2[output_dimension];
                for input_dimension in 0..FFN {
                    value += hidden[input_dimension]
                        * self.w2[input_dimension * HIDDEN + output_dimension];
                }
                row[output_dimension] += value;
            }
        }
        let final_hidden_states = capture_cache.then(|| x.clone());

        let mut logits = vec![vec![0.0; BYTE_VOCAB_SIZE]; length];
        for position in 0..length {
            let normalized = layer_norm(&x[position]);
            for token in 0..BYTE_VOCAB_SIZE {
                let mut value = self.output_bias[token];
                for dimension in 0..HIDDEN {
                    value +=
                        normalized[dimension] * self.output[dimension * BYTE_VOCAB_SIZE + token];
                }
                logits[position][token] = value;
            }
        }
        if logits.iter().flatten().any(|value| !value.is_finite()) {
            return Err(ModelError::InvalidLogits);
        }

        let cache = if capture_cache {
            Some(DecoderForwardCache {
                embedding_states: embedding_states.expect("captured embedding states"),
                attention_states: attention_states.expect("captured attention states"),
                final_hidden_states: final_hidden_states.expect("captured final hidden states"),
            })
        } else {
            None
        };
        Ok((logits, cache))
    }
}

#[derive(Debug, Clone)]
struct DecoderForwardCache {
    embedding_states: Vec<Vec<f64>>,
    attention_states: Vec<Vec<f64>>,
    final_hidden_states: Vec<Vec<f64>>,
}

// Keep the byte parser compatible with the crate's Rust 1.75 MSRV.
#[allow(clippy::chunks_exact_to_as_chunks)]
fn read_checkpoint_values(
    bytes: &[u8],
    cursor: &mut usize,
    count: usize,
) -> Result<Vec<f64>, ModelError> {
    let byte_count = count
        .checked_mul(std::mem::size_of::<f64>())
        .ok_or(ModelError::InvalidCheckpoint)?;
    let end = cursor
        .checked_add(byte_count)
        .ok_or(ModelError::InvalidCheckpoint)?;
    let chunk = bytes
        .get(*cursor..end)
        .ok_or(ModelError::InvalidCheckpoint)?;
    let values = chunk
        .chunks_exact(8)
        .map(|value| {
            f64::from_le_bytes(
                value
                    .try_into()
                    .expect("chunks_exact yields an eight-byte chunk"),
            )
        })
        .collect::<Vec<_>>();
    if values.iter().any(|value| !value.is_finite()) {
        return Err(ModelError::InvalidCheckpoint);
    }
    *cursor = end;
    Ok(values)
}

fn read_checkpoint_u64(bytes: &[u8], cursor: &mut usize) -> Result<u64, ModelError> {
    let end = cursor
        .checked_add(std::mem::size_of::<u64>())
        .ok_or(ModelError::InvalidCheckpoint)?;
    let value = u64::from_le_bytes(
        bytes
            .get(*cursor..end)
            .ok_or(ModelError::InvalidCheckpoint)?
            .try_into()
            .map_err(|_| ModelError::InvalidCheckpoint)?,
    );
    *cursor = end;
    Ok(value)
}

fn append_checkpoint_length(bytes: &mut Vec<u8>, length: usize) -> Result<(), ModelError> {
    let length = u64::try_from(length).map_err(|_| ModelError::InvalidCheckpoint)?;
    bytes.extend_from_slice(&length.to_le_bytes());
    Ok(())
}

fn is_valid_adam_config(config: AdamConfig) -> bool {
    config.learning_rate.is_finite()
        && config.learning_rate > 0.0
        && config.beta1.is_finite()
        && (0.0..1.0).contains(&config.beta1)
        && config.beta2.is_finite()
        && (0.0..1.0).contains(&config.beta2)
        && config.epsilon.is_finite()
        && config.epsilon > 0.0
        && config.weight_decay.is_finite()
        && config.weight_decay >= 0.0
}

fn append_adam_state(
    bytes: &mut Vec<u8>,
    state: &AdamState,
    expected_len: usize,
    expected_step: u64,
) -> Result<(), ModelError> {
    if state.step != expected_step
        || state.first_moment.len() != expected_len
        || state.second_moment.len() != expected_len
        || state
            .first_moment
            .iter()
            .chain(&state.second_moment)
            .any(|value| !value.is_finite())
        || (state.step == 0
            && state
                .first_moment
                .iter()
                .chain(&state.second_moment)
                .any(|value| *value != 0.0))
    {
        return Err(ModelError::InvalidCheckpoint);
    }
    bytes.extend_from_slice(&state.step.to_le_bytes());
    append_checkpoint_length(bytes, expected_len)?;
    for value in state.first_moment.iter().chain(&state.second_moment) {
        bytes.extend_from_slice(&value.to_le_bytes());
    }
    Ok(())
}

fn read_adam_state(
    bytes: &[u8],
    cursor: &mut usize,
    expected_len: usize,
    expected_step: u64,
) -> Result<AdamState, ModelError> {
    let step = read_checkpoint_u64(bytes, cursor)?;
    let length = usize::try_from(read_checkpoint_u64(bytes, cursor)?)
        .map_err(|_| ModelError::InvalidCheckpoint)?;
    if step != expected_step || length != expected_len {
        return Err(ModelError::InvalidCheckpoint);
    }
    let first_moment = read_checkpoint_values(bytes, cursor, length)?;
    let second_moment = read_checkpoint_values(bytes, cursor, length)?;
    if step == 0
        && first_moment
            .iter()
            .chain(&second_moment)
            .any(|value| *value != 0.0)
    {
        return Err(ModelError::InvalidCheckpoint);
    }
    Ok(AdamState {
        step,
        first_moment,
        second_moment,
    })
}

fn project(rows: &[Vec<f64>], weights: &[f64], input: usize, output: usize) -> Vec<Vec<f64>> {
    rows.iter()
        .map(|row| {
            (0..output)
                .map(|j| (0..input).map(|i| row[i] * weights[i * output + j]).sum())
                .collect()
        })
        .collect()
}

/// Gradients produced by backpropagating through one linear projection.
#[derive(Debug, Clone, PartialEq)]
pub struct ProjectionGradients {
    pub input: Vec<f64>,
    pub weights: Vec<f64>,
    pub bias: Vec<f64>,
}

/// Backpropagates through a single row-major linear projection (input × weights + bias).
pub fn linear_projection_backward(
    input: &[f64],
    weights: &[f64],
    output_gradient: &[f64],
    output_size: usize,
) -> Result<ProjectionGradients, ModelError> {
    if input.is_empty() || weights.is_empty() || output_gradient.is_empty() {
        return Err(ModelError::EmptyInput);
    }
    if output_size == 0 {
        return Err(ModelError::InvalidConfiguration);
    }
    let expected_weights = input
        .len()
        .checked_mul(output_size)
        .ok_or(ModelError::ShapeMismatch)?;
    if weights.len() != expected_weights || output_gradient.len() != output_size {
        return Err(ModelError::ShapeMismatch);
    }
    if input
        .iter()
        .chain(weights)
        .chain(output_gradient)
        .any(|value| !value.is_finite())
    {
        return Err(ModelError::InvalidLogits);
    }

    let mut input_gradient = vec![0.0; input.len()];
    let mut weight_gradient = vec![0.0; weights.len()];
    for (row_index, (input_value, weight_row)) in input
        .iter()
        .zip(weights.chunks_exact(output_size))
        .enumerate()
    {
        let gradient_row =
            &mut weight_gradient[row_index * output_size..(row_index + 1) * output_size];
        for (column, upstream) in output_gradient.iter().enumerate() {
            input_gradient[row_index] += weight_row[column] * upstream;
            gradient_row[column] = input_value * upstream;
        }
    }

    if input_gradient
        .iter()
        .chain(&weight_gradient)
        .all(|value| value.is_finite())
    {
        Ok(ProjectionGradients {
            input: input_gradient,
            weights: weight_gradient,
            bias: output_gradient.to_vec(),
        })
    } else {
        Err(ModelError::InvalidLogits)
    }
}

/// Gradients for the pre-LayerNorm residual feed-forward block.
#[derive(Debug, Clone, PartialEq)]
pub struct FeedForwardGradients {
    /// Input gradient includes the residual identity path.
    pub inputs: Vec<Vec<f64>>,
    pub w1: Vec<f64>,
    pub b1: Vec<f64>,
    pub w2: Vec<f64>,
    pub b2: Vec<f64>,
}

/// Dimensions for the feed-forward block's matrix layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FeedForwardConfig {
    pub hidden_size: usize,
    pub ffn_size: usize,
}

/// Backpropagates through LayerNorm → Linear → GELU → Linear + residual.
/// Matrix layouts are row-major: hidden × FFN for W1 and FFN × hidden for W2.
/// Parameter gradients are summed across sequence positions.
pub fn feed_forward_backward(
    inputs: &[Vec<f64>],
    w1: &[f64],
    b1: &[f64],
    w2: &[f64],
    b2: &[f64],
    upstream_gradients: &[Vec<f64>],
    config: FeedForwardConfig,
) -> Result<FeedForwardGradients, ModelError> {
    let hidden_size = config.hidden_size;
    let ffn_size = config.ffn_size;
    if hidden_size == 0 || ffn_size == 0 {
        return Err(ModelError::InvalidConfiguration);
    }
    if inputs.is_empty() || upstream_gradients.is_empty() {
        return Err(ModelError::EmptyInput);
    }
    if inputs.len() != upstream_gradients.len() {
        return Err(ModelError::ShapeMismatch);
    }

    let expected_w1 = hidden_size
        .checked_mul(ffn_size)
        .ok_or(ModelError::ShapeMismatch)?;
    let expected_w2 = ffn_size
        .checked_mul(hidden_size)
        .ok_or(ModelError::ShapeMismatch)?;
    if w1.len() != expected_w1
        || b1.len() != ffn_size
        || w2.len() != expected_w2
        || b2.len() != hidden_size
        || inputs.iter().any(|row| row.len() != hidden_size)
        || upstream_gradients
            .iter()
            .any(|row| row.len() != hidden_size)
    {
        return Err(ModelError::ShapeMismatch);
    }
    if inputs
        .iter()
        .flatten()
        .chain(w1)
        .chain(b1)
        .chain(w2)
        .chain(b2)
        .chain(upstream_gradients.iter().flatten())
        .any(|value| !value.is_finite())
    {
        return Err(ModelError::InvalidLogits);
    }

    let mut input_gradients = Vec::with_capacity(inputs.len());
    let mut w1_gradient = vec![0.0; expected_w1];
    let mut b1_gradient = vec![0.0; ffn_size];
    let mut w2_gradient = vec![0.0; expected_w2];
    let mut b2_gradient = vec![0.0; hidden_size];

    for (input, upstream) in inputs.iter().zip(upstream_gradients) {
        let normalized = layer_norm(input);
        let mut pre_activation = vec![0.0; ffn_size];
        let mut activation = vec![0.0; ffn_size];
        for j in 0..ffn_size {
            let value = b1[j]
                + (0..hidden_size)
                    .map(|i| normalized[i] * w1[i * ffn_size + j])
                    .sum::<f64>();
            pre_activation[j] = value;
            activation[j] = gelu(value);
        }

        let mut activation_gradient = vec![0.0; ffn_size];
        for j in 0..ffn_size {
            for d in 0..hidden_size {
                activation_gradient[j] += w2[j * hidden_size + d] * upstream[d];
                w2_gradient[j * hidden_size + d] += activation[j] * upstream[d];
            }
        }
        for d in 0..hidden_size {
            b2_gradient[d] += upstream[d];
        }

        let mut normalized_gradient = vec![0.0; hidden_size];
        for j in 0..ffn_size {
            let pre_gradient = activation_gradient[j] * gelu_derivative(pre_activation[j]);
            b1_gradient[j] += pre_gradient;
            for i in 0..hidden_size {
                w1_gradient[i * ffn_size + j] += normalized[i] * pre_gradient;
                normalized_gradient[i] += w1[i * ffn_size + j] * pre_gradient;
            }
        }

        let layer_norm_gradient = layer_norm_backward(input, &normalized_gradient)?;
        input_gradients.push(
            upstream
                .iter()
                .zip(layer_norm_gradient)
                .map(|(residual, branch)| residual + branch)
                .collect(),
        );
    }

    if input_gradients
        .iter()
        .flatten()
        .chain(&w1_gradient)
        .chain(&b1_gradient)
        .chain(&w2_gradient)
        .chain(&b2_gradient)
        .all(|value| value.is_finite())
    {
        Ok(FeedForwardGradients {
            inputs: input_gradients,
            w1: w1_gradient,
            b1: b1_gradient,
            w2: w2_gradient,
            b2: b2_gradient,
        })
    } else {
        Err(ModelError::InvalidLogits)
    }
}

/// Gradients for the complete final LayerNorm + vocabulary projection head.
#[derive(Debug, Clone, PartialEq)]
pub struct OutputHeadGradients {
    /// Gradient with respect to each pre-final-LayerNorm hidden state.
    pub hidden_states: Vec<Vec<f64>>,
    /// Accumulated row-major gradient for the hidden-size × output-size matrix.
    pub output_weights: Vec<f64>,
    /// Accumulated gradient for the output bias.
    pub output_bias: Vec<f64>,
}

/// Backpropagates a batch/sequence of hidden states through final LayerNorm and
/// the vocabulary projection. Gradients are summed across sequence positions.
pub fn output_head_backward(
    hidden_states: &[Vec<f64>],
    output_weights: &[f64],
    logit_gradients: &[Vec<f64>],
    output_size: usize,
) -> Result<OutputHeadGradients, ModelError> {
    if output_size == 0 {
        return Err(ModelError::InvalidConfiguration);
    }
    if hidden_states.is_empty() || logit_gradients.is_empty() {
        return Err(ModelError::EmptyInput);
    }
    if hidden_states.len() != logit_gradients.len() {
        return Err(ModelError::ShapeMismatch);
    }

    let hidden_size = hidden_states[0].len();
    if hidden_size == 0 {
        return Err(ModelError::EmptyInput);
    }
    let expected_weights = hidden_size
        .checked_mul(output_size)
        .ok_or(ModelError::ShapeMismatch)?;
    if output_weights.len() != expected_weights
        || hidden_states.iter().any(|row| row.len() != hidden_size)
        || logit_gradients.iter().any(|row| row.len() != output_size)
    {
        return Err(ModelError::ShapeMismatch);
    }
    if hidden_states
        .iter()
        .flatten()
        .chain(output_weights)
        .chain(logit_gradients.iter().flatten())
        .any(|value| !value.is_finite())
    {
        return Err(ModelError::InvalidLogits);
    }

    let mut hidden_gradients = Vec::with_capacity(hidden_states.len());
    let mut output_weight_gradient = vec![0.0; expected_weights];
    let mut output_bias_gradient = vec![0.0; output_size];

    for (hidden, upstream) in hidden_states.iter().zip(logit_gradients) {
        let normalized = layer_norm(hidden);
        let projection =
            linear_projection_backward(&normalized, output_weights, upstream, output_size)?;
        let hidden_gradient = layer_norm_backward(hidden, &projection.input)?;
        hidden_gradients.push(hidden_gradient);

        for (total, gradient) in output_weight_gradient.iter_mut().zip(projection.weights) {
            *total += gradient;
        }
        for (total, gradient) in output_bias_gradient.iter_mut().zip(projection.bias) {
            *total += gradient;
        }
    }

    if hidden_gradients
        .iter()
        .flatten()
        .chain(&output_weight_gradient)
        .chain(&output_bias_gradient)
        .all(|value| value.is_finite())
    {
        Ok(OutputHeadGradients {
            hidden_states: hidden_gradients,
            output_weights: output_weight_gradient,
            output_bias: output_bias_gradient,
        })
    } else {
        Err(ModelError::InvalidLogits)
    }
}

/// Dimensions for token and positional embedding tables.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EmbeddingConfig {
    pub vocab_size: usize,
    pub hidden_size: usize,
    pub context_length: usize,
}

/// Sparse-scatter result represented as dense accumulated embedding gradients.
#[derive(Debug, Clone, PartialEq)]
pub struct EmbeddingGradients {
    pub token_embeddings: Vec<f64>,
    pub position_embeddings: Vec<f64>,
}

/// Accumulates input-state gradients into token rows and position rows.
pub fn embedding_backward(
    tokens: &[u16],
    input_gradients: &[Vec<f64>],
    config: EmbeddingConfig,
) -> Result<EmbeddingGradients, ModelError> {
    if config.vocab_size == 0 || config.hidden_size == 0 || config.context_length == 0 {
        return Err(ModelError::InvalidConfiguration);
    }
    if tokens.is_empty() || input_gradients.is_empty() {
        return Err(ModelError::EmptyInput);
    }
    if tokens.len() != input_gradients.len() || tokens.len() > config.context_length {
        return Err(ModelError::ShapeMismatch);
    }
    if tokens
        .iter()
        .any(|token| usize::from(*token) >= config.vocab_size)
    {
        return Err(ModelError::TokenOutOfRange);
    }
    if input_gradients
        .iter()
        .any(|row| row.len() != config.hidden_size)
    {
        return Err(ModelError::ShapeMismatch);
    }
    if input_gradients
        .iter()
        .flatten()
        .any(|value| !value.is_finite())
    {
        return Err(ModelError::InvalidLogits);
    }
    let token_count = config
        .vocab_size
        .checked_mul(config.hidden_size)
        .ok_or(ModelError::ShapeMismatch)?;
    let position_count = config
        .context_length
        .checked_mul(config.hidden_size)
        .ok_or(ModelError::ShapeMismatch)?;
    let mut token_embeddings = vec![0.0; token_count];
    let mut position_embeddings = vec![0.0; position_count];
    for (position, (&token, gradient)) in tokens.iter().zip(input_gradients).enumerate() {
        let token_start = usize::from(token) * config.hidden_size;
        let position_start = position * config.hidden_size;
        for dimension in 0..config.hidden_size {
            token_embeddings[token_start + dimension] += gradient[dimension];
            position_embeddings[position_start + dimension] += gradient[dimension];
        }
    }
    Ok(EmbeddingGradients {
        token_embeddings,
        position_embeddings,
    })
}

/// AdamW hyperparameters.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AdamConfig {
    pub learning_rate: f64,
    pub beta1: f64,
    pub beta2: f64,
    pub epsilon: f64,
    pub weight_decay: f64,
}

impl Default for AdamConfig {
    fn default() -> Self {
        Self {
            learning_rate: 1e-3,
            beta1: 0.9,
            beta2: 0.999,
            epsilon: 1e-8,
            weight_decay: 1e-2,
        }
    }
}

/// Per-parameter Adam moments and update counter.
#[derive(Debug, Clone, PartialEq)]
pub struct AdamState {
    step: u64,
    first_moment: Vec<f64>,
    second_moment: Vec<f64>,
}

impl AdamState {
    pub fn new(parameter_count: usize) -> Self {
        Self {
            step: 0,
            first_moment: vec![0.0; parameter_count],
            second_moment: vec![0.0; parameter_count],
        }
    }

    /// Applies one decoupled-weight-decay Adam update transactionally.
    pub fn update(
        &mut self,
        parameters: &mut [f64],
        gradients: &[f64],
        config: AdamConfig,
    ) -> Result<(), ModelError> {
        if parameters.is_empty() {
            return Err(ModelError::EmptyInput);
        }
        if parameters.len() != gradients.len()
            || parameters.len() != self.first_moment.len()
            || parameters.len() != self.second_moment.len()
        {
            return Err(ModelError::ShapeMismatch);
        }
        if !is_valid_adam_config(config) {
            return Err(ModelError::InvalidConfiguration);
        }
        if parameters
            .iter()
            .chain(gradients)
            .any(|value| !value.is_finite())
        {
            return Err(ModelError::InvalidLogits);
        }
        let next_step = self
            .step
            .checked_add(1)
            .ok_or(ModelError::InvalidConfiguration)?;
        let correction1 = 1.0 - config.beta1.powf(next_step as f64);
        let correction2 = 1.0 - config.beta2.powf(next_step as f64);
        let mut next_first = self.first_moment.clone();
        let mut next_second = self.second_moment.clone();
        let mut next_parameters = parameters.to_vec();

        for index in 0..parameters.len() {
            next_first[index] =
                config.beta1 * self.first_moment[index] + (1.0 - config.beta1) * gradients[index];
            next_second[index] = config.beta2 * self.second_moment[index]
                + (1.0 - config.beta2) * gradients[index] * gradients[index];
            let first_hat = next_first[index] / correction1;
            let second_hat = next_second[index] / correction2;
            let adaptive = first_hat / (second_hat.sqrt() + config.epsilon);
            next_parameters[index] -=
                config.learning_rate * (adaptive + config.weight_decay * parameters[index]);
        }
        if next_first
            .iter()
            .chain(&next_second)
            .chain(&next_parameters)
            .all(|value| value.is_finite())
        {
            self.first_moment = next_first;
            self.second_moment = next_second;
            self.step = next_step;
            parameters.copy_from_slice(&next_parameters);
            Ok(())
        } else {
            Err(ModelError::InvalidLogits)
        }
    }

    pub const fn step(&self) -> u64 {
        self.step
    }
}

/// AdamW state for every trainable parameter group in the one-block decoder.
#[derive(Debug, Clone)]
struct DecoderOptimizerStates {
    token_embedding: AdamState,
    position_embedding: AdamState,
    wq: AdamState,
    wk: AdamState,
    wv: AdamState,
    wo: AdamState,
    w1: AdamState,
    b1: AdamState,
    w2: AdamState,
    b2: AdamState,
    output: AdamState,
    output_bias: AdamState,
}

#[derive(Debug, Clone)]
struct DecoderParameterGradients {
    token_embedding: Vec<f64>,
    position_embedding: Vec<f64>,
    wq: Vec<f64>,
    wk: Vec<f64>,
    wv: Vec<f64>,
    wo: Vec<f64>,
    w1: Vec<f64>,
    b1: Vec<f64>,
    w2: Vec<f64>,
    b2: Vec<f64>,
    output: Vec<f64>,
    output_bias: Vec<f64>,
}

impl DecoderParameterGradients {
    fn new(model: &DecoderModel) -> Self {
        Self {
            token_embedding: vec![0.0; model.token_embedding.len()],
            position_embedding: vec![0.0; model.position_embedding.len()],
            wq: vec![0.0; model.wq.len()],
            wk: vec![0.0; model.wk.len()],
            wv: vec![0.0; model.wv.len()],
            wo: vec![0.0; model.wo.len()],
            w1: vec![0.0; model.w1.len()],
            b1: vec![0.0; model.b1.len()],
            w2: vec![0.0; model.w2.len()],
            b2: vec![0.0; model.b2.len()],
            output: vec![0.0; model.output.len()],
            output_bias: vec![0.0; model.output_bias.len()],
        }
    }

    fn accumulate(
        &mut self,
        embedding: &EmbeddingGradients,
        attention: &AttentionGradients,
        feed_forward: &FeedForwardGradients,
        output_head: &OutputHeadGradients,
        scale: f64,
    ) -> Result<(), ModelError> {
        add_scaled_gradient(
            &mut self.token_embedding,
            &embedding.token_embeddings,
            scale,
        )?;
        add_scaled_gradient(
            &mut self.position_embedding,
            &embedding.position_embeddings,
            scale,
        )?;
        add_scaled_gradient(&mut self.wq, &attention.wq, scale)?;
        add_scaled_gradient(&mut self.wk, &attention.wk, scale)?;
        add_scaled_gradient(&mut self.wv, &attention.wv, scale)?;
        add_scaled_gradient(&mut self.wo, &attention.wo, scale)?;
        add_scaled_gradient(&mut self.w1, &feed_forward.w1, scale)?;
        add_scaled_gradient(&mut self.b1, &feed_forward.b1, scale)?;
        add_scaled_gradient(&mut self.w2, &feed_forward.w2, scale)?;
        add_scaled_gradient(&mut self.b2, &feed_forward.b2, scale)?;
        add_scaled_gradient(&mut self.output, &output_head.output_weights, scale)?;
        add_scaled_gradient(&mut self.output_bias, &output_head.output_bias, scale)?;
        Ok(())
    }

    fn add_assign(&mut self, incoming: &Self) -> Result<(), ModelError> {
        add_scaled_gradient(&mut self.token_embedding, &incoming.token_embedding, 1.0)?;
        add_scaled_gradient(
            &mut self.position_embedding,
            &incoming.position_embedding,
            1.0,
        )?;
        add_scaled_gradient(&mut self.wq, &incoming.wq, 1.0)?;
        add_scaled_gradient(&mut self.wk, &incoming.wk, 1.0)?;
        add_scaled_gradient(&mut self.wv, &incoming.wv, 1.0)?;
        add_scaled_gradient(&mut self.wo, &incoming.wo, 1.0)?;
        add_scaled_gradient(&mut self.w1, &incoming.w1, 1.0)?;
        add_scaled_gradient(&mut self.b1, &incoming.b1, 1.0)?;
        add_scaled_gradient(&mut self.w2, &incoming.w2, 1.0)?;
        add_scaled_gradient(&mut self.b2, &incoming.b2, 1.0)?;
        add_scaled_gradient(&mut self.output, &incoming.output, 1.0)?;
        add_scaled_gradient(&mut self.output_bias, &incoming.output_bias, 1.0)?;
        Ok(())
    }
}

fn add_scaled_gradient(
    accumulated: &mut [f64],
    incoming: &[f64],
    scale: f64,
) -> Result<(), ModelError> {
    if accumulated.len() != incoming.len() {
        return Err(ModelError::ShapeMismatch);
    }
    if !scale.is_finite() || scale < 0.0 || incoming.iter().any(|value| !value.is_finite()) {
        return Err(ModelError::InvalidLogits);
    }
    for (total, value) in accumulated.iter_mut().zip(incoming) {
        *total += value * scale;
    }
    if accumulated.iter().all(|value| value.is_finite()) {
        Ok(())
    } else {
        Err(ModelError::InvalidLogits)
    }
}

fn decoder_sequence_gradients(
    model: &DecoderModel,
    tokens: &[u16],
    normalization: f64,
) -> Result<(f64, DecoderParameterGradients), ModelError> {
    if !normalization.is_finite() || normalization <= 0.0 {
        return Err(ModelError::InvalidConfiguration);
    }
    let targets = next_byte_targets(tokens)?;
    let input_tokens = &tokens[..tokens.len() - 1];
    let (logits, cache) = model.forward_with_cache(input_tokens)?;
    let loss = next_byte_cross_entropy(&logits, &targets)?;

    let mut logit_gradients = Vec::with_capacity(logits.len());
    for (row, &target) in logits.iter().zip(&targets) {
        let mut gradient = softmax_cross_entropy_gradient(row, target)?;
        for value in &mut gradient {
            *value *= normalization;
        }
        logit_gradients.push(gradient);
    }

    let output_head = output_head_backward(
        &cache.final_hidden_states,
        &model.output,
        &logit_gradients,
        BYTE_VOCAB_SIZE,
    )?;
    let feed_forward = feed_forward_backward(
        &cache.attention_states,
        &model.w1,
        &model.b1,
        &model.w2,
        &model.b2,
        &output_head.hidden_states,
        FeedForwardConfig {
            hidden_size: HIDDEN,
            ffn_size: FFN,
        },
    )?;
    let attention = causal_attention_backward(
        &cache.embedding_states,
        AttentionParameters {
            wq: &model.wq,
            wk: &model.wk,
            wv: &model.wv,
            wo: &model.wo,
        },
        &feed_forward.inputs,
        AttentionConfig {
            hidden_size: HIDDEN,
            heads: HEADS,
        },
    )?;
    let embedding = embedding_backward(
        input_tokens,
        &attention.inputs,
        EmbeddingConfig {
            vocab_size: BYTE_VOCAB_SIZE,
            hidden_size: HIDDEN,
            context_length: model.config.context_length,
        },
    )?;

    let mut gradients = DecoderParameterGradients::new(model);
    gradients.accumulate(&embedding, &attention, &feed_forward, &output_head, 1.0)?;
    Ok((loss, gradients))
}

impl DecoderOptimizerStates {
    fn new(model: &DecoderModel) -> Self {
        Self {
            token_embedding: AdamState::new(model.token_embedding.len()),
            position_embedding: AdamState::new(model.position_embedding.len()),
            wq: AdamState::new(model.wq.len()),
            wk: AdamState::new(model.wk.len()),
            wv: AdamState::new(model.wv.len()),
            wo: AdamState::new(model.wo.len()),
            w1: AdamState::new(model.w1.len()),
            b1: AdamState::new(model.b1.len()),
            w2: AdamState::new(model.w2.len()),
            b2: AdamState::new(model.b2.len()),
            output: AdamState::new(model.output.len()),
            output_bias: AdamState::new(model.output_bias.len()),
        }
    }

    fn update(
        &mut self,
        model: &mut DecoderModel,
        gradients: &DecoderParameterGradients,
        config: AdamConfig,
    ) -> Result<(), ModelError> {
        self.token_embedding.update(
            &mut model.token_embedding,
            &gradients.token_embedding,
            config,
        )?;
        self.position_embedding.update(
            &mut model.position_embedding,
            &gradients.position_embedding,
            config,
        )?;
        self.wq.update(&mut model.wq, &gradients.wq, config)?;
        self.wk.update(&mut model.wk, &gradients.wk, config)?;
        self.wv.update(&mut model.wv, &gradients.wv, config)?;
        self.wo.update(&mut model.wo, &gradients.wo, config)?;
        self.w1.update(&mut model.w1, &gradients.w1, config)?;
        self.b1.update(&mut model.b1, &gradients.b1, config)?;
        self.w2.update(&mut model.w2, &gradients.w2, config)?;
        self.b2.update(&mut model.b2, &gradients.b2, config)?;
        self.output
            .update(&mut model.output, &gradients.output, config)?;
        self.output_bias
            .update(&mut model.output_bias, &gradients.output_bias, config)?;
        Ok(())
    }
}

/// Token-weighted mini-batch trainer for the complete one-block decoder.
#[derive(Debug, Clone)]
pub struct DecoderTrainer {
    optimizer_config: AdamConfig,
    optimizers: DecoderOptimizerStates,
    step: u64,
}

impl DecoderTrainer {
    pub fn new(model: &DecoderModel, optimizer_config: AdamConfig) -> Self {
        Self {
            optimizer_config,
            optimizers: DecoderOptimizerStates::new(model),
            step: 0,
        }
    }

    pub const fn step(&self) -> u64 {
        self.step
    }

    /// Computes mean next-byte cross-entropy without changing model or optimizer state.
    pub fn loss(&self, model: &DecoderModel, tokens: &[u16]) -> Result<f64, ModelError> {
        let targets = next_byte_targets(tokens)?;
        let logits = model.forward(&tokens[..tokens.len() - 1])?;
        next_byte_cross_entropy(&logits, &targets)
    }

    /// Performs one complete forward/backward pass over a token-weighted mini-batch,
    /// accumulates all gradients at the same parameter values, then applies one AdamW update.
    /// The returned loss is averaged over all predicted bytes in the batch.
    pub fn train_batch<T: AsRef<[u16]>>(
        &mut self,
        model: &mut DecoderModel,
        batch: &[T],
    ) -> Result<f64, ModelError> {
        if batch.is_empty() {
            return Err(ModelError::EmptyInput);
        }

        let sequences = batch
            .iter()
            .map(|sequence| sequence.as_ref())
            .collect::<Vec<_>>();
        let mut total_targets = 0usize;
        for sequence in &sequences {
            let targets = next_byte_targets(sequence)?;
            total_targets = total_targets
                .checked_add(targets.len())
                .ok_or(ModelError::InvalidConfiguration)?;
        }
        let normalization = 1.0 / total_targets as f64;
        let mut weighted_loss = 0.0;
        let mut gradients = DecoderParameterGradients::new(model);

        for tokens in sequences {
            let (sequence_loss, sequence_gradients) =
                decoder_sequence_gradients(model, tokens, normalization)?;
            weighted_loss += sequence_loss * (tokens.len() - 1) as f64;
            if !weighted_loss.is_finite() {
                return Err(ModelError::InvalidLogits);
            }
            gradients.add_assign(&sequence_gradients)?;
        }

        let loss = weighted_loss / total_targets as f64;
        if !loss.is_finite() {
            return Err(ModelError::InvalidLogits);
        }
        let next_step = self
            .step
            .checked_add(1)
            .ok_or(ModelError::InvalidConfiguration)?;
        let mut next_model = model.clone();
        let mut next_optimizers = self.optimizers.clone();
        next_optimizers.update(&mut next_model, &gradients, self.optimizer_config)?;

        *model = next_model;
        self.optimizers = next_optimizers;
        self.step = next_step;
        Ok(loss)
    }

    /// Compatibility wrapper that trains on a one-sequence mini-batch.
    pub fn train_step(
        &mut self,
        model: &mut DecoderModel,
        tokens: &[u16],
    ) -> Result<f64, ModelError> {
        self.train_batch(model, &[tokens])
    }

    /// Serialize model weights, optimizer moments/configuration, and the trainer step together.
    /// This format is sufficient to resume training with the same AdamW update sequence.
    pub fn to_training_checkpoint_bytes(
        &self,
        model: &DecoderModel,
    ) -> Result<Vec<u8>, ModelError> {
        if !is_valid_adam_config(self.optimizer_config) {
            return Err(ModelError::InvalidCheckpoint);
        }
        let model_bytes = model.to_checkpoint_bytes()?;
        let mut bytes = Vec::new();
        bytes.extend_from_slice(TRAINING_CHECKPOINT_MAGIC);
        append_checkpoint_length(&mut bytes, model_bytes.len())?;
        bytes.extend_from_slice(&model_bytes);
        bytes.extend_from_slice(&self.step.to_le_bytes());
        for value in [
            self.optimizer_config.learning_rate,
            self.optimizer_config.beta1,
            self.optimizer_config.beta2,
            self.optimizer_config.epsilon,
            self.optimizer_config.weight_decay,
        ] {
            if !value.is_finite() {
                return Err(ModelError::InvalidCheckpoint);
            }
            bytes.extend_from_slice(&value.to_le_bytes());
        }

        for (state, expected_len) in [
            (
                &self.optimizers.token_embedding,
                model.token_embedding.len(),
            ),
            (
                &self.optimizers.position_embedding,
                model.position_embedding.len(),
            ),
            (&self.optimizers.wq, model.wq.len()),
            (&self.optimizers.wk, model.wk.len()),
            (&self.optimizers.wv, model.wv.len()),
            (&self.optimizers.wo, model.wo.len()),
            (&self.optimizers.w1, model.w1.len()),
            (&self.optimizers.b1, model.b1.len()),
            (&self.optimizers.w2, model.w2.len()),
            (&self.optimizers.b2, model.b2.len()),
            (&self.optimizers.output, model.output.len()),
            (&self.optimizers.output_bias, model.output_bias.len()),
        ] {
            append_adam_state(&mut bytes, state, expected_len, self.step)?;
        }
        Ok(bytes)
    }

    /// Restore a model and trainer together, validating every optimizer state before returning.
    pub fn from_training_checkpoint_bytes(
        bytes: &[u8],
    ) -> Result<(DecoderModel, Self), ModelError> {
        if bytes.len() < 16 || &bytes[..8] != TRAINING_CHECKPOINT_MAGIC {
            return Err(ModelError::InvalidCheckpoint);
        }
        let mut cursor = 8;
        let model_length = usize::try_from(read_checkpoint_u64(bytes, &mut cursor)?)
            .map_err(|_| ModelError::InvalidCheckpoint)?;
        let model_end = cursor
            .checked_add(model_length)
            .ok_or(ModelError::InvalidCheckpoint)?;
        let model_bytes = bytes
            .get(cursor..model_end)
            .ok_or(ModelError::InvalidCheckpoint)?;
        let model = DecoderModel::from_checkpoint_bytes(model_bytes)?;
        cursor = model_end;

        let step = read_checkpoint_u64(bytes, &mut cursor)?;
        let config_values = read_checkpoint_values(bytes, &mut cursor, 5)?;
        let optimizer_config = AdamConfig {
            learning_rate: config_values[0],
            beta1: config_values[1],
            beta2: config_values[2],
            epsilon: config_values[3],
            weight_decay: config_values[4],
        };
        if !is_valid_adam_config(optimizer_config) {
            return Err(ModelError::InvalidCheckpoint);
        }

        let optimizers = DecoderOptimizerStates {
            token_embedding: read_adam_state(
                bytes,
                &mut cursor,
                model.token_embedding.len(),
                step,
            )?,
            position_embedding: read_adam_state(
                bytes,
                &mut cursor,
                model.position_embedding.len(),
                step,
            )?,
            wq: read_adam_state(bytes, &mut cursor, model.wq.len(), step)?,
            wk: read_adam_state(bytes, &mut cursor, model.wk.len(), step)?,
            wv: read_adam_state(bytes, &mut cursor, model.wv.len(), step)?,
            wo: read_adam_state(bytes, &mut cursor, model.wo.len(), step)?,
            w1: read_adam_state(bytes, &mut cursor, model.w1.len(), step)?,
            b1: read_adam_state(bytes, &mut cursor, model.b1.len(), step)?,
            w2: read_adam_state(bytes, &mut cursor, model.w2.len(), step)?,
            b2: read_adam_state(bytes, &mut cursor, model.b2.len(), step)?,
            output: read_adam_state(bytes, &mut cursor, model.output.len(), step)?,
            output_bias: read_adam_state(bytes, &mut cursor, model.output_bias.len(), step)?,
        };
        if cursor != bytes.len() {
            return Err(ModelError::InvalidCheckpoint);
        }
        Ok((
            model,
            Self {
                optimizer_config,
                optimizers,
                step,
            },
        ))
    }
}
/// LayerNorm without learned scale/bias, using epsilon 1e-5.
pub fn layer_norm(input: &[f64]) -> Vec<f64> {
    let mean = input.iter().sum::<f64>() / input.len() as f64;
    let variance = input.iter().map(|v| (v - mean) * (v - mean)).sum::<f64>() / input.len() as f64;
    let inverse = 1.0 / (variance + 1e-5).sqrt();
    input.iter().map(|v| (v - mean) * inverse).collect()
}

/// Backpropagates through the current non-affine LayerNorm implementation.
pub fn layer_norm_backward(
    input: &[f64],
    upstream_gradient: &[f64],
) -> Result<Vec<f64>, ModelError> {
    if input.is_empty() || upstream_gradient.is_empty() {
        return Err(ModelError::EmptyInput);
    }
    if input.len() != upstream_gradient.len() {
        return Err(ModelError::ShapeMismatch);
    }
    if input
        .iter()
        .chain(upstream_gradient)
        .any(|value| !value.is_finite())
    {
        return Err(ModelError::InvalidLogits);
    }

    let mean = input.iter().sum::<f64>() / input.len() as f64;
    let variance = input
        .iter()
        .map(|value| (value - mean).powi(2))
        .sum::<f64>()
        / input.len() as f64;
    let inverse_std = 1.0 / (variance + 1e-5).sqrt();
    let normalized: Vec<f64> = input
        .iter()
        .map(|value| (value - mean) * inverse_std)
        .collect();
    let mean_gradient = upstream_gradient.iter().sum::<f64>() / input.len() as f64;
    let mean_gradient_normalized = upstream_gradient
        .iter()
        .zip(&normalized)
        .map(|(gradient, value)| gradient * value)
        .sum::<f64>()
        / input.len() as f64;

    let gradient: Vec<f64> = upstream_gradient
        .iter()
        .zip(&normalized)
        .map(|(upstream, normalized_value)| {
            inverse_std * (upstream - mean_gradient - normalized_value * mean_gradient_normalized)
        })
        .collect();

    if gradient.iter().all(|value| value.is_finite()) {
        Ok(gradient)
    } else {
        Err(ModelError::InvalidLogits)
    }
}

fn gelu_derivative(value: f64) -> f64 {
    let cubic = value + 0.044_715 * value.powi(3);
    let scaled = 0.797_884_560_8 * cubic;
    let tanh = scaled.tanh();
    let scaled_derivative = 0.797_884_560_8 * (1.0 + 3.0 * 0.044_715 * value.powi(2));
    0.5 * (1.0 + tanh) + 0.5 * value * (1.0 - tanh * tanh) * scaled_derivative
}

fn gelu(value: f64) -> f64 {
    let scaled = 0.797_884_560_8 * (value + 0.044_715 * value.powi(3));
    0.5 * value * (1.0 + scaled.tanh())
}

struct SplitMix64(u64);

impl SplitMix64 {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    fn symmetric(&mut self, bound: f64) -> f64 {
        let unit = (self.next() >> 11) as f64 / ((1u64 << 53) as f64);
        (unit * 2.0 - 1.0) * bound
    }
}

#[cfg(test)]
mod composed_gradient_tests {
    use super::{
        decoder_sequence_gradients, next_byte_cross_entropy, next_byte_targets, DecoderConfig,
        DecoderModel,
    };

    type ParameterAccessor = for<'a> fn(&'a mut DecoderModel) -> &'a mut Vec<f64>;

    fn objective(model: &DecoderModel, tokens: &[u16]) -> f64 {
        let targets = next_byte_targets(tokens).unwrap();
        let logits = model.forward(&tokens[..tokens.len() - 1]).unwrap();
        next_byte_cross_entropy(&logits, &targets).unwrap()
    }

    fn assert_parameter_gradient(
        model: &DecoderModel,
        tokens: &[u16],
        analytic: f64,
        index: usize,
        access: ParameterAccessor,
        label: &str,
    ) {
        let epsilon = 1e-5;
        let mut plus = model.clone();
        let mut minus = model.clone();
        access(&mut plus)[index] += epsilon;
        access(&mut minus)[index] -= epsilon;
        let numerical = (objective(&plus, tokens) - objective(&minus, tokens)) / (2.0 * epsilon);
        let tolerance = 3e-4 * (1.0 + numerical.abs());
        assert!(
            (analytic - numerical).abs() <= tolerance,
            "{label}[{index}] gradient mismatch: analytic={analytic}, numerical={numerical}, tolerance={tolerance}"
        );
    }

    #[test]
    fn attention_projection_gradients_match_finite_differences_through_decoder_loss() {
        let tokens = [7_u16, 9, 7, 11];
        let model =
            DecoderModel::new(0x4845_4152_5401, DecoderConfig { context_length: 8 }).unwrap();
        let (_, gradients) =
            decoder_sequence_gradients(&model, &tokens, 1.0 / (tokens.len() - 1) as f64).unwrap();

        // The numerical objective is the complete next-byte loss, so each
        // attention derivative is checked through the downstream FFN and head.
        assert_parameter_gradient(
            &model,
            &tokens,
            gradients.wq[13],
            13,
            |model| &mut model.wq,
            "wq",
        );
        assert_parameter_gradient(
            &model,
            &tokens,
            gradients.wk[28],
            28,
            |model| &mut model.wk,
            "wk",
        );
        assert_parameter_gradient(
            &model,
            &tokens,
            gradients.wv[5],
            5,
            |model| &mut model.wv,
            "wv",
        );
        assert_parameter_gradient(
            &model,
            &tokens,
            gradients.wo[19],
            19,
            |model| &mut model.wo,
            "wo",
        );
    }
}

#[cfg(test)]
mod greedy_generation_tests {
    use super::{DecoderConfig, DecoderModel, ModelError};

    #[test]
    fn greedy_generation_is_deterministic_and_returns_only_the_continuation() {
        let model =
            DecoderModel::new(0x5341_4B55_5241, DecoderConfig { context_length: 4 }).unwrap();
        let prompt = [83_u16, 97, 107, 117];

        let first = model.generate_greedy(&prompt, 8).unwrap();
        let second = model.generate_greedy(&prompt, 8).unwrap();

        assert_eq!(first.len(), 8);
        assert_eq!(first, second);
        assert!(first.iter().all(|token| *token < 256));
    }

    #[test]
    fn greedy_generation_uses_the_most_recent_context_window() {
        let model =
            DecoderModel::new(0x5341_4B55_5241, DecoderConfig { context_length: 3 }).unwrap();
        let prompt = [1_u16, 2, 3, 4, 5];
        let expected = model.forward(&[3, 4, 5]).unwrap();
        let expected_token = expected[2]
            .iter()
            .enumerate()
            .fold((0usize, f64::NEG_INFINITY), |best, (index, score)| {
                if *score > best.1 {
                    (index, *score)
                } else {
                    best
                }
            })
            .0 as u16;

        assert_eq!(
            model.generate_greedy(&prompt, 1).unwrap(),
            vec![expected_token]
        );
    }

    #[test]
    fn greedy_generation_validates_prompt_even_for_zero_new_tokens() {
        let model = DecoderModel::new(1, DecoderConfig { context_length: 4 }).unwrap();

        assert_eq!(model.generate_greedy(&[], 0), Err(ModelError::EmptyInput));
        assert_eq!(
            model.generate_greedy(&[256], 0),
            Err(ModelError::TokenOutOfRange)
        );
        assert_eq!(model.generate_greedy(&[1, 2], 0), Ok(Vec::new()));
    }
}

#[cfg(test)]
mod forward_error_tests {
    use super::{DecoderConfig, DecoderModel, ModelError};

    #[test]
    fn forward_reports_non_finite_model_output_as_invalid_logits() {
        let mut model =
            DecoderModel::new(0x4845_4152_5401, DecoderConfig { context_length: 4 }).unwrap();
        model.output[0] = f64::NAN;

        assert_eq!(model.forward(&[83]), Err(ModelError::InvalidLogits));
    }
}
