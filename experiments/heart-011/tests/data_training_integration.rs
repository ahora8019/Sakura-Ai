use heart011_transformer::data::{
    CorpusBuildConfig, CorpusDocument, TrainingDataset,
};
use heart011_transformer::run_manifest::{
    decode_training_run_checkpoint, encode_training_run_checkpoint,
};
use heart011_transformer::{
    AdamConfig, DecoderConfig, DecoderModel, DecoderTrainer,
};

fn fixture_documents() -> Vec<CorpusDocument> {
    (0..10)
        .map(|index| CorpusDocument {
            document_id: format!("fixture-{index:02}"),
            text: format!(
                "Sakura training fixture {index}. فارسی و English byte sequence {index}. "
            )
            .repeat(3),
        })
        .collect()
}

fn validation_loss(
    trainer: &DecoderTrainer,
    model: &DecoderModel,
    dataset: &TrainingDataset,
) -> f64 {
    let mut weighted_loss = 0.0;
    let mut target_count = 0usize;

    for sample in dataset.validation_samples() {
        let targets = sample.tokens.len() - 1;
        weighted_loss += trainer.loss(model, &sample.tokens).unwrap() * targets as f64;
        target_count += targets;
    }

    weighted_loss / target_count as f64
}

#[test]
fn dataset_batches_train_decoder_and_checkpoint_resumes_as_one_run() {
    let dataset = TrainingDataset::build(
        fixture_documents(),
        CorpusBuildConfig {
            corpus_id: "heart011-smoke-fixture-v1".to_owned(),
            corpus_license: "synthetic-test-data".to_owned(),
            split_seed: 0x5341_4B55_5241,
            context_length: 16,
        },
    )
    .unwrap();

    let mut manifest = dataset.run_manifest(2, false, 0x0110_2026).unwrap();
    let mut model = DecoderModel::new(
        0x4845_4152_5401,
        DecoderConfig { context_length: 16 },
    )
    .unwrap();
    let mut trainer = DecoderTrainer::new(&model, AdamConfig::default());

    let validation_before = validation_loss(&trainer, &model, &dataset);
    assert!(validation_before.is_finite());

    let mut batcher = dataset.epoch_batcher(&manifest).unwrap();
    let mut batches_seen = 0usize;
    while let Some(batch) = batcher.next_batch().unwrap() {
        let loss = trainer.train_batch(&mut model, &batch).unwrap();
        assert!(loss.is_finite());
        batches_seen += 1;
        batcher
            .write_progress(&mut manifest, trainer.step())
            .unwrap();
    }

    assert!(batches_seen > 0);
    assert_eq!(trainer.step(), batches_seen as u64);
    assert_eq!(
        manifest.next_sample_index,
        manifest.train_sample_count
    );

    let validation_after = validation_loss(&trainer, &model, &dataset);
    assert!(validation_after.is_finite());

    batcher.advance_epoch().unwrap();
    batcher
        .write_progress(&mut manifest, trainer.step())
        .unwrap();
    assert_eq!(manifest.epoch, 1);
    assert_eq!(manifest.next_sample_index, 0);
    assert_eq!(manifest.completed_steps, trainer.step());

    let checkpoint =
        encode_training_run_checkpoint(&model, &trainer, &manifest).unwrap();
    let (restored_model, restored_trainer, restored_manifest) =
        decode_training_run_checkpoint(&checkpoint).unwrap();

    assert_eq!(restored_trainer.step(), trainer.step());
    assert_eq!(restored_manifest, manifest);

    let mut resumed_batcher = dataset.epoch_batcher(&restored_manifest).unwrap();
    let mut expected_batcher = dataset.epoch_batcher(&manifest).unwrap();
    assert_eq!(
        resumed_batcher.next_batch().unwrap(),
        expected_batcher.next_batch().unwrap()
    );

    let mut restored_model = restored_model;
    let mut restored_trainer = restored_trainer;
    let resumed_batch = resumed_batcher.next_batch().unwrap().unwrap();
    let expected_loss = trainer
        .clone()
        .train_batch(&mut model.clone(), &resumed_batch)
        .unwrap();
    let actual_loss = restored_trainer
        .train_batch(&mut restored_model, &resumed_batch)
        .unwrap();
    assert_eq!(actual_loss, expected_loss);
    assert_eq!(restored_trainer.step(), trainer.step() + 1);
}
