use crate::config::{ExperimentConfig, VALIDATION_EPOCHS};
use crate::manifest::{encode_sha256, read_source_manifest, CorpusMetadata, SplitManifest};
use crate::{select_smoothing, BaselineKind, BigramBaseline, RandomBaseline, UnigramBaseline};
use sakura_data::corpus_io::load_training_dataset;
use sakura_data::data::{CorpusBuildConfig, TrainingDataset, TrainingSample};
use sakura_data::run_manifest::{
    decode_training_run_checkpoint, encode_training_run_checkpoint, TrainingRunManifest,
};
use sakura_transformer::{DecoderConfig, DecoderModel, DecoderTrainer};
use serde::Serialize;
use std::fs;
use std::path::Path;

type HarnessResult<T> = Result<T, Box<dyn std::error::Error + Send + Sync>>;

#[derive(Debug, Clone, Copy, Serialize)]
struct MetricRecord {
    target_bytes: usize,
    loss_nats_per_byte: f64,
    bits_per_byte: f64,
    perplexity: f64,
}

impl From<crate::BaselineMetrics> for MetricRecord {
    fn from(metrics: crate::BaselineMetrics) -> Self {
        Self {
            target_bytes: metrics.target_bytes,
            loss_nats_per_byte: metrics.loss_nats_per_byte,
            bits_per_byte: metrics.bits_per_byte,
            perplexity: metrics.perplexity,
        }
    }
}

#[derive(Debug, Serialize)]
struct BaselineRecord {
    name: String,
    smoothing_alpha: Option<f64>,
    train: MetricRecord,
    validation: MetricRecord,
    test: MetricRecord,
}

#[derive(Debug, Serialize)]
struct BaselineResults {
    selection_metric: String,
    best_validation_baseline_name: String,
    models: Vec<BaselineRecord>,
}

#[derive(Debug, Serialize)]
struct EpochRecord {
    epoch: u32,
    validation_loss_nats_per_byte: f64,
    validation_perplexity: f64,
}

#[derive(Debug, Serialize)]
struct TrainingHistory {
    evaluation_split: String,
    epochs: Vec<EpochRecord>,
}

#[derive(Debug, Serialize)]
struct FinalResults {
    checkpoint_selection_split: String,
    best_checkpoint_epoch: u32,
    best_validation_perplexity: f64,
    best_baseline_validation_perplexity: f64,
    transformer_test_perplexity: f64,
    best_baseline_name: String,
    best_baseline_test_perplexity: f64,
    accepted: bool,
}

