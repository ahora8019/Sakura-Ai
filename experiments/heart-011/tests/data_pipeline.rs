use heart011_transformer::data::{
    CorpusBuildConfig, CorpusDocument, DataPipelineError, TrainingDataset, SHUFFLE_ALGORITHM,
};
use heart011_transformer::run_manifest::{
    decode_training_run_checkpoint, encode_training_run_checkpoint,
};
use heart011_transformer::{
    AdamConfig, DecoderConfig, DecoderModel, DecoderTrainer, HEART009_BYTE_TOKENIZER_ID,
    HEART009_BYTE_TOKENIZER_PROFILE, HEART009_BYTE_TOKENIZER_SHA256,
};

fn documents() -> Vec<CorpusDocument> {
    (0..10)
        .map(|index| CorpusDocument {
            document_id: format!("doc-{index:02}"),
            text: format!(
                "Sakura document {index}: فارسی and English. {}",
                "abcde".repeat(19)
            ),
        })
        .collect()
}

fn config() -> CorpusBuildConfig {
    CorpusBuildConfig {
        corpus_id: "fixture/sakura-v1".to_owned(),
        corpus_license: "CC0-1.0".to_owned(),
        split_seed: 17,
        context_length: 16,
    }
}

#[test]
fn splits_and_hashes_are_deterministic_and_independent_of_input_order() {
    let expected = TrainingDataset::build(documents(), config()).unwrap();
    let mut reversed = documents();
    reversed.reverse();
    let actual = TrainingDataset::build(reversed, config()).unwrap();

    assert_eq!(expected, actual);
    assert_ne!(
        expected.train_split_sha256(),
        expected.validation_split_sha256()
    );
    assert_ne!(expected.train_split_sha256(), expected.test_split_sha256());
    assert_ne!(
        expected.validation_split_sha256(),
        expected.test_split_sha256()
    );
}

#[test]
fn exact_duplicate_document_content_is_rejected_before_splitting() {
    let mut source = documents();
    source[1].text = source[0].text.clone();

    assert_eq!(
        TrainingDataset::build(source, config()),
        Err(DataPipelineError::DuplicateDocumentContent)
    );
}

#[test]
fn documents_are_group_split_and_samples_never_cross_document_boundaries() {
    let dataset = TrainingDataset::build(documents(), config()).unwrap();
    let ids = |samples: &[heart011_transformer::data::TrainingSample]| {
        samples
            .iter()
            .map(|sample| sample.document_id.clone())
            .collect::<std::collections::HashSet<_>>()
    };
    let train_ids = ids(dataset.train_samples());
    let validation_ids = ids(dataset.validation_samples());
    let test_ids = ids(dataset.test_samples());
    assert!(train_ids.is_disjoint(&validation_ids));
    assert!(train_ids.is_disjoint(&test_ids));
    assert!(validation_ids.is_disjoint(&test_ids));

    for sample in dataset
        .train_samples()
        .iter()
        .chain(dataset.validation_samples())
        .chain(dataset.test_samples())
    {
        assert!(sample.tokens.len() >= 2);
        assert!(sample.tokens.len() <= config().context_length + 1);
        assert!(sample.tokens.iter().all(|token| *token <= 255));
    }
}

#[test]
fn overlapping_chunks_preserve_every_within_document_next_byte_target() {
    let source = documents();
    let dataset = TrainingDataset::build(source.clone(), config()).unwrap();

    let counts = |samples: &[heart011_transformer::data::TrainingSample]| {
        let mut totals = std::collections::HashMap::<String, usize>::new();
        for sample in samples {
            *totals.entry(sample.document_id.clone()).or_default() += sample.tokens.len() - 1;
        }
        totals
    };

    let observed = counts(dataset.train_samples());
    for sample in dataset.train_samples() {
        let source_text = source
            .iter()
            .find(|document| document.document_id == sample.document_id)
            .unwrap();
        let bytes = source_text.text.as_bytes();
        let sample_bytes = sample
            .tokens
            .iter()
            .map(|value| *value as u8)
            .collect::<Vec<_>>();
        assert_eq!(
            sample_bytes.as_slice(),
            &bytes[sample.start_byte..sample.start_byte + sample.tokens.len()]
        );
    }
    for (document_id, predicted_targets) in observed {
        let text = source
            .iter()
            .find(|document| document.document_id == document_id)
            .unwrap();
        assert_eq!(predicted_targets, text.text.len() - 1);
    }
}

