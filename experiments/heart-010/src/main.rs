use heart008_benchmark::{Example, Heart008Model, Task};
use std::time::Instant;

fn rows() -> Vec<Example> {
    (0..24)
        .map(|i| {
            let task = Task::ALL[i % 3];
            let length = 3 + i % 6;
            let symbols: Vec<u8> = (0..length)
                .map(|j| (((i * 7 + j * 11 + task as usize * 3) ^ (j * 5)) % 16) as u8)
                .collect();
            let target = task.target(&symbols).expect("valid synthetic sequence");
            Example {
                sample_id: i as u64,
                task,
                symbols,
                target,
            }
        })
        .collect()
}

fn main() {
    let rows = rows();
    let mut model = Heart008Model::new(42).expect("model init");
    for row in rows.iter().take(4) {
        model.probabilities(row).expect("warmup");
    }

    let infer_n = 2_000usize;
    let started = Instant::now();
    let mut checksum = 0.0;
    for i in 0..infer_n {
        let probabilities = model
            .probabilities(&rows[i % rows.len()])
            .expect("inference");
        checksum += probabilities[i % 8];
    }
    let infer_s = started.elapsed().as_secs_f64();

    let train_steps = 12usize;
    let batch_size = 8usize;
    let started = Instant::now();
    for step in 0..train_steps {
        let batch: Vec<_> = (0..batch_size)
            .map(|j| rows[(step * batch_size + j) % rows.len()].clone())
            .collect();
        model.train_batch(&batch).expect("training update");
    }
    let train_s = started.elapsed().as_secs_f64();
    let probe = model.probabilities(&rows[0]).expect("probe");
    println!(
        "language=rust implementation=optimized-rust parameters={}",
        model.parameter_count()
    );
    println!("inference_calls={infer_n} inference_seconds={infer_s:.6} inference_per_second={:.2} checksum={checksum:.12}", infer_n as f64 / infer_s);
    println!("training_steps={train_steps} batch_size={batch_size} examples={} training_seconds={train_s:.6} updates_per_second={:.4}", train_steps*batch_size, train_steps as f64 / train_s);
    println!("final_probe_probability={:.12}", probe[0]);
}