pub fn run_training(
    corpus_root: impl AsRef<Path>,
    source_manifest_path: impl AsRef<Path>,
    output_dir: impl AsRef<Path>,
) -> HarnessResult<()> {
    let config = ExperimentConfig::default();
    let source_manifest = read_source_manifest(source_manifest_path)?;
    let dataset = load_training_dataset(
        corpus_root,
        &source_manifest,
        CorpusBuildConfig {
            corpus_id: source_manifest.corpus_id.clone(),
            corpus_license: source_manifest.corpus_license.clone(),
            split_seed: config.split_seed,
            context_length: config.context_length,
        },
    )?;

    let output_dir = output_dir.as_ref();
    fs::create_dir_all(output_dir)?;

    let source_manifest_sha256 = encode_sha256(&dataset.source_manifest_sha256());
    let corpus_metadata = CorpusMetadata {
        corpus_id: source_manifest.corpus_id.clone(),
        corpus_license: source_manifest.corpus_license.clone(),
        document_count: source_manifest.documents.len(),
        source_manifest_sha256,
        corpus_sha256: encode_sha256(&dataset.corpus_sha256()),
        train_sample_count: dataset.train_samples().len(),
        validation_sample_count: dataset.validation_samples().len(),
        test_sample_count: dataset.test_samples().len(),
    };
    let split_manifest = split_manifest(&dataset, &config);

    let baseline_results = evaluate_baselines(&dataset)?;
    let best_baseline = baseline_results
        .models
        .iter()
        .min_by(|left, right| {
            left.validation
                .perplexity
                .total_cmp(&right.validation.perplexity)
                .then_with(|| left.name.cmp(&right.name))
        })
        .ok_or("no baseline evaluation available")?;

    let mut model = DecoderModel::new(
        config.seed,
        DecoderConfig {
            context_length: config.context_length,
        },
    )?;
    let mut trainer = DecoderTrainer::new(&model, config.adam_config());
    let mut run_manifest = dataset.run_manifest(config.batch_size, false, config.seed ^ 0xA5A5)?;
    let mut batcher = dataset.epoch_batcher(&run_manifest)?;

    let mut history = TrainingHistory {
        evaluation_split: "validation".to_owned(),
        epochs: Vec::with_capacity(VALIDATION_EPOCHS.len()),
    };
    let mut best_validation_perplexity = f64::INFINITY;
    let mut best_checkpoint_epoch = 0_u32;
    let mut best_checkpoint = Vec::new();

    record_validation(
        0,
        &model,
        &trainer,
        dataset.validation_samples(),
        &run_manifest,
        &mut history,
        &mut best_validation_perplexity,
        &mut best_checkpoint_epoch,
        &mut best_checkpoint,
    )?;

    for epoch in 1..=config.epochs {
        while let Some(batch) = batcher.next_batch()? {
            trainer.train_batch(&mut model, &batch)?;
            batcher.write_progress(&mut run_manifest, trainer.step())?;
        }

        if epoch < config.epochs {
            batcher.advance_epoch()?;
            batcher.write_progress(&mut run_manifest, trainer.step())?;
        }

        if VALIDATION_EPOCHS.contains(&epoch) {
            record_validation(
                epoch,
                &model,
                &trainer,
                dataset.validation_samples(),
                &run_manifest,
                &mut history,
                &mut best_validation_perplexity,
                &mut best_checkpoint_epoch,
                &mut best_checkpoint,
            )?;
        }
    }

    let (best_model, best_trainer, _best_manifest) =
        decode_training_run_checkpoint(&best_checkpoint)?;
    let transformer_test =
        evaluate_transformer(&best_model, &best_trainer, dataset.test_samples())?;
    let best_baseline_test_perplexity = best_baseline.test.perplexity;
    let final_results = FinalResults {
        checkpoint_selection_split: "validation".to_owned(),
        best_checkpoint_epoch,
        best_validation_perplexity,
        best_baseline_validation_perplexity: best_baseline.validation.perplexity,
        transformer_test_perplexity: transformer_test.perplexity,
        best_baseline_name: best_baseline.name.clone(),
        best_baseline_test_perplexity,
        // Acceptance is decided on Validation; Test is report-only and never selects a model.
        accepted: best_validation_perplexity < best_baseline.validation.perplexity,
    };

    fs::write(output_dir.join("training-checkpoint.bin"), &best_checkpoint)?;
    write_json(output_dir, "config.json", &config)?;
    write_json(output_dir, "corpus-metadata.json", &corpus_metadata)?;
    write_json(output_dir, "split-manifest.json", &split_manifest)?;
    write_json(output_dir, "baseline-results.json", &baseline_results)?;
    write_json(output_dir, "training-history.json", &history)?;
    write_json(output_dir, "final-results.json", &final_results)?;
    Ok(())
}

fn split_manifest(dataset: &TrainingDataset, config: &ExperimentConfig) -> SplitManifest {
    SplitManifest {
        split_seed: config.split_seed,
        context_length: config.context_length,
        train_sample_count: dataset.train_samples().len(),
        validation_sample_count: dataset.validation_samples().len(),
        test_sample_count: dataset.test_samples().len(),
        train_sha256: encode_sha256(&dataset.train_split_sha256()),
        validation_sha256: encode_sha256(&dataset.validation_split_sha256()),
        test_sha256: encode_sha256(&dataset.test_split_sha256()),
    }
}