#[test]
fn generated_run_manifest_contains_real_corpus_and_split_digests() {
    let dataset = TrainingDataset::build(documents(), config()).unwrap();
    let manifest = dataset.run_manifest(4, false, 2026).unwrap();

    assert_eq!(manifest.corpus_id, "fixture/sakura-v1");
    assert_eq!(manifest.corpus_license, "CC0-1.0");
    assert_ne!(manifest.corpus_sha256, [0; 32]);
    assert_ne!(manifest.train_split_sha256, [0; 32]);
    assert_ne!(manifest.validation_split_sha256, [0; 32]);
    assert_ne!(manifest.test_split_sha256, [0; 32]);
    assert_eq!(
        manifest.split_algorithm,
        "fnv1a-seeded-splitmix64-curation-group-sort-v2"
    );
    assert_eq!(manifest.split_seed, config().split_seed);
    assert_eq!(manifest.tokenizer_id, HEART009_BYTE_TOKENIZER_ID);
    assert_eq!(manifest.tokenizer_profile, HEART009_BYTE_TOKENIZER_PROFILE);
    assert_eq!(manifest.tokenizer_sha256, HEART009_BYTE_TOKENIZER_SHA256);
    assert_eq!(manifest.shuffle_algorithm, SHUFFLE_ALGORITHM);
    assert_eq!(manifest.data_loader_version, 1);
    assert_eq!(
        manifest.train_sample_count as usize,
        dataset.train_samples().len()
    );
}

#[test]
fn resumed_batch_order_matches_uninterrupted_order_exactly() {
    let dataset = TrainingDataset::build(documents(), config()).unwrap();
    let mut manifest = dataset.run_manifest(4, false, 2026).unwrap();

    let mut continuous = dataset.epoch_batcher(&manifest).unwrap();
    let first = continuous.next_batch().unwrap().unwrap();
    assert_eq!(first.len(), 4);
    continuous.write_progress(&mut manifest, 1).unwrap();

    let mut resumed = dataset.epoch_batcher(&manifest).unwrap();
    let next_continuous = continuous.next_batch().unwrap().unwrap();
    let next_resumed = resumed.next_batch().unwrap().unwrap();
    assert_eq!(
        next_continuous
            .iter()
            .map(|sample| sample.to_vec())
            .collect::<Vec<_>>(),
        next_resumed
            .iter()
            .map(|sample| sample.to_vec())
            .collect::<Vec<_>>()
    );
}

#[test]
fn batcher_enforces_manifest_cursor_and_drop_last_contract() {
    let dataset = TrainingDataset::build(documents(), config()).unwrap();
    let mut manifest = dataset.run_manifest(4, true, 99).unwrap();
    let mut batcher = dataset.epoch_batcher(&manifest).unwrap();
    let mut completed_steps = 0u64;
    while batcher.next_batch().unwrap().is_some() {
        completed_steps += 1;
    }
    assert_eq!(batcher.cursor(), dataset.train_samples().len());
    batcher
        .write_progress(&mut manifest, completed_steps)
        .unwrap();
    assert_eq!(
        manifest.next_sample_index as usize,
        dataset.train_samples().len()
    );

    let mut partial = manifest.clone();
    partial.next_sample_index = 1;
    assert_eq!(
        dataset.epoch_batcher(&partial),
        Err(DataPipelineError::CursorMismatch)
    );
}

#[test]
fn progress_writer_rejects_optimizer_step_rollback() {
    let dataset = TrainingDataset::build(documents(), config()).unwrap();
    let mut manifest = dataset.run_manifest(4, false, 77).unwrap();
    let mut batcher = dataset.epoch_batcher(&manifest).unwrap();

    batcher.next_batch().unwrap().unwrap();
    batcher.write_progress(&mut manifest, 1).unwrap();
    let persisted = manifest.clone();

    batcher.next_batch().unwrap().unwrap();
    assert_eq!(
        batcher.write_progress(&mut manifest, 0),
        Err(DataPipelineError::ProgressRegression)
    );
    assert_eq!(manifest, persisted);
}

