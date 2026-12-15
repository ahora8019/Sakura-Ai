use heart011_transformer::run_manifest::{
    decode_training_run_checkpoint, encode_training_run_checkpoint, RunManifestError,
    TrainingRunManifest,
};
use heart011_transformer::{
    AdamConfig, DecoderConfig, DecoderModel, DecoderTrainer, HEART009_BYTE_TOKENIZER_ID,
    HEART009_BYTE_TOKENIZER_PROFILE, HEART009_BYTE_TOKENIZER_SHA256,
};

fn manifest(completed_steps: u64) -> TrainingRunManifest {
    TrainingRunManifest {
        corpus_id: "sakura-toy-corpus/2026-12-v1".to_owned(),
        corpus_license: "CC0-1.0".to_owned(),
        corpus_sha256: [1; 32],
        source_manifest_sha256: [5; 32],
        curation_review_sha256: [6; 32],
        tokenizer_id: HEART009_BYTE_TOKENIZER_ID.to_owned(),
        tokenizer_profile: HEART009_BYTE_TOKENIZER_PROFILE.to_owned(),
        tokenizer_sha256: HEART009_BYTE_TOKENIZER_SHA256,
        train_split_sha256: [2; 32],
        validation_split_sha256: [3; 32],
        test_split_sha256: [4; 32],
        split_algorithm: "fnv1a-seeded-splitmix64-key-sort-v1".to_owned(),
        split_seed: 0x53504C4954,
        shuffle_algorithm: "fisher-yates/splitmix64-v1".to_owned(),
        shuffle_seed: 0x5341_4B55_5241,
        data_loader_version: 1,
        batch_size: 8,
        drop_last: false,
        train_sample_count: 128,
        epoch: 2,
        next_sample_index: 24,
        completed_steps,
    }
}

#[test]
fn run_manifest_round_trips_all_reproducibility_fields() {
    let expected = manifest(17);
    let encoded = expected.to_bytes().unwrap();
    let decoded = TrainingRunManifest::from_bytes(&encoded).unwrap();
    assert_eq!(decoded, expected);
}

#[test]
fn run_manifest_rejects_missing_or_invalid_identity_and_loader_fields() {
    let mut invalid = manifest(0);
    invalid.corpus_id = "  ".to_owned();
    assert_eq!(invalid.validate(), Err(RunManifestError::InvalidManifest));

    let mut invalid = manifest(0);
    invalid.corpus_license = "CC0\n1.0".to_owned();
    assert_eq!(invalid.validate(), Err(RunManifestError::InvalidManifest));

    let mut invalid = manifest(0);
    invalid.tokenizer_id.clear();
    assert_eq!(invalid.validate(), Err(RunManifestError::InvalidManifest));

    let mut invalid = manifest(0);
    invalid.tokenizer_profile.clear();
    assert_eq!(invalid.validate(), Err(RunManifestError::InvalidManifest));

    let mut invalid = manifest(0);
    invalid.tokenizer_sha256 = [0; 32];
    assert_eq!(invalid.validate(), Err(RunManifestError::InvalidManifest));
    let mut invalid = manifest(0);
    invalid.tokenizer_id = "different-byte-tokenizer".to_owned();
    assert_eq!(invalid.validate(), Err(RunManifestError::InvalidManifest));

    let mut invalid = manifest(0);
    invalid.tokenizer_profile = "bpe-merged-v1".to_owned();
    assert_eq!(invalid.validate(), Err(RunManifestError::InvalidManifest));

    let mut invalid = manifest(0);
    invalid.tokenizer_sha256[0] ^= 0x01;
    assert_eq!(invalid.validate(), Err(RunManifestError::InvalidManifest));

    let mut invalid = manifest(0);
    invalid.split_algorithm.clear();
    assert_eq!(invalid.validate(), Err(RunManifestError::InvalidManifest));

    let mut invalid = manifest(0);
    invalid.shuffle_algorithm.clear();
    assert_eq!(invalid.validate(), Err(RunManifestError::InvalidManifest));

    let mut invalid = manifest(0);
    invalid.batch_size = 0;
    assert_eq!(invalid.validate(), Err(RunManifestError::InvalidManifest));

    let mut invalid = manifest(0);
    invalid.data_loader_version = 0;
    assert_eq!(invalid.validate(), Err(RunManifestError::InvalidManifest));

    let mut invalid = manifest(0);
    invalid.next_sample_index = invalid.train_sample_count + 1;
    assert_eq!(invalid.validate(), Err(RunManifestError::InvalidManifest));
}

