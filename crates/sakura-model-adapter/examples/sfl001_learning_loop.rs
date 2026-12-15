use heart011_transformer::sfl001::{
    evaluate_model, load_embedded_dataset, unigram_baseline, ByteMetrics,
    ValidationCheckpointSelector,
};
use heart011_transformer::{AdamConfig, DecoderConfig, DecoderModel, DecoderTrainer};
use sakura_core::GenerationRunner;
use sakura_model_adapter::Heart011ModelAdapter;
use sakura_tokenizer_adapter::Heart009TokenizerAdapter;
use std::error::Error;
use std::fs;
use std::hint::black_box;
use std::path::PathBuf;
use std::time::Instant;

const SEED: u64 = 0x5346_4C30_3031_2026;
const MAX_EPOCHS: usize = 60;
const EARLY_STOPPING_PATIENCE: usize = 8;
const LEARNING_RATE: f64 = 1e-3;

fn main() -> Result<(), Box<dyn Error>> {
    let started = Instant::now();
    let dataset = load_embedded_dataset()?;
    let model_config = DecoderConfig { context_length: 64 };
    let mut model = DecoderModel::new(SEED, model_config).map_err(as_io_error)?;
    let mut trainer = DecoderTrainer::new(
        &model,
        AdamConfig {
            learning_rate: LEARNING_RATE,
            beta1: 0.9,
            beta2: 0.999,
            epsilon: 1e-8,
            weight_decay: 0.0,
        },
    );

    let initial_train = evaluate_model(&model, dataset.training_records()).map_err(as_io_error)?;
    let initial_validation =
        evaluate_model(&model, dataset.validation_records()).map_err(as_io_error)?;
    let validation_baseline =
        unigram_baseline(dataset.training_records(), dataset.validation_records())
            .map_err(as_io_error)?;

    // Validation selects the checkpoint; the test split is not read until selection is complete.
    let mut best_model = model.clone();
    let mut best_validation = initial_validation;
    let mut selector =
        ValidationCheckpointSelector::new(initial_validation.mean_loss, EARLY_STOPPING_PATIENCE)
            .map_err(as_io_error)?;
    let mut epochs_completed = 0usize;

    let training_started = Instant::now();
    let mut history = String::from(
        "epoch,train_loss,validation_loss,validation_accuracy,best_epoch,patience_remaining\n",
    );

    for epoch in 1..=MAX_EPOCHS {
        epochs_completed = epoch;
        for record in dataset.training_records() {
            let tokens: Vec<u16> = record
                .text
                .as_bytes()
                .iter()
                .map(|byte| u16::from(*byte))
                .collect();
            trainer
                .train_step(&mut model, &tokens)
                .map_err(as_io_error)?;
        }

        let train_metrics =
            evaluate_model(&model, dataset.training_records()).map_err(as_io_error)?;
        let validation_metrics =
            evaluate_model(&model, dataset.validation_records()).map_err(as_io_error)?;

        let improved = selector
            .observe(epoch, validation_metrics.mean_loss)
            .map_err(as_io_error)?;
        if improved {
            best_validation = validation_metrics;
            best_model = model.clone();
        }

        history.push_str(&format!(
            "{epoch},{:.8},{:.8},{:.8},{},{}\n",
            train_metrics.mean_loss,
            validation_metrics.mean_loss,
            validation_metrics.accuracy,
            selector.best_epoch(),
            selector.patience_remaining()
        ));

        if selector.should_stop() {
            break;
        }
    }

    let training_elapsed = training_started.elapsed();
    model = best_model;
    let best_epoch = selector.best_epoch();

    let selected_train = evaluate_model(&model, dataset.training_records()).map_err(as_io_error)?;
    let selected_validation =
        evaluate_model(&model, dataset.validation_records()).map_err(as_io_error)?;

    // One-time held-out evaluation after checkpoint selection. No test metric influences training.
    let held_out_test = evaluate_model(&model, dataset.test_records()).map_err(as_io_error)?;
    let test_baseline = unigram_baseline(dataset.training_records(), dataset.test_records())
        .map_err(as_io_error)?;

    let output_dir = std::env::var_os("SFL001_OUTPUT_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("target/sfl001-run"));
    fs::create_dir_all(&output_dir)?;

    let checkpoint = model.to_checkpoint_bytes().map_err(as_io_error)?;
    let checkpoint_path = output_dir.join("checkpoint.skh011");
    fs::write(&checkpoint_path, &checkpoint)?;
    let checkpoint_from_disk = fs::read(&checkpoint_path)?;
    let restored_model =
        DecoderModel::from_checkpoint_bytes(&checkpoint_from_disk).map_err(as_io_error)?;

    let probe: Vec<u16> = b"Sakura first learning loop"
        .iter()
        .map(|byte| u16::from(*byte))
        .collect();
    let before_reload_logits = model.forward(&probe).map_err(as_io_error)?;
    let after_reload_logits = restored_model.forward(&probe).map_err(as_io_error)?;
    let checkpoint_round_trip_exact = before_reload_logits == after_reload_logits;

    let inference_started = Instant::now();
    let mut inference_checksum = 0.0;
    for _ in 0..256 {
        let logits = restored_model.forward(&probe).map_err(as_io_error)?;
        inference_checksum += logits[0][0];
        black_box(logits);
    }
    let inference_elapsed = inference_started.elapsed();

    // The prompt is a prefix of a training record. This remains a one-byte pipeline diagnostic.
    let adapter =
        Heart011ModelAdapter::from_checkpoint_bytes(&checkpoint_from_disk).map_err(as_io_error)?;
    let tokenizer = Heart009TokenizerAdapter::byte_only(4096, 64, 4096)?.into_runner()?;
    let generator = GenerationRunner::new(adapter, tokenizer)?;
    let generation = generator.generate_greedy("Small models can learn repeated patterns", 1)?;

    let total_elapsed = started.elapsed();
    let validation_improved = selected_validation.mean_loss < initial_validation.mean_loss;
    let gate_passed =
        validation_improved && checkpoint_round_trip_exact && !generation.text.is_empty();

    let report = render_report(
        dataset.training_records().len(),
        dataset.validation_records().len(),
        dataset.test_records().len(),
        initial_train,
        initial_validation,
        validation_baseline,
        selected_train,
        selected_validation,
        held_out_test,
        test_baseline,
        trainer.step(),
        epochs_completed,
        best_epoch,
        training_elapsed.as_secs_f64(),
        inference_elapsed.as_secs_f64(),
        total_elapsed.as_secs_f64(),
        checkpoint.len(),
        checkpoint_round_trip_exact,
        &generation.text,
        &generation.generated_token_ids,
        validation_improved,
        gate_passed,
        inference_checksum,
    );

    fs::write(output_dir.join("metrics.md"), report)?;
    fs::write(output_dir.join("training_history.csv"), history)?;

    println!(
        "sfl001_status={}",
        if gate_passed { "PASS" } else { "FAIL" }
    );
    println!("sfl001_training_steps={}", trainer.step());
    println!("sfl001_epochs_completed={epochs_completed}");
    println!("sfl001_best_epoch={best_epoch}");
    println!(
        "sfl001_validation_loss_initial={:.8}",
        initial_validation.mean_loss
    );
    println!(
        "sfl001_validation_loss_selected={:.8}",
        selected_validation.mean_loss
    );
    println!(
        "sfl001_validation_unigram_loss={:.8}",
        validation_baseline.mean_loss
    );
    println!("sfl001_test_loss_model={:.8}", held_out_test.mean_loss);
    println!("sfl001_test_loss_unigram={:.8}", test_baseline.mean_loss);
    println!("sfl001_checkpoint_bytes={}", checkpoint.len());
    println!("sfl001_checkpoint_round_trip_exact={checkpoint_round_trip_exact}");
    println!("sfl001_generation={:?}", generation.text);
    println!("sfl001_report={}", output_dir.join("metrics.md").display());

    if !gate_passed {
        return Err("SFL-001 acceptance gate failed; inspect metrics.md".into());
    }
    Ok(())
}

#[allow(clippy::too_many_arguments)]
fn render_report(
    training_records: usize,
    validation_records: usize,
    test_records: usize,
    initial_train: ByteMetrics,
    initial_validation: ByteMetrics,
    validation_baseline: ByteMetrics,
    selected_train: ByteMetrics,
    selected_validation: ByteMetrics,
    held_out_test: ByteMetrics,
    test_baseline: ByteMetrics,
    optimizer_steps: u64,
    epochs_completed: usize,
    best_epoch: usize,
    training_seconds: f64,
    inference_seconds: f64,
    total_seconds: f64,
    checkpoint_bytes: usize,
    checkpoint_round_trip_exact: bool,
    generated_text: &str,
    generated_ids: &[u32],
    validation_improved: bool,
    gate_passed: bool,
    inference_checksum: f64,
) -> String {
    let revision = std::env::var("SFL001_CODE_REV").unwrap_or_else(|_| "not-provided".into());
    let data_sha = std::env::var("SFL001_DATASET_SHA256").unwrap_or_else(|_| "not-provided".into());
    let cpu_count = std::thread::available_parallelism()
        .map(|count| count.get().to_string())
        .unwrap_or_else(|_| "unknown".into());

    format!(
        "# Sakura First Learning Loop — SFL-001\n\n| Field | Value |\n|---|---|\n| Gate | {} |\n| Code revision | {} |\n| Dataset SHA-256 | {} |\n| Dataset provenance | Original synthetic bilingual micro-corpus; no external or private text |\n| Split | {} training / {} validation / {} untouched test records; whole-record split; exact duplicates rejected |\n| Model | HEART-011 decoder-only Transformer; 70,080 parameters at context 64 |\n| Tokenizer | HEART-009 deterministic byte-only artifact; vocabulary 256 |\n| Seed | {} |\n| Context | {} bytes |\n| Maximum epochs | {} |\n| Early stopping | validation-loss checkpoint selection; patience {} |\n| Best epoch | {} of {} completed |\n| Optimizer | AdamW; learning rate {}; beta1 0.9; beta2 0.999; epsilon 1e-8; weight decay 0 |\n| Training updates | {} |\n| Host | {} / {}; available logical CPUs: {} |\n| Training elapsed | {:.3} s |\n| 256-forward inference elapsed | {:.3} s |\n| Total elapsed | {:.3} s |\n| Checkpoint bytes | {} |\n| Checkpoint round-trip logits exact | {} |\n\n## Validation metrics (used for checkpoint selection)\n\n| Metric | Initial model | Train-only unigram | Selected model |\n|---|---:|---:|---:|\n| Mean next-byte cross entropy (nats) | {:.6} | {:.6} | {:.6} |\n| Top-1 byte accuracy | {:.4}% | {:.4}% | {:.4}% |\n| Predicted validation bytes | {} | {} | {} |\n\n## Final training metrics\n\n| Metric | Initial | Selected checkpoint |\n|---|---:|---:|\n| Mean next-byte cross entropy (nats) | {:.6} | {:.6} |\n| Top-1 byte accuracy | {:.4}% | {:.4}% |\n\n## Untouched held-out test (evaluated once after selection)\n\n| Metric | Train-only unigram baseline | Selected model |\n|---|---:|---:|\n| Mean next-byte cross entropy (nats) | {:.6} | {:.6} |\n| Top-1 byte accuracy | {:.4}% | {:.4}% |\n| Predicted test bytes | {} | {} |\n\n## End-to-end generation\n\n- Prompt: Small models can learn repeated patterns\n- Generated UTF-8 text: {}\n- Generated byte IDs: {:?}\n- Path: HEART-009 byte tokenizer → Sakura Core GenerationRunner → HEART-011 adapter loaded from the on-disk selected checkpoint.\n- Inference checksum: {:.9}\n\n## Acceptance\n\n- Selected validation loss improved over the untrained initial model: **{}**\n- Checkpoint re-load preserves fixed-input logits exactly: **{}**\n- Real tokenizer-to-model generation returned decodable output: **{}**\n- Test split was not used for training or checkpoint selection: **true**\n- SFL-001 gate: **{}**\n\n## Limitations\n\n- The corpus is deliberately tiny and synthetic; its small held-out test split is only a pipeline sanity check, not a representative language benchmark.\n- Validation is used for early stopping/checkpoint selection; the separate test split is read only after selection.\n- The unigram model is a byte-frequency baseline with Laplace alpha=1, estimated only from training target bytes.\n- The generated sample is a one-byte diagnostic, not a conversational response.\n- Checkpoints contain model weights only. AdamW moments and trainer step are not serialized; exact training continuation is not claimed.\n- Hosted timings and hardware do not represent mobile-device performance.\n",
        if gate_passed { "PASS" } else { "FAIL" },
        revision,
        data_sha,
        training_records,
        validation_records,
        test_records,
        SEED,
        64,
        MAX_EPOCHS,
        EARLY_STOPPING_PATIENCE,
        best_epoch,
        epochs_completed,
        LEARNING_RATE,
        optimizer_steps,
        std::env::consts::OS,
        std::env::consts::ARCH,
        cpu_count,
        training_seconds,
        inference_seconds,
        total_seconds,
        checkpoint_bytes,
        checkpoint_round_trip_exact,
        initial_validation.mean_loss,
        validation_baseline.mean_loss,
        selected_validation.mean_loss,
        initial_validation.accuracy * 100.0,
        validation_baseline.accuracy * 100.0,
        selected_validation.accuracy * 100.0,
        initial_validation.token_count,
        validation_baseline.token_count,
        selected_validation.token_count,
        initial_train.mean_loss,
        selected_train.mean_loss,
        initial_train.accuracy * 100.0,
        selected_train.accuracy * 100.0,
        test_baseline.mean_loss,
        held_out_test.mean_loss,
        test_baseline.accuracy * 100.0,
        held_out_test.accuracy * 100.0,
        test_baseline.token_count,
        held_out_test.token_count,
        generated_text,
        generated_ids,
        inference_checksum,
        validation_improved,
        checkpoint_round_trip_exact,
        !generated_text.is_empty(),
        if gate_passed { "PASS" } else { "FAIL" },
    )
}

fn as_io_error(error: impl std::fmt::Debug) -> std::io::Error {
    std::io::Error::other(format!("{error:?}"))
}
