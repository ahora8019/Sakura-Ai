use std::hint::black_box;
use std::time::Instant;

use heart009_tokenizer::{BpeConfig, BpeTokenizer};

const VOCAB_SIZE: usize = 512;
const MIN_PAIR_FREQUENCY: usize = 2;
const ITERATIONS: usize = 64;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let corpus = [
        "سلام! امروز روی ساکورا کار می‌کنیم.",
        "این یک نمونهٔ فارسی برای آزمایش توکنایزر است.",
        "Sakura AI is a local-first coding and project assistant.",
        "The tokenizer must preserve exact Unicode input.",
        "نیم‌فاصله، نشانه‌گذاری، اعداد ۱۲۳ و emoji 🌸",
        "Rust provides predictable memory and execution behavior.",
        "Persian and English can appear in the same sentence.",
        "Do not normalize Arabic ي/ك into Persian ی/ک implicitly.",
    ];

    let train_started = Instant::now();
    let tokenizer = BpeTokenizer::train(
        &corpus,
        BpeConfig {
            max_vocab_size: VOCAB_SIZE,
            min_pair_frequency: MIN_PAIR_FREQUENCY,
        },
    )?;
    let train_elapsed = train_started.elapsed();

    let sample = corpus.join("\n");
    let workload = sample.repeat(128);
    let input_bytes = workload.len();

    let encode_started = Instant::now();
    let mut last_ids = Vec::new();
    for _ in 0..ITERATIONS {
        last_ids = tokenizer.encode(black_box(&workload))?;
        black_box(&last_ids);
    }
    let encode_elapsed = encode_started.elapsed();

    let decode_started = Instant::now();
    let mut last_text = String::new();
    for _ in 0..ITERATIONS {
        last_text = tokenizer.decode(black_box(&last_ids))?;
        black_box(&last_text);
    }
    let decode_elapsed = decode_started.elapsed();

    if last_text != workload {
        return Err("benchmark round-trip mismatch".into());
    }

    let total_bytes = input_bytes.saturating_mul(ITERATIONS);
    let encode_mib_s = total_bytes as f64 / encode_elapsed.as_secs_f64() / (1024.0 * 1024.0);
    let decode_mib_s = total_bytes as f64 / decode_elapsed.as_secs_f64() / (1024.0 * 1024.0);

    println!("HEART-009 tokenizer microbenchmark (diagnostic; no acceptance threshold)");
    println!("rust_profile=release");
    println!("vocab_size={}", tokenizer.vocab_size());
    println!("input_bytes_per_iteration={input_bytes}");
    println!("encoded_tokens_per_iteration={}", last_ids.len());
    println!("iterations={ITERATIONS}");
    println!("train_ms={:.3}", train_elapsed.as_secs_f64() * 1_000.0);
    println!(
        "encode_ms_total={:.3}",
        encode_elapsed.as_secs_f64() * 1_000.0
    );
    println!(
        "decode_ms_total={:.3}",
        decode_elapsed.as_secs_f64() * 1_000.0
    );
    println!("encode_mib_per_second={encode_mib_s:.3}");
    println!("decode_mib_per_second={decode_mib_s:.3}");

    Ok(())
}