#[test]
fn progress_writer_requires_one_optimizer_update_per_consumed_batch() {
    let dataset = TrainingDataset::build(documents(), config()).unwrap();
    let mut manifest = dataset.run_manifest(4, false, 80).unwrap();
    let mut batcher = dataset.epoch_batcher(&manifest).unwrap();
    let persisted = manifest.clone();

    batcher.next_batch().unwrap().unwrap();

    assert_eq!(
        batcher.write_progress(&mut manifest, 0),
        Err(DataPipelineError::ProgressStepMismatch)
    );
    assert_eq!(manifest, persisted);

    assert_eq!(
        batcher.write_progress(&mut manifest, 2),
        Err(DataPipelineError::ProgressStepMismatch)
    );
    assert_eq!(manifest, persisted);

    batcher.write_progress(&mut manifest, 1).unwrap();
    assert_eq!(manifest.next_sample_index, 4);
    assert_eq!(manifest.completed_steps, 1);
}

#[test]
fn progress_writer_rejects_a_stale_or_mutated_manifest() {
    let dataset = TrainingDataset::build(documents(), config()).unwrap();
    let mut manifest = dataset.run_manifest(4, false, 78).unwrap();
    let mut batcher = dataset.epoch_batcher(&manifest).unwrap();

    batcher.next_batch().unwrap().unwrap();
    batcher.write_progress(&mut manifest, 1).unwrap();
    batcher.next_batch().unwrap().unwrap();

    manifest.completed_steps = 99;
    assert_eq!(
        batcher.write_progress(&mut manifest, 100),
        Err(DataPipelineError::ProgressStateMismatch)
    );
}

#[test]
fn progress_writer_allows_drop_last_epoch_transition_without_an_extra_update() {
    let dataset = TrainingDataset::build(documents(), config()).unwrap();
    let mut manifest = dataset.run_manifest(7, true, 79).unwrap();
    let mut batcher = dataset.epoch_batcher(&manifest).unwrap();
    let mut completed_steps = 0u64;

    while batcher.next_batch().unwrap().is_some() {
        completed_steps += 1;
        batcher
            .write_progress(&mut manifest, completed_steps)
            .unwrap();
    }

    assert_eq!(batcher.cursor(), dataset.train_samples().len());
    batcher.advance_epoch().unwrap();
    batcher
        .write_progress(&mut manifest, completed_steps)
        .unwrap();

    assert_eq!(manifest.epoch, 1);
    assert_eq!(manifest.next_sample_index, 0);
    assert_eq!(manifest.completed_steps, completed_steps);
}

#[test]
fn next_epoch_shuffle_is_stable_after_checkpoint_restore() {
    let dataset = TrainingDataset::build(documents(), config()).unwrap();
    let mut manifest = dataset.run_manifest(4, false, 0xCAFE).unwrap();
    let mut continuous = dataset.epoch_batcher(&manifest).unwrap();
    let mut completed_steps = 0u64;

    while continuous.next_batch().unwrap().is_some() {
        completed_steps += 1;
    }
    continuous.advance_epoch().unwrap();
    continuous
        .write_progress(&mut manifest, completed_steps)
        .unwrap();

    let mut restored = dataset.epoch_batcher(&manifest).unwrap();
    let expected = continuous
        .next_batch()
        .unwrap()
        .unwrap()
        .iter()
        .map(|sample| sample.to_vec())
        .collect::<Vec<_>>();
    let actual = restored
        .next_batch()
        .unwrap()
        .unwrap()
        .iter()
        .map(|sample| sample.to_vec())
        .collect::<Vec<_>>();

    assert_eq!(continuous.epoch(), 1);
    assert_eq!(manifest.epoch, 1);
    assert_eq!(expected, actual);
}

