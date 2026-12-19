use sakura_baselines::manifest::{read_source_manifest, MirrorCorpusSourceManifest};
use sakura_data::corpus_io::load_corpus_documents;
use std::collections::HashSet;
use std::fs;
use std::path::{Component, Path};

const EXPECTED_DOCUMENTS: usize = 277;

#[test]
fn heart012_manifest_roundtrips_and_verifies_every_corpus_file() {
    let workspace = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(Path::parent)
        .expect("sakura-baselines must be inside the workspace");
    let experiment = workspace.join("experiments/heart-012");
    let manifest_path = experiment.join("manifest.json");
    let corpus_root = experiment.join("corpus");

    let manifest_bytes = fs::read(&manifest_path).expect("HEART-012 manifest must exist");
    let mirror: MirrorCorpusSourceManifest =
        serde_json::from_slice(&manifest_bytes).expect("manifest must deserialize");
    assert_eq!(mirror.documents.len(), EXPECTED_DOCUMENTS);

    let python_sources: HashSet<_> = mirror
        .documents
        .iter()
        .filter(|record| record.document_id.starts_with("python-"))
        .map(|record| record.source_uri.as_str())
        .collect();
    let rust_sources: HashSet<_> = mirror
        .documents
        .iter()
        .filter(|record| record.document_id.starts_with("rust-"))
        .map(|record| record.source_uri.as_str())
        .collect();
    assert_eq!(
        python_sources.len(),
        17,
        "all Python Tutorial sources must be represented"
    );
    assert_eq!(
        rust_sources.len(),
        19,
        "all Rust Book sources must be represented"
    );

    for record in &mirror.documents {
        assert_eq!(record.sha256.len(), 64, "{}", record.document_id);
        assert!(
            record
                .sha256
                .bytes()
                .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte)),
            "SHA-256 must be 64 lowercase hexadecimal characters: {}",
            record.document_id
        );

        let relative = Path::new(&record.relative_path);
        assert!(!relative.is_absolute(), "{}", record.relative_path);
        assert!(
            relative
                .components()
                .all(|part| matches!(part, Component::Normal(_))),
            "relative path must not contain traversal components: {}",
            record.relative_path
        );
        assert!(
            corpus_root.join(relative).is_file(),
            "manifest path must resolve to a file: {}",
            record.relative_path
        );
    }

    // This conversion decodes every SHA-256 string into the loader's [u8; 32] form.
    let source_manifest = read_source_manifest(&manifest_path)
        .expect("manifest must convert to CorpusSourceManifest");
    assert_eq!(source_manifest.documents.len(), EXPECTED_DOCUMENTS);

    // The production loader checks the exact SHA-256 of every file, not just a sample.
    // This also exercises the same path validation and checksum path used before training.
    let documents = load_corpus_documents(&corpus_root, &source_manifest)
        .expect("all 277 corpus files must pass path, UTF-8, size, and SHA-256 validation");
    assert_eq!(documents.len(), EXPECTED_DOCUMENTS);
}