fn evaluate_baselines(dataset: &TrainingDataset) -> HarnessResult<BaselineResults> {
    let train = dataset.train_samples();
    let validation = dataset.validation_samples();
    let test = dataset.test_samples();
    let random = RandomBaseline;
    let random_record = BaselineRecord {
        name: "random".to_owned(),
        smoothing_alpha: None,
        train: random.evaluate(train)?.into(),
        validation: random.evaluate(validation)?.into(),
        test: random.evaluate(test)?.into(),
    };

    let smoothing_candidates = [0.01, 0.1, 1.0, 10.0];
    let unigram_selection = select_smoothing(
        train,
        validation,
        BaselineKind::Unigram,
        &smoothing_candidates,
    )?;
    let unigram = UnigramBaseline::fit(train, unigram_selection.alpha)?;
    let unigram_record = BaselineRecord {
        name: "unigram".to_owned(),
        smoothing_alpha: Some(unigram_selection.alpha),
        train: unigram.evaluate(train)?.into(),
        validation: unigram.evaluate(validation)?.into(),
        test: unigram.evaluate(test)?.into(),
    };

    let bigram_selection = select_smoothing(
        train,
        validation,
        BaselineKind::Bigram,
        &smoothing_candidates,
    )?;
    let bigram = BigramBaseline::fit(train, bigram_selection.alpha)?;
    let bigram_record = BaselineRecord {
        name: "bigram".to_owned(),
        smoothing_alpha: Some(bigram_selection.alpha),
        train: bigram.evaluate(train)?.into(),
        validation: bigram.evaluate(validation)?.into(),
        test: bigram.evaluate(test)?.into(),
    };

    let mut models = vec![random_record, unigram_record, bigram_record];
    let best = models
        .iter()
        .min_by(|left, right| {
            left.validation
                .perplexity
                .total_cmp(&right.validation.perplexity)
                .then_with(|| left.name.cmp(&right.name))
        })
        .ok_or("no baseline evaluation available")?;
    Ok(BaselineResults {
        selection_metric: "validation_perplexity".to_owned(),
        best_validation_baseline_name: best.name.clone(),
        models: std::mem::take(&mut models),
    })
}

#[allow(clippy::too_many_arguments)]
fn record_validation(
    epoch: u32,
    model: &DecoderModel,
    trainer: &DecoderTrainer,
    validation: &[TrainingSample],
    run_manifest: &TrainingRunManifest,
    history: &mut TrainingHistory,
    best_perplexity: &mut f64,
    best_epoch: &mut u32,
    best_checkpoint: &mut Vec<u8>,
) -> HarnessResult<()> {
    let metrics = evaluate_transformer(model, trainer, validation)?;
    history.epochs.push(EpochRecord {
        epoch,
        validation_loss_nats_per_byte: metrics.loss_nats_per_byte,
        validation_perplexity: metrics.perplexity,
    });
    if metrics.perplexity < *best_perplexity {
        *best_perplexity = metrics.perplexity;
        *best_epoch = epoch;
        *best_checkpoint = encode_training_run_checkpoint(model, trainer, run_manifest)?;
    }
    Ok(())
}

#[derive(Debug, Clone, Copy)]
struct TransformerMetrics {
    loss_nats_per_byte: f64,
    perplexity: f64,
}

fn evaluate_transformer(
    model: &DecoderModel,
    trainer: &DecoderTrainer,
    samples: &[TrainingSample],
) -> HarnessResult<TransformerMetrics> {
    let mut weighted_loss = 0.0;
    let mut target_bytes = 0_usize;
    for sample in samples {
        let targets = sample.tokens.len().saturating_sub(1);
        let loss = trainer.loss(model, &sample.tokens)?;
        weighted_loss += loss * targets as f64;
        target_bytes += targets;
    }
    if target_bytes == 0 {
        return Err("evaluation split contains no next-byte targets".into());
    }
    let loss_nats_per_byte = weighted_loss / target_bytes as f64;
    Ok(TransformerMetrics {
        loss_nats_per_byte,
        perplexity: loss_nats_per_byte.exp(),
    })
}

fn write_json<T: Serialize>(directory: &Path, name: &str, value: &T) -> HarnessResult<()> {
    let bytes = serde_json::to_vec_pretty(value)?;
    fs::write(directory.join(name), bytes)?;
    Ok(())
}
