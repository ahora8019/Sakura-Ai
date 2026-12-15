use heart011_transformer::{AdamConfig, DecoderConfig, DecoderModel, DecoderTrainer};
use std::hint::black_box;
use std::time::Instant;

fn main() {
    let mut model = DecoderModel::new(0x5341_4B55_5241, DecoderConfig::default())
        .expect("valid decoder configuration");
    let sequence: Vec<u16> = (0..33).map(|index| 32 + (index % 90) as u16).collect();
    let input = &sequence[..sequence.len() - 1];
    let inference_iterations = 256;

    let start = Instant::now();
    let mut checksum = 0.0;
    for _ in 0..inference_iterations {
        let logits = model.forward(input).expect("inference");
        checksum += logits[0][0];
        black_box(logits);
    }
    let inference_elapsed = start.elapsed();

    let mut trainer = DecoderTrainer::new(
        &model,
        AdamConfig {
            learning_rate: 1e-3,
            weight_decay: 0.0,
            ..AdamConfig::default()
        },
    );
    let training_iterations = 32;
    let start = Instant::now();
    let mut final_loss = 0.0;
    for _ in 0..training_iterations {
        final_loss = trainer
            .train_step(&mut model, &sequence)
            .expect("training step");
    }
    let training_elapsed = start.elapsed();

    println!("architecture=decoder-only-transformer");
    println!("parameters={}", model.parameter_count());
    println!(
        "inference_iterations={inference_iterations} input_bytes={} elapsed_ms={:.3} requests_per_second={:.2} checksum={checksum:.9}",
        input.len(),
        inference_elapsed.as_secs_f64() * 1_000.0,
        inference_iterations as f64 / inference_elapsed.as_secs_f64()
    );
    println!(
        "training_steps={training_iterations} sequence_bytes={} elapsed_ms={:.3} steps_per_second={:.2} final_pre_update_loss={final_loss:.6}",
        sequence.len(),
        training_elapsed.as_secs_f64() * 1_000.0,
        training_iterations as f64 / training_elapsed.as_secs_f64()
    );
}
