//! HEART-011: a small, dependency-free, decoder-only Transformer inference prototype.
//! Token IDs follow HEART-009's byte-level base vocabulary (0..=255).

pub const BYTE_VOCAB_SIZE: usize = 256;
const HIDDEN: usize = 64;
const HEADS: usize = 4;
const HEAD_DIM: usize = HIDDEN / HEADS;
const FFN: usize = 128;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DecoderConfig {
    pub context_length: usize,
}

impl Default for DecoderConfig {
    fn default() -> Self {
        Self { context_length: 64 }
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
}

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

    pub const fn config(&self) -> DecoderConfig {
        self.config
    }

    /// Returns next-byte logits for each prefix position. Row i can depend only on tokens 0..=i.
    pub fn forward(&self, tokens: &[u16]) -> Result<Vec<Vec<f64>>, ModelError> {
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
            let t = usize::from(token) * HIDDEN;
            let p = position * HIDDEN;
            for d in 0..HIDDEN {
                x[position][d] = self.token_embedding[t + d] + self.position_embedding[p + d];
            }
        }

        // Pre-LN causal self-attention.
        let normalized: Vec<Vec<f64>> = x.iter().map(|row| layer_norm(row)).collect();
        let q = project(&normalized, &self.wq, HIDDEN, HIDDEN);
        let k = project(&normalized, &self.wk, HIDDEN, HIDDEN);
        let v = project(&normalized, &self.wv, HIDDEN, HIDDEN);
        let mut attended = vec![vec![0.0; HIDDEN]; length];
        for head in 0..HEADS {
            let start = head * HEAD_DIM;
            for position in 0..length {
                let mut scores = Vec::with_capacity(position + 1);
                for prior_key in k.iter().take(position + 1) {
                    let dot: f64 = (0..HEAD_DIM)
                        .map(|d| q[position][start + d] * prior_key[start + d])
                        .sum();
                    scores.push(dot / (HEAD_DIM as f64).sqrt());
                }
                let max = scores.iter().copied().fold(f64::NEG_INFINITY, f64::max);
                let mut weights: Vec<f64> = scores.iter().map(|s| (s - max).exp()).collect();
                let sum: f64 = weights.iter().sum();
                for weight in &mut weights {
                    *weight /= sum;
                }
                for d in 0..HEAD_DIM {
                    attended[position][start + d] = weights
                        .iter()
                        .enumerate()
                        .map(|(prior, weight)| weight * v[prior][start + d])
                        .sum();
                }
            }
        }
        let attention_output = project(&attended, &self.wo, HIDDEN, HIDDEN);
        for position in 0..length {
            for d in 0..HIDDEN {
                x[position][d] += attention_output[position][d];
            }
        }

        // Pre-LN feed-forward residual block with tanh-approximate GELU.
        for row in &mut x {
            let norm = layer_norm(row);
            let mut hidden = vec![0.0; FFN];
            for j in 0..FFN {
                let mut value = self.b1[j];
                for i in 0..HIDDEN {
                    value += norm[i] * self.w1[i * FFN + j];
                }
                hidden[j] = gelu(value);
            }
            for d in 0..HIDDEN {
                let mut value = self.b2[d];
                for j in 0..FFN {
                    value += hidden[j] * self.w2[j * HIDDEN + d];
                }
                row[d] += value;
            }
        }

        let mut logits = vec![vec![0.0; BYTE_VOCAB_SIZE]; length];
        for position in 0..length {
            let norm = layer_norm(&x[position]);
            for token in 0..BYTE_VOCAB_SIZE {
                let mut value = self.output_bias[token];
                for d in 0..HIDDEN {
                    value += norm[d] * self.output[d * BYTE_VOCAB_SIZE + token];
                }
                logits[position][token] = value;
            }
        }
        if logits.iter().flatten().any(|value| !value.is_finite()) {
            return Err(ModelError::InvalidConfiguration);
        }
        Ok(logits)
    }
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
