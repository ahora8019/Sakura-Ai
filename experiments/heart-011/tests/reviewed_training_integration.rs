use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

use heart011_transformer::corpus_io::{
    load_corpus_documents, load_reviewed_training_dataset, CorpusSourceManifest,
    CorpusSourceRecord,
};
use heart011_transformer::data::{
    audit_near_duplicate_documents, CorpusBuildConfig, NearDuplicateConfig,
    NearDuplicateResolution, NearDuplicateReview, NearDuplicateReviewDecision,
};
use heart011_transformer::run_manifest::{
    decode_training_run_checkpoint, encode_training_run_checkpoint,
};
use heart011_transformer::{AdamConfig, DecoderConfig, DecoderModel, DecoderTrainer};
use sha2::{Digest, Sha256};

static NEXT_DIR: AtomicU64 = AtomicU64::new(0);

struct TempCorpus(PathBuf);

impl TempCorpus {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!(
            "heart011-reviewed-training-{}-{}",
            std::process::id(),
            NEXT_DIR.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(&path).unwrap();
        Self(path)
    }

    fn write(&self, relative_path: &str, bytes: &[u8]) {
        fs::write(self.0.join(relative_path), bytes).unwrap();
    }
}

impl Drop for TempCorpus {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn reviewed_source_fixture(root: &TempCorpus) -> CorpusSourceManifest {
    let source_texts = [
        (
            "a-original",
            "a careful assistant builds reliable software systems",
        ),
        (
            "b-copy",
            "a careful assistant builds reliable software tools",
        ),
        (
            "c-stars",
            "astronomy telescopes galaxies stars and distant nebulae",
        ),
        (
            "d-plants",
            "botanical gardens preserve rare plants and old trees",
        ),
        (
            "e-history",
            "ancient pottery reveals trade routes and daily life",
        ),
    ];
    let mut records = Vec::new();

    for (document_id, text) in source_texts {
        let relative_path = format!("{document_id}.txt");
        let bytes = text.as_bytes();
        root.write(&relative_path, bytes);
        records.push(CorpusSourceRecord {
            document_id: document_id.to_owned(),
            relative_path,
            source_uri: format!("fixture://reviewed/{document_id}"),
            license_reference: "synthetic-test-data".to_owned(),
            sha256: Sha256::digest(bytes).into(),
        });
    }

    CorpusSourceManifest {
        corpus_id: "heart011-reviewed-synthetic-v1".to_owned(),
        corpus_license: "synthetic-test-data".to_owned(),
        documents: records,
    }
}

#[test]
fn reviewed_file_corpus_trains_and_resumes_with_source_and_review_bindings() {
    let root = TempCorpus::new();
    let source_manifest = reviewed_source_fixture(&root);
    let source_digest = source_manifest.sha256().unwrap();
    let documents = load_corpus_documents(&root.0, &source_manifest).unwrap();
    let review_config = NearDuplicateConfig {
        shingle_size: 3,
        threshold_ppm: 800_000,
    };
    let report = audit_near_duplicate_documents(&documents, review_config).unwrap();

    assert_eq!(report.candidates.len(), 1);
    let pair = &report.candidates[0];
    assert_eq!(pair.document_id_a, "a-original");
    assert_eq!(pair.document_id_b, "b-copy");

    let review = NearDuplicateReview {
        audit_sha256: report.audit_sha256,
        reviewer_id: "synthetic-curator".to_owned(),
        record_id: "reviewed-training-fixture-v1".to_owned(),
        decisions: vec![NearDuplicateReviewDecision {
            document_id_a: pair.document_id_a.clone(),
            document_id_b: pair.document_id_b.clone(),
            resolution: NearDuplicateResolution::QuarantineDocument {
                document_id: "b-copy".to_owned(),
            },
            rationale: "Synthetic fixture: quarantine the near-duplicate copy.".to_owned(),
        }],
    };
    let review_digest = review.sha256().unwrap();
    let review_path = root.0.join("curator-review.skv");
    fs::write(&review_path, review.to_bytes().unwrap()).unwrap();
    let review_bytes = fs::read(&review_path).unwrap();
    let decoded_review = NearDuplicateReview::from_bytes(&review_bytes).unwrap();
    assert_eq!(decoded_review, review);

    let dataset = load_reviewed_training_dataset(
        &root.0,
        &source_manifest,
        CorpusBuildConfig {
            corpus_id: source_manifest.corpus_id.clone(),
            corpus_license: source_manifest.corpus_license.clone(),
            split_seed: 0x5341_4B55_5241,
            context_length: 16,
        },
        review_config,
        &decoded_review,
    )
    .unwrap();

    assert_eq!(dataset.source_manifest_sha256(), source_digest);
    assert_eq!(dataset.curation_review_sha256(), review_digest);
    let retained_ids = dataset
        .train_samples()
        .iter()
        .chain(dataset.validation_samples())
        .chain(dataset.test_samples())
        .map(|sample| sample.document_id.as_str())
        .collect::<std::collections::HashSet<_>>();
    assert!(!retained_ids.contains("b-copy"));
    assert!(retained_ids.contains("a-original"));

    let mut run_manifest = dataset.run_manifest(2, false, 0x0110_2026).unwrap();
    assert_eq!(run_manifest.source_manifest_sha256, source_digest);
    assert_eq!(run_manifest.curation_review_sha256, review_digest);

    let mut model =
        DecoderModel::new(0x4845_4152_5401, DecoderConfig { context_length: 16 }).unwrap();
    let mut trainer = DecoderTrainer::new(&model, AdamConfig::default());
    let mut batcher = dataset.epoch_batcher(&run_manifest).unwrap();
    let mut batches_seen = 0usize;

    while let Some(batch) = batcher.next_batch().unwrap() {
        let loss = trainer.train_batch(&mut model, &batch).unwrap();
        assert!(loss.is_finite());
        batches_seen += 1;
        batcher
            .write_progress(&mut run_manifest, trainer.step())
            .unwrap();
    }
    assert!(batches_seen > 0);
    batcher.advance_epoch().unwrap();
    batcher
        .write_progress(&mut run_manifest, trainer.step())
        .unwrap();

    let checkpoint = encode_training_run_checkpoint(&model, &trainer, &run_manifest).unwrap();
    let (mut restored_model, mut restored_trainer, restored_manifest) =
        decode_training_run_checkpoint(&checkpoint).unwrap();
    assert_eq!(restored_manifest, run_manifest);
    assert_eq!(restored_manifest.source_manifest_sha256, source_digest);
    assert_eq!(restored_manifest.curation_review_sha256, review_digest);

    let mut resumed_batcher = dataset.epoch_batcher(&restored_manifest).unwrap();
    let mut continuous_batcher = dataset.epoch_batcher(&run_manifest).unwrap();
    let resumed_batch = resumed_batcher.next_batch().unwrap().unwrap();
    let continuous_batch = continuous_batcher.next_batch().unwrap().unwrap();
    assert_eq!(resumed_batch, continuous_batch);

    let expected_loss = trainer
        .clone()
        .train_batch(&mut model.clone(), &continuous_batch)
        .unwrap();
    let actual_loss = restored_trainer
        .train_batch(&mut restored_model, &resumed_batch)
        .unwrap();
    assert_eq!(actual_loss, expected_loss);
    assert_eq!(restored_trainer.step(), trainer.step() + 1);
}