#[test]
fn resume_rejects_a_different_corpus_with_the_same_sample_count() {
    let original = TrainingDataset::build(documents(), config()).unwrap();
    let manifest = original.run_manifest(4, false, 2026).unwrap();

    let mut changed_documents = documents();
    changed_documents[0].text = changed_documents[0].text.replacen("Sakura", "Sakuxa", 1);
    let different = TrainingDataset::build(changed_documents, config()).unwrap();

    assert_eq!(
        original.train_samples().len(),
        different.train_samples().len()
    );
    assert!(matches!(
        different.epoch_batcher(&manifest),
        Err(DataPipelineError::InvalidManifest)
    ));
}

#[test]
fn source_manifest_fingerprint_is_part_of_dataset_resume_identity() {
    let documents = documents();
    let bound =
        TrainingDataset::build_with_source_manifest_sha256(documents.clone(), config(), [0xA5; 32])
            .unwrap();
    let manifest = bound.run_manifest(4, false, 2026).unwrap();

    assert_eq!(bound.source_manifest_sha256(), [0xA5; 32]);
    assert_eq!(manifest.source_manifest_sha256, [0xA5; 32]);

    let unbound = TrainingDataset::build(documents, config()).unwrap();
    assert_eq!(unbound.corpus_sha256(), bound.corpus_sha256());
    assert!(matches!(
        unbound.epoch_batcher(&manifest),
        Err(DataPipelineError::InvalidManifest)
    ));
}

#[test]
fn resume_rejects_a_different_tokenizer_artifact_identity() {
    let dataset = TrainingDataset::build(documents(), config()).unwrap();
    let mut manifest = dataset.run_manifest(4, false, 2026).unwrap();
    manifest.tokenizer_sha256[0] ^= 0x01;

    assert_eq!(
        dataset.epoch_batcher(&manifest),
        Err(DataPipelineError::InvalidManifest)
    );
}

#[test]
fn changing_split_seed_changes_at_least_one_document_split() {
    let first = TrainingDataset::build(documents(), config()).unwrap();
    let mut next_config = config();
    next_config.split_seed = 18;
    let second = TrainingDataset::build(documents(), next_config).unwrap();

    assert!(
        first.train_split_sha256() != second.train_split_sha256()
            || first.validation_split_sha256() != second.validation_split_sha256()
            || first.test_split_sha256() != second.test_split_sha256()
    );
}

#[test]
fn byte_dataset_trains_decoder_and_restores_the_exact_next_update() {
    let dataset = TrainingDataset::build(documents(), config()).unwrap();
    let mut manifest = dataset.run_manifest(2, false, 0x5A4B).unwrap();
    let mut model = DecoderModel::new(
        0x5341_4B55_5241,
        DecoderConfig {
            context_length: config().context_length,
        },
    )
    .unwrap();
    let mut trainer = DecoderTrainer::new(&model, AdamConfig::default());
    let mut batcher = dataset.epoch_batcher(&manifest).unwrap();

    let first_batch = batcher.next_batch().unwrap().unwrap();
    let first_loss = trainer.train_batch(&mut model, &first_batch).unwrap();
    assert!(first_loss.is_finite());
    batcher
        .write_progress(&mut manifest, trainer.step())
        .unwrap();

    let checkpoint = encode_training_run_checkpoint(&model, &trainer, &manifest).unwrap();
    let (mut restored_model, mut restored_trainer, restored_manifest) =
        decode_training_run_checkpoint(&checkpoint).unwrap();
    assert_eq!(restored_manifest, manifest);
    assert_eq!(restored_trainer.step(), 1);

    let mut restored_batcher = dataset.epoch_batcher(&restored_manifest).unwrap();
    let next_continuous = batcher.next_batch().unwrap().unwrap();
    let next_restored = restored_batcher.next_batch().unwrap().unwrap();
    let continuous_loss = trainer.train_batch(&mut model, &next_continuous).unwrap();
    let restored_loss = restored_trainer
        .train_batch(&mut restored_model, &next_restored)
        .unwrap();

    assert_eq!(continuous_loss, restored_loss);
    assert_eq!(
        trainer.to_training_checkpoint_bytes(&model).unwrap(),
        restored_trainer
            .to_training_checkpoint_bytes(&restored_model)
            .unwrap()
    );
}