#[test]
fn run_manifest_parser_rejects_unknown_version_truncation_trailing_data_and_invalid_utf8() {
    let encoded = manifest(0).to_bytes().unwrap();

    let mut legacy_version = encoded.clone();
    legacy_version[..8].copy_from_slice(b"SKM01104");
    assert_eq!(
        TrainingRunManifest::from_bytes(&legacy_version),
        Err(RunManifestError::InvalidFormat)
    );

    let mut unknown_version = encoded.clone();
    unknown_version[..8].copy_from_slice(b"SKM09999");
    assert_eq!(
        TrainingRunManifest::from_bytes(&unknown_version),
        Err(RunManifestError::InvalidFormat)
    );

    assert_eq!(
        TrainingRunManifest::from_bytes(&encoded[..encoded.len() - 1]),
        Err(RunManifestError::InvalidFormat)
    );

    let mut trailing = encoded.clone();
    trailing.push(0);
    assert_eq!(
        TrainingRunManifest::from_bytes(&trailing),
        Err(RunManifestError::InvalidFormat)
    );

    let mut invalid_utf8 = encoded;
    invalid_utf8[12] = 0xff;
    assert_eq!(
        TrainingRunManifest::from_bytes(&invalid_utf8),
        Err(RunManifestError::InvalidFormat)
    );
}

#[test]
fn combined_run_checkpoint_resumes_with_identical_next_update() {
    let mut model =
        DecoderModel::new(0x5341_4B55_5241, DecoderConfig { context_length: 8 }).unwrap();
    let mut trainer = DecoderTrainer::new(&model, AdamConfig::default());
    let first = [11_u16, 12, 13, 14, 15];
    trainer
        .train_batch(&mut model, &[first.as_slice()])
        .unwrap();

    let metadata = manifest(trainer.step());
    let encoded = encode_training_run_checkpoint(&model, &trainer, &metadata).unwrap();
    let (mut restored_model, mut restored_trainer, restored_metadata) =
        decode_training_run_checkpoint(&encoded).unwrap();

    assert_eq!(restored_metadata, metadata);
    assert_eq!(restored_trainer.step(), trainer.step());

    let next = [21_u16, 22, 23, 24, 25, 26];
    let continuous_loss = trainer.train_batch(&mut model, &[next.as_slice()]).unwrap();
    let restored_loss = restored_trainer
        .train_batch(&mut restored_model, &[next.as_slice()])
        .unwrap();

    assert_eq!(continuous_loss, restored_loss);
    assert_eq!(
        trainer.to_training_checkpoint_bytes(&model).unwrap(),
        restored_trainer
            .to_training_checkpoint_bytes(&restored_model)
            .unwrap()
    );
}

#[test]
fn combined_run_checkpoint_rejects_manifest_trainer_step_mismatch() {
    let model = DecoderModel::new(5, DecoderConfig { context_length: 8 }).unwrap();
    let trainer = DecoderTrainer::new(&model, AdamConfig::default());
    let wrong_metadata = manifest(1);
    assert_eq!(
        encode_training_run_checkpoint(&model, &trainer, &wrong_metadata),
        Err(RunManifestError::StepMismatch)
    );
}

#[test]
fn combined_run_checkpoint_rejects_corruption_and_trailing_data() {
    let model = DecoderModel::new(7, DecoderConfig { context_length: 8 }).unwrap();
    let trainer = DecoderTrainer::new(&model, AdamConfig::default());
    let encoded = encode_training_run_checkpoint(&model, &trainer, &manifest(0)).unwrap();

    assert!(matches!(
        decode_training_run_checkpoint(&encoded[..encoded.len() - 1]),
        Err(RunManifestError::InvalidFormat)
    ));

    let mut trailing = encoded;
    trailing.push(0);
    assert!(matches!(
        decode_training_run_checkpoint(&trailing),
        Err(RunManifestError::InvalidFormat)
    ));

    assert!(DecoderTrainer::from_training_checkpoint_bytes(b"not-a-checkpoint").is_err());
}
