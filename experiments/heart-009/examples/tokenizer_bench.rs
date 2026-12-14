use std::hint::black_box;
use std::time::Instant;

use heart009_tokenizer::{BpeConfig, BpeTokenizer};

const VOCAB_SIZE: usize = 512;
const MIN_PAIR_FREQUENCY: usize = 2;
const ITERATIONS: usize = 64;

fn reference_encode(tokenizer: &BpeTokenizer, text: &str) -> Vec<u32> {
    let model = tokenizer.to_bytes();
    let (chunks, remainder) = model[16..].as_chunks::<8>();
    assert!(remainder.is_empty());

    let mut ids: Vec<u32> = text
        .as_bytes()
        .iter()
        .map(|byte| u32::from(*byte))
        .collect();
    for (rank, chunk) in chunks.iter().enumerate() {
        let pair = (
            u32::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]),
            u32::from_le_bytes([chunk[4], chunk[5], chunk[6], chunk[7]]),
        );
        let merged_id = 256 + u32::try_from(rank).expect("bounded merge rank");
        let mut next = Vec::with_capacity(ids.len());
        let mut index = 0;
        while index < ids.len() {
            if index + 1 < ids.len() && (ids[index], ids[index + 1]) == pair {
                next.push(merged_id);
                index += 2;
            } else {
                next.push(ids[index]);
                index += 1;
            }
        }
        ids = next;
    }
    ids
}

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

    let alphabet = b"abcdefghijklmnopqrstuvwxyz0123456789";
    let mut state = 0x9e37_79b9_u64;
    let mut synthetic = String::with_capacity(8_192);
    for _ in 0..8_192 {
        state = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1);
        let index = usize::try_from(state % alphabet.len() as u64)?;
        synthetic.push(char::from(alphabet[index]));
    }

    let large_train_started = Instant::now();
    let large_tokenizer = BpeTokenizer::train(
        &[synthetic.as_str()],
        BpeConfig {
            max_vocab_size: 2_048,
            min_pair_frequency: 2,
        },
    )?;
    let large_train_elapsed = large_train_started.elapsed();
    let large_workload = synthetic.repeat(4);
    let large_input_bytes = large_workload.len();
    const LARGE_ITERATIONS: usize = 16;

    let large_encode_started = Instant::now();
    let mut large_ids = Vec::new();
    for _ in 0..LARGE_ITERATIONS {
        large_ids = large_tokenizer.encode(black_box(&large_workload))?;
        black_box(&large_ids);
    }
    let large_encode_elapsed = large_encode_started.elapsed();

    let large_decode_started = Instant::now();
    let mut large_text = String::new();
    for _ in 0..LARGE_ITERATIONS {
        large_text = large_tokenizer.decode(black_box(&large_ids))?;
        black_box(&large_text);
    }
    let large_decode_elapsed = large_decode_started.elapsed();
    if large_text != large_workload {
        return Err("large benchmark round-trip mismatch".into());
    }

    let large_total_bytes = large_input_bytes.saturating_mul(LARGE_ITERATIONS);
    let large_encode_mib_s =
        large_total_bytes as f64 / large_encode_elapsed.as_secs_f64() / (1024.0 * 1024.0);
    let large_decode_mib_s =
        large_total_bytes as f64 / large_decode_elapsed.as_secs_f64() / (1024.0 * 1024.0);

    println!("large_vocab_size={}", large_tokenizer.vocab_size());
    println!("large_input_bytes_per_iteration={large_input_bytes}");
    println!("large_encoded_tokens_per_iteration={}", large_ids.len());
    println!("large_iterations={LARGE_ITERATIONS}");
    println!(
        "large_train_ms={:.3}",
        large_train_elapsed.as_secs_f64() * 1_000.0
    );
    println!(
        "large_encode_ms_total={:.3}",
        large_encode_elapsed.as_secs_f64() * 1_000.0
    );
    println!(
        "large_decode_ms_total={:.3}",
        large_decode_elapsed.as_secs_f64() * 1_000.0
    );
    println!("large_encode_mib_per_second={large_encode_mib_s:.3}");
    println!("large_decode_mib_per_second={large_decode_mib_s:.3}");

    const REFERENCE_ITERATIONS: usize = 4;
    let reference_started = Instant::now();
    let mut reference_ids = Vec::new();
    for _ in 0..REFERENCE_ITERATIONS {
        reference_ids = reference_encode(&large_tokenizer, black_box(&large_workload));
        black_box(&reference_ids);
    }
    let reference_elapsed = reference_started.elapsed();
    if reference_ids != large_ids {
        return Err("priority encoder differs from rank-order reference".into());
    }
    let reference_bytes = large_input_bytes.saturating_mul(REFERENCE_ITERATIONS);
    let reference_mib_s =
        reference_bytes as f64 / reference_elapsed.as_secs_f64() / (1024.0 * 1024.0);
    println!("reference_iterations={REFERENCE_ITERATIONS}");
    println!(
        "reference_encode_ms_total={:.3}",
        reference_elapsed.as_secs_f64() * 1_000.0
    );
    println!("reference_encode_mib_per_second={reference_mib_s:.3}");
    println!(
        "priority_encoder_speedup={:.3}",
        reference_elapsed.as_secs_f64() * LARGE_ITERATIONS as f64
            / (large_encode_elapsed.as_secs_f64() * REFERENCE_ITERATIONS as f64)
    );

    // Training scaling diagnostic: hold the merge budget constant while growing
    // the deterministic corpus. Three samples reduce single-run timing noise.
    let scaling_corpus = synthetic.repeat(8);
    const SCALING_SIZES: [usize; 4] = [8 * 1024, 16 * 1024, 32 * 1024, 64 * 1024];
    const SCALING_REPEATS: usize = 3;
    const SCALING_VOCAB_SIZE: usize = 512;

    println!("training_scaling_repeats={SCALING_REPEATS}");
    println!("training_scaling_vocab_limit={SCALING_VOCAB_SIZE}");
    for corpus_bytes in SCALING_SIZES {
        let corpus_slice = &scaling_corpus[..corpus_bytes];
        let mut elapsed_total = std::time::Duration::ZERO;
        let mut trained_vocab_size = 0;
        for _ in 0..SCALING_REPEATS {
            let started = Instant::now();
            let scaled_tokenizer = BpeTokenizer::train(
                &[corpus_slice],
                BpeConfig {
                    max_vocab_size: SCALING_VOCAB_SIZE,
                    min_pair_frequency: 2,
                },
            )?;
            elapsed_total += started.elapsed();
            trained_vocab_size = scaled_tokenizer.vocab_size();
            black_box(&scaled_tokenizer);
        }
        println!(
            "training_scaling_corpus_bytes={corpus_bytes} vocab_size={trained_vocab_size} mean_train_ms={:.3}",
            elapsed_total.as_secs_f64() * 1_000.0 / SCALING_REPEATS as f64
        );
    }

    Ok(())
}
