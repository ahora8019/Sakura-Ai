use burn::tensor::{Device, Tensor};
use std::hint::black_box;
use std::time::{Duration, Instant};

const INPUT: [[f32; 4]; 4] = [
    [1.0, 0.0, 0.0, 0.0],
    [0.0, 1.0, 0.0, 0.0],
    [0.0, 0.0, 1.0, 0.0],
    [0.0, 0.0, 0.0, 1.0],
];
const WEIGHTS: [[f32; 4]; 4] = [
    [0.10, 0.20, 0.30, 0.40],
    [0.50, 0.60, 0.70, 0.80],
    [0.90, 1.00, 1.10, 1.20],
    [1.30, 1.40, 1.50, 1.60],
];
const TARGET: [[f32; 4]; 4] = [
    [0.20, 0.10, 0.40, 0.30],
    [0.40, 0.70, 0.60, 0.90],
    [1.00, 0.80, 1.20, 1.10],
    [1.50, 1.30, 1.70, 1.40],
];

#[derive(Debug, Clone)]
pub struct StepResult {
    pub loss: f64,
    pub gradient_l2: f64,
    pub gradient: Vec<f64>,
}

#[derive(Debug)]
pub struct BenchmarkReport {
    pub device_initialization: Duration,
    pub baseline_step: Duration,
    pub burn_step: Duration,
    pub iterations: u32,
    pub result: StepResult,
}

pub fn reference_step() -> StepResult {
    let mut prediction = [[0.0_f64; 4]; 4];
    for row in 0..4 {
        for column in 0..4 {
            for inner in 0..4 {
                prediction[row][column] +=
                    f64::from(INPUT[row][inner]) * f64::from(WEIGHTS[inner][column]);
            }
        }
    }

    let mut loss = 0.0;
    let mut gradient = Vec::with_capacity(16);
    for row in 0..4 {
        for column in 0..4 {
            let difference = prediction[row][column] - f64::from(TARGET[row][column]);
            loss += difference * difference;
            gradient.push(2.0 * difference / 16.0);
        }
    }
    let gradient_l2 = gradient
        .iter()
        .map(|value| value * value)
        .sum::<f64>()
        .sqrt();

    StepResult {
        loss: loss / 16.0,
        gradient_l2,
        gradient,
    }
}

pub fn burn_step() -> Result<StepResult, String> {
    let device = Device::flex().autodiff();
    burn_step_on(&device)
}

fn burn_step_on(device: &Device) -> Result<StepResult, String> {
    let input = Tensor::<2>::from_floats(INPUT, device);
    let weights = Tensor::<2>::from_floats(WEIGHTS, device).require_grad();
    let target = Tensor::<2>::from_floats(TARGET, device);

    let loss = (input.matmul(weights.clone()) - target)
        .powf_scalar(2.0)
        .mean();
    let gradients = loss.backward();
    let weight_gradient = weights
        .grad(&gradients)
        .ok_or_else(|| "Burn did not retain the weight gradient".to_owned())?;

    let loss_value = f64::from(loss.into_scalar::<f32>());
    let gradient = weight_gradient
        .into_data()
        .try_to_vec::<f32>()
        .map_err(|error| error.to_string())?
        .into_iter()
        .map(f64::from)
        .collect::<Vec<_>>();
    let gradient_l2 = gradient
        .iter()
        .map(|value| value * value)
        .sum::<f64>()
        .sqrt();

    Ok(StepResult {
        loss: loss_value,
        gradient_l2,
        gradient,
    })
}

pub fn benchmark(iterations: u32) -> Result<BenchmarkReport, String> {
    if iterations == 0 {
        return Err("iterations must be greater than zero".to_owned());
    }

    let initialization_started = Instant::now();
    let device = Device::flex().autodiff();
    let device_initialization = initialization_started.elapsed();

    for _ in 0..5 {
        black_box(reference_step());
        black_box(burn_step_on(&device)?);
    }

    let mut baseline_samples = Vec::with_capacity(5);
    let mut burn_samples = Vec::with_capacity(5);
    let mut result = StepResult {
        loss: 0.0,
        gradient_l2: 0.0,
        gradient: Vec::new(),
    };

    for _ in 0..5 {
        let baseline_started = Instant::now();
        for _ in 0..iterations {
            black_box(reference_step());
        }
        baseline_samples.push(baseline_started.elapsed() / iterations);

        let burn_started = Instant::now();
        for _ in 0..iterations {
            result = black_box(burn_step_on(&device)?);
        }
        burn_samples.push(burn_started.elapsed() / iterations);
    }

    baseline_samples.sort_by_key(Duration::as_nanos);
    burn_samples.sort_by_key(Duration::as_nanos);
    let baseline_step = baseline_samples[baseline_samples.len() / 2];
    let burn_step = burn_samples[burn_samples.len() / 2];

    Ok(BenchmarkReport {
        device_initialization,
        baseline_step,
        burn_step,
        iterations,
        result,
    })
}

#[cfg(test)]
mod unit_tests {
    use super::{burn_step, reference_step};

    #[test]
    fn burn_loss_and_gradient_are_finite() {
        let result = burn_step().expect("Flex CPU backend should execute");
        assert!(result.loss.is_finite());
        assert!(result.gradient_l2.is_finite());
    }

    #[test]
    fn reference_calculation_is_stable() {
        let first = reference_step();
        let second = reference_step();
        assert_eq!(first.loss, second.loss);
        assert_eq!(first.gradient_l2, second.gradient_l2);
    }
}
