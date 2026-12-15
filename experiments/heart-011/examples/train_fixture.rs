use heart011_transformer::corpus_io::{
    load_training_dataset, CorpusSourceManifest, CorpusSourceRecord,
};
use heart011_transformer::data::{CorpusBuildConfig, TrainingSample};
use heart011_transformer::run_manifest::encode_training_run_checkpoint;
use heart011_transformer::{AdamConfig, DecoderConfig, DecoderModel, DecoderTrainer};
use sha2::Digest;
use std::path::PathBuf;

const SEED: u64 = 0x5341_4B55_5241;

struct TempCorpus(PathBuf);

impl TempCorpus {
    fn new() -> Result<Self, std::io::Error> {
        let path = std::env::temp_dir().join(format!("heart011-fixture-{}", std::process::id()));
        std::fs::create_dir_all(&path)?;
        Ok(Self(path))
    }
}

impl Drop for TempCorpus {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn fixture_corpus(root: &TempCorpus) -> Result<CorpusSourceManifest, Box<dyn std::error::Error>> {
    let mut records = Vec::new();

    for index in 0..12 {
        let document_id = format!("fixture-{index:02}");
        let relative_path = format!("{document_id}.txt");
        let text =
            format!("Sakura byte-model fixture {index}. فارسی و English training sample {index}. ")
                .repeat(4);
        let bytes = text.as_bytes();
        std::fs::write(root.0.join(&relative_path), bytes)?;

        records.push(CorpusSourceRecord {
            document_id: document_id.clone(),
            relative_path,
            source_uri: format!("fixture://synthetic/{document_id}"),
            license_reference: "synthetic-test-data".to_owned(),
            sha256: sha2::Sha256::digest(bytes).into(),
        });
    }

    let source_manifest = CorpusSourceManifest {
        corpus_id: "heart011-synthetic-fixture-v1".to_owned(),
        corpus_license: "synthetic-test-data".to_owned(),
        documents: records,
    };

    Ok(source_manifest)
}

fn held_out_loss(
    trainer: &DecoderTrainer,
    model: &DecoderModel,
    samples: &[TrainingSample],
    split_name: &str,
) -> Result<f64, Box<dyn std::error::Error>> {
    let mut weighted_loss = 0.0;
    let mut target_count = 0usize;

    for sample in samples {
        let targets = sample.tokens.len() - 1;
        weighted_loss += trainer.loss(model, &sample.tokens)? * targets as f64;
        target_count += targets;
    }

    if target_count == 0 {
        return Err(format!("{split_name} split contains no next-byte targets").into());
    }
    Ok(weighted_loss / target_count as f64)
}

fn held_out_target_count(samples: &[TrainingSample]) -> usize {
    samples.iter().map(|sample| sample.tokens.len() - 1).sum()
}

fn print_loss_metrics(split: &str, loss: f64, target_bytes: usize) {
    // DecoderTrainer reports mean natural-log cross-entropy over predicted bytes.
    // These are byte-level metrics, not word/token metrics.
    let bits_per_byte = loss / std::f64::consts::LN_2;
    let perplexity = loss.exp();
    println!("{split}_target_bytes={target_bytes}");
    println!("{split}_loss_nats_per_byte={loss:.8}");
    println!("{split}_bits_per_byte={bits_per_byte:.8}");
    println!("{split}_byte_perplexity={perplexity:.8}");
}

fn hex_digest(bytes: &[u8; 32]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let checkpoint_path = std::env::args()
        .nth(1)
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("target/heart011-fixture.skr"));

    let source_corpus = TempCorpus::new()?;
    let source_manifest = fixture_corpus(&source_corpus)?;
    let dataset = load_training_dataset(
        &source_corpus.0,
        &source_manifest,
        CorpusBuildConfig {
            corpus_id: "heart011-synthetic-fixture-v1".to_owned(),
            corpus_license: "synthetic-test-data".to_owned(),
            split_seed: SEED,
            context_length: 32,
        },
    )?;

    let mut manifest = dataset.run_manifest(4, false, SEED ^ 0x0110_2026)?;
    let mut model = DecoderModel::new(SEED, DecoderConfig { context_length: 32 })?;
    let mut trainer = DecoderTrainer::new(&model, AdamConfig::default());

    let validation_before =
        held_out_loss(&trainer, &model, dataset.validation_samples(), "validation")?;
    let mut batcher = dataset.epoch_batcher(&manifest)?;
    let mut batches = 0usize;
    let mut last_training_loss = 0.0;

    while let Some(batch) = batcher.next_batch()? {
        last_training_loss = trainer.train_batch(&mut model, &batch)?;
        batches += 1;
        batcher.write_progress(&mut manifest, trainer.step())?;
    }

    batcher.advance_epoch()?;
    batcher.write_progress(&mut manifest, trainer.step())?;
    let validation_after =
        held_out_loss(&trainer, &model, dataset.validation_samples(), "validation")?;
    let test_after = held_out_loss(&trainer, &model, dataset.test_samples(), "test")?;

    let checkpoint = encode_training_run_checkpoint(&model, &trainer, &manifest)?;
    if let Some(parent) = checkpoint_path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(&checkpoint_path, &checkpoint)?;

    println!("run=heart011-synthetic-smoke-v1");
    println!("corpus_id={}", manifest.corpus_id);
    println!("corpus_sha256={}", hex_digest(&manifest.corpus_sha256));
    println!(
        "source_manifest_sha256={}",
        hex_digest(&manifest.source_manifest_sha256)
    );
    println!("train_samples={}", dataset.train_samples().len());
    println!("validation_samples={}", dataset.validation_samples().len());
    println!("test_samples={}", dataset.test_samples().len());
    println!("batches={batches}");
    println!("optimizer_steps={}", trainer.step());
    println!("last_training_loss={last_training_loss:.6}");
    print_loss_metrics(
        "validation_before",
        validation_before,
        held_out_target_count(dataset.validation_samples()),
    );
    print_loss_metrics(
        "validation_after",
        validation_after,
        held_out_target_count(dataset.validation_samples()),
    );
    print_loss_metrics(
        "test_after",
        test_after,
        held_out_target_count(dataset.test_samples()),
    );
    println!("checkpoint_path={}", checkpoint_path.display());
    println!("checkpoint_bytes={}", checkpoint.len());

    Ok(())
}
