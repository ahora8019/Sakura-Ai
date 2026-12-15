use heart011_transformer::corpus_io::{
    load_corpus_documents, load_reviewed_training_dataset, CorpusSourceManifest, CorpusSourceRecord,
};
use heart011_transformer::data::{
    audit_near_duplicate_documents, CorpusBuildConfig, NearDuplicateConfig,
    NearDuplicateResolution, NearDuplicateReview, NearDuplicateReviewDecision, TrainingSample,
};
use heart011_transformer::run_manifest::{
    decode_training_run_checkpoint, encode_training_run_checkpoint,
};
use heart011_transformer::{AdamConfig, DecoderConfig, DecoderModel, DecoderTrainer};
use sha2::{Digest, Sha256};
use std::path::PathBuf;

const SEED: u64 = 0x5341_4B55_5241;

struct TempCorpus(PathBuf);

impl TempCorpus {
    fn new() -> Result<Self, std::io::Error> {
        let path =
            std::env::temp_dir().join(format!("heart011-reviewed-fixture-{}", std::process::id()));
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
    let source_texts = [
        (
            "a-original",
            "Sakura assistant builds reliable systems with careful testing. فارسی English.",
        ),
        (
            "b-near-copy",
            "Sakura assistant builds reliable systems with careful reviews. فارسی English.",
        ),
        (
            "c-astronomy",
            "Astronomy telescopes observe distant galaxies beyond our solar system.",
        ),
        (
            "d-botany",
            "Botanical gardens preserve rare plants through careful seasonal research.",
        ),
        (
            "e-history",
            "Ancient pottery reveals trade routes and daily life across settlements.",
        ),
    ];
    let mut records = Vec::new();

    for (document_id, text) in source_texts {
        let relative_path = format!("{document_id}.txt");
        let bytes = text.as_bytes();
        std::fs::write(root.0.join(&relative_path), bytes)?;
        records.push(CorpusSourceRecord {
            document_id: document_id.to_owned(),
            relative_path,
            source_uri: format!("fixture://synthetic-reviewed/{document_id}"),
            license_reference: "synthetic-test-data".to_owned(),
            sha256: Sha256::digest(bytes).into(),
        });
    }

    Ok(CorpusSourceManifest {
        corpus_id: "heart011-reviewed-synthetic-fixture-v1".to_owned(),
        corpus_license: "synthetic-test-data".to_owned(),
        documents: records,
    })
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

fn hex_digest(bytes: &[u8; 32]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let checkpoint_path = std::env::args()
        .nth(1)
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("target/heart011-reviewed-fixture.skr"));

    let source_corpus = TempCorpus::new()?;
    let source_manifest = fixture_corpus(&source_corpus)?;
    let source_documents = load_corpus_documents(&source_corpus.0, &source_manifest)?;
    let review_config = NearDuplicateConfig {
        shingle_size: 3,
        threshold_ppm: 800_000,
    };
    let report = audit_near_duplicate_documents(&source_documents, review_config)?;
    if report.candidates.len() != 1 {
        return Err(format!(
            "expected one synthetic near-duplicate candidate, got {}",
            report.candidates.len()
        )
        .into());
    }

    let candidate = &report.candidates[0];
    if candidate.document_id_a != "a-original" || candidate.document_id_b != "b-near-copy" {
        return Err("synthetic near-duplicate candidate ordering changed".into());
    }
    let review = NearDuplicateReview {
        audit_sha256: report.audit_sha256,
        reviewer_id: "ci-synthetic-curator".to_owned(),
        record_id: "heart011-reviewed-smoke-v1".to_owned(),
        decisions: vec![NearDuplicateReviewDecision {
            document_id_a: candidate.document_id_a.clone(),
            document_id_b: candidate.document_id_b.clone(),
            resolution: NearDuplicateResolution::QuarantineDocument {
                document_id: "b-near-copy".to_owned(),
            },
            rationale: "Synthetic CI fixture: near-copy confirmed; retain the designated original."
                .to_owned(),
        }],
    };
    // Exercise the same strict serialized record format used by the reviewed loader.
    let review_bytes = review.to_bytes()?;
    let review = NearDuplicateReview::from_bytes(&review_bytes)?;

    let dataset = load_reviewed_training_dataset(
        &source_corpus.0,
        &source_manifest,
        CorpusBuildConfig {
            corpus_id: source_manifest.corpus_id.clone(),
            corpus_license: source_manifest.corpus_license.clone(),
            split_seed: SEED,
            context_length: 32,
        },
        review_config,
        &review,
    )?;

    let mut manifest = dataset.run_manifest(2, false, SEED ^ 0x0110_2026)?;
    let mut model = DecoderModel::new(SEED, DecoderConfig { context_length: 32 })?;
    let mut trainer = DecoderTrainer::new(&model, AdamConfig::default());
    let validation_before =
        held_out_loss(&trainer, &model, dataset.validation_samples(), "validation")?;

    let mut batcher = dataset.epoch_batcher(&manifest)?;
    let mut batches = 0usize;
    while let Some(batch) = batcher.next_batch()? {
        trainer.train_batch(&mut model, &batch)?;
        batches += 1;
        batcher.write_progress(&mut manifest, trainer.step())?;
    }
    batcher.advance_epoch()?;
    batcher.write_progress(&mut manifest, trainer.step())?;

    let validation_after =
        held_out_loss(&trainer, &model, dataset.validation_samples(), "validation")?;
    let test_after = held_out_loss(&trainer, &model, dataset.test_samples(), "test")?;
    let checkpoint = encode_training_run_checkpoint(&model, &trainer, &manifest)?;
    let (_, restored_trainer, restored_manifest) = decode_training_run_checkpoint(&checkpoint)?;
    if restored_trainer.step() != trainer.step()
        || restored_manifest != manifest
        || restored_manifest.curation_review_sha256 != review.sha256()?
    {
        return Err("reviewed checkpoint did not preserve the training/curation identity".into());
    }

    if let Some(parent) = checkpoint_path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(&checkpoint_path, &checkpoint)?;

    println!("run=heart011-reviewed-synthetic-smoke-v1");
    println!("corpus_id={}", manifest.corpus_id);
    println!(
        "source_manifest_sha256={}",
        hex_digest(&manifest.source_manifest_sha256)
    );
    println!(
        "curation_review_sha256={}",
        hex_digest(&manifest.curation_review_sha256)
    );
    println!("audit_sha256={}", hex_digest(&report.audit_sha256));
    println!("reviewed_candidates={}", report.candidates.len());
    println!("quarantined_document=b-near-copy");
    println!("train_samples={}", dataset.train_samples().len());
    println!("validation_samples={}", dataset.validation_samples().len());
    println!("test_samples={}", dataset.test_samples().len());
    println!("batches={batches}");
    println!("optimizer_steps={}", trainer.step());
    println!("validation_before_nats_per_byte={validation_before:.8}");
    println!("validation_after_nats_per_byte={validation_after:.8}");
    println!("test_after_nats_per_byte={test_after:.8}");
    println!("checkpoint_path={}", checkpoint_path.display());
    println!("checkpoint_bytes={}", checkpoint.len());
    println!("checkpoint_resume=verified");

    Ok(())
}
