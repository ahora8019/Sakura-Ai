use heart004_experiment::{Heart004Model, MAX_TRAINING_STEPS};
use std::hint::black_box;
use std::time::Instant;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let steps = MAX_TRAINING_STEPS.min(8_000);
    let mut model = Heart004Model::new(2026)?;

    let training_started = Instant::now();
    model.train(steps)?;
    let training_elapsed = training_started.elapsed();
    let metrics = model.evaluate();

    let inference_iterations = 20_000u32;
    let alphabet = ['a', 'b', 'c', 'd', 'e', 'f'];
    let mut prediction_checksum = 0u8;
    let inference_started = Instant::now();
    for index in 0..inference_iterations {
        let first_index = index as usize % alphabet.len();
        let second_index = (first_index + 1) % alphabet.len();
        let first = black_box(alphabet[first_index]);
        let second = black_box(alphabet[second_index]);
        prediction_checksum ^= black_box(model.predict_next_context(first, second)? as u8);
    }
    black_box(prediction_checksum);
    let inference_elapsed = inference_started.elapsed();
    let inference_ns = inference_elapsed.as_nanos() / u128::from(inference_iterations);

    let checkpoint_path =
        std::env::temp_dir().join(format!("heart004-benchmark-{}.json", std::process::id()));
    model.save_checkpoint(&checkpoint_path)?;
    let checkpoint_bytes = std::fs::metadata(&checkpoint_path)?.len();
    std::fs::remove_file(&checkpoint_path)?;

    let peak_rss_kib = peak_rss_kib().unwrap_or(0);
    println!("HEART-004 tiny character-level model benchmark");
    println!(
        "os={} arch={}",
        std::env::consts::OS,
        std::env::consts::ARCH
    );
    println!("parameter_count={}", model.parameter_count());
    println!("training_steps={steps}");
    println!("training_elapsed_ns={}", training_elapsed.as_nanos());
    println!(
        "training_cross_entropy={:.8}",
        metrics.training_cross_entropy
    );
    println!(
        "held_out_cross_entropy={:.8}",
        metrics.held_out_cross_entropy
    );
    println!(
        "unigram_baseline_cross_entropy={:.8}",
        metrics.unigram_baseline_cross_entropy
    );
    println!("held_out_accuracy={:.4}", metrics.held_out_accuracy);
    println!("inference_iterations={inference_iterations}");
    println!("inference_avg_ns={inference_ns}");
    println!("checkpoint_bytes={checkpoint_bytes}");
    println!("process_peak_rss_kib={peak_rss_kib}");
    Ok(())
}

fn peak_rss_kib() -> Option<u64> {
    let status = std::fs::read_to_string("/proc/self/status").ok()?;
    status.lines().find_map(|line| {
        let value = line.strip_prefix("VmHWM:")?;
        value.split_whitespace().next()?.parse().ok()
    })
}
