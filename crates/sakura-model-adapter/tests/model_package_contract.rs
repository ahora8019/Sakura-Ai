use sakura_core::{
    sha256_hex, ModelDescriptor, ModelPackage, ModelPackageError, ModelPackageManifest,
    ModelPackageStage,
};
use sakura_tokenizer_adapter::Heart009TokenizerAdapter;

const CHECKPOINT: &[u8] = b"diagnostic-checkpoint-bytes";

fn tokenizer() -> sakura_core::TokenizerRunner<Heart009TokenizerAdapter> {
    Heart009TokenizerAdapter::byte_only(1024, 64, 4096)
        .unwrap()
        .into_runner()
        .unwrap()
}

fn model() -> ModelDescriptor {
    ModelDescriptor::new("heart011.transformer", "0.1.0", 256, 64)
}

fn manifest() -> ModelPackageManifest {
    let tokenizer = tokenizer();
    ModelPackageManifest {
        schema_version: 1,
        package_id: "sakura.heart011.diagnostic".into(),
        package_version: "0.1.0".into(),
        model_id: "heart011.transformer".into(),
        model_version: "0.1.0".into(),
        architecture: "decoder_only_transformer".into(),
        checkpoint_file: "weights/checkpoint.bin".into(),
        checkpoint_format: "SKH01101".into(),
        checkpoint_sha256: sha256_hex(CHECKPOINT),
        tokenizer_id: tokenizer.descriptor().id.clone(),
        tokenizer_version: tokenizer.descriptor().version.clone(),
        tokenizer_artifact_sha256: tokenizer.artifact_sha256().into(),
        vocabulary_size: 256,
        max_context_tokens: 64,
        stage: ModelPackageStage::Research,
    }
}

#[test]
fn verifies_checkpoint_and_tokenizer_artifact_binding() {
    let tokenizer = tokenizer();
    let verified = ModelPackage::verify(manifest(), CHECKPOINT, &model(), &tokenizer).unwrap();

    assert_eq!(verified.checkpoint_sha256(), sha256_hex(CHECKPOINT));
    assert_eq!(verified.manifest().model_id, "heart011.transformer");
    assert_eq!(verified.stage(), ModelPackageStage::Research);
}

#[test]
fn rejects_checkpoint_bytes_with_wrong_digest() {
    let tokenizer = tokenizer();
    let result = ModelPackage::verify(manifest(), b"tampered-checkpoint", &model(), &tokenizer);

    assert_eq!(
        result.unwrap_err(),
        ModelPackageError::CheckpointDigestMismatch
    );
}

#[test]
fn rejects_manifest_bound_to_another_tokenizer_artifact() {
    let tokenizer = tokenizer();
    let mut package = manifest();
    package.tokenizer_artifact_sha256 = "0".repeat(64);

    let result = ModelPackage::verify(package, CHECKPOINT, &model(), &tokenizer);

    assert_eq!(
        result.unwrap_err(),
        ModelPackageError::TokenizerDigestMismatch
    );
}

#[test]
fn rejects_model_descriptor_mismatch() {
    let tokenizer = tokenizer();
    let wrong_model = ModelDescriptor::new("different.model", "0.1.0", 256, 64);

    let result = ModelPackage::verify(manifest(), CHECKPOINT, &wrong_model, &tokenizer);

    assert_eq!(
        result.unwrap_err(),
        ModelPackageError::ModelDescriptorMismatch
    );
}

#[test]
fn rejects_path_traversal_in_checkpoint_path() {
    let tokenizer = tokenizer();
    let mut package = manifest();
    package.checkpoint_file = "../outside/weights.bin".into();

    let result = ModelPackage::verify(package, CHECKPOINT, &model(), &tokenizer);

    assert_eq!(result.unwrap_err(), ModelPackageError::UnsafeCheckpointPath);
}

#[test]
fn rejects_empty_checkpoint_and_unknown_schema() {
    let tokenizer = tokenizer();
    assert_eq!(
        ModelPackage::verify(manifest(), b"", &model(), &tokenizer).unwrap_err(),
        ModelPackageError::EmptyCheckpoint
    );

    let mut unsupported = manifest();
    unsupported.schema_version = 99;
    assert_eq!(
        ModelPackage::verify(unsupported, CHECKPOINT, &model(), &tokenizer).unwrap_err(),
        ModelPackageError::InvalidManifest
    );
}

#[test]
fn manifest_round_trips_as_versioned_json() {
    let package = manifest();
    let json = serde_json::to_string(&package).unwrap();
    let restored: ModelPackageManifest = serde_json::from_str(&json).unwrap();

    assert_eq!(restored, package);
}


#[test]
fn rejects_platform_specific_unsafe_checkpoint_paths() {
    let tokenizer = tokenizer();
    for unsafe_path in [
        "C:weights.bin",
        "weights/file:stream.bin",
        "weights/CON",
        "weights/NUL.bin",
        "weights/trailing-dot.",
        "weights/trailing-space ",
        "weights/bad?name.bin",
    ] {
        let mut package = manifest();
        package.checkpoint_file = unsafe_path.into();

        let result = ModelPackage::verify(package, CHECKPOINT, &model(), &tokenizer);
        assert_eq!(
            result.unwrap_err(),
            ModelPackageError::UnsafeCheckpointPath,
            "path should be rejected: {unsafe_path}"
        );
    }
}
