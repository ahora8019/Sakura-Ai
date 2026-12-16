use crate::data::{
    audit_near_duplicate_documents, CorpusBuildConfig, CorpusDocument, CuratedCorpus,
    DataPipelineError, NearDuplicateConfig, NearDuplicateReview, TrainingDataset,
};
use sha2::{Digest, Sha256};
use std::collections::HashSet;
use std::fs::{self, File};
use std::io::Read;
use std::path::{Component, Path, PathBuf};

/// Maximum size of one UTF-8 source document accepted by the file loader.
pub const MAX_SOURCE_DOCUMENT_BYTES: u64 = 16 * 1024 * 1024;
/// Maximum number of source documents accepted by one file-backed manifest.
pub const MAX_SOURCE_DOCUMENTS: usize = 2048;
/// Maximum combined exact-byte size of all documents in one corpus load.
pub const MAX_TOTAL_SOURCE_BYTES: u64 = 32 * 1024 * 1024;

/// Provenance and integrity requirements for one source document.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CorpusSourceRecord {
    pub document_id: String,
    /// Path relative to the corpus root; absolute paths and parent traversal are rejected.
    pub relative_path: String,
    /// Stable source URL or repository reference.
    pub source_uri: String,
    /// License identifier or evidence reference supplied by the corpus curator.
    pub license_reference: String,
    /// SHA-256 of the exact UTF-8 file bytes.
    pub sha256: [u8; 32],
}

/// Caller-authored manifest for a file-backed corpus.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CorpusSourceManifest {
    pub corpus_id: String,
    pub corpus_license: String,
    pub documents: Vec<CorpusSourceRecord>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CorpusIoError {
    InvalidManifest,
    InvalidDocumentId,
    DuplicateDocumentId,
    InvalidRelativePath,
    SymlinkNotAllowed,
    NotRegularFile,
    DocumentTooLarge,
    TooManyDocuments,
    CorpusTooLarge,
    ChecksumMismatch { document_id: String },
    InvalidUtf8 { document_id: String },
    Io(String),
}

impl std::fmt::Display for CorpusIoError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidManifest => formatter.write_str("corpus source manifest is invalid"),
            Self::InvalidDocumentId => formatter.write_str("corpus document identifier is invalid"),
            Self::DuplicateDocumentId => {
                formatter.write_str("corpus document identifiers are not unique")
            }
            Self::InvalidRelativePath => {
                formatter.write_str("corpus path must remain inside the source root")
            }
            Self::SymlinkNotAllowed => {
                formatter.write_str("symbolic links are not allowed in corpus paths")
            }
            Self::NotRegularFile => formatter.write_str("corpus source is not a regular file"),
            Self::DocumentTooLarge => {
                formatter.write_str("corpus document exceeds the configured byte limit")
            }
            Self::TooManyDocuments => {
                formatter.write_str("corpus source manifest contains too many documents")
            }
            Self::CorpusTooLarge => {
                formatter.write_str("corpus exceeds the configured total byte limit")
            }
            Self::ChecksumMismatch { document_id } => {
                write!(
                    formatter,
                    "SHA-256 mismatch for corpus document {document_id}"
                )
            }
            Self::InvalidUtf8 { document_id } => {
                write!(
                    formatter,
                    "corpus document {document_id} is not valid UTF-8"
                )
            }
            Self::Io(message) => write!(formatter, "corpus file I/O error: {message}"),
        }
    }
}

impl std::error::Error for CorpusIoError {}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CorpusDatasetError {
    Source(CorpusIoError),
    Dataset(DataPipelineError),
    IdentityMismatch,
}

impl std::fmt::Display for CorpusDatasetError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Source(error) => write!(formatter, "corpus source error: {error}"),
            Self::Dataset(error) => write!(formatter, "dataset build error: {error}"),
            Self::IdentityMismatch => {
                formatter.write_str("dataset corpus ID/license do not match the source manifest")
            }
        }
    }
}

impl std::error::Error for CorpusDatasetError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Source(error) => Some(error),
            Self::Dataset(error) => Some(error),
            Self::IdentityMismatch => None,
        }
    }
}

impl CorpusSourceManifest {
    /// Return a canonical SHA-256 fingerprint of the complete source/provenance manifest.
    ///
    /// Record order does not affect the fingerprint; records are hashed in document-ID
    /// order. Paths, source URIs, per-document license references, and expected file
    /// hashes are included so a later run checkpoint can identify the reviewed manifest.
    pub fn sha256(&self) -> Result<[u8; 32], CorpusIoError> {
        if self.documents.len() > MAX_SOURCE_DOCUMENTS {
            return Err(CorpusIoError::TooManyDocuments);
        }
        if !valid_metadata(&self.corpus_id, 512)
            || !valid_metadata(&self.corpus_license, 2048)
            || self.documents.is_empty()
        {
            return Err(CorpusIoError::InvalidManifest);
        }

        let mut records: Vec<&CorpusSourceRecord> = self.documents.iter().collect();
        let mut identifiers = HashSet::with_capacity(records.len());
        for record in &records {
            if !valid_metadata(&record.document_id, 512) {
                return Err(CorpusIoError::InvalidDocumentId);
            }
            if !identifiers.insert(record.document_id.as_str()) {
                return Err(CorpusIoError::DuplicateDocumentId);
            }
            if !valid_metadata(&record.source_uri, 2048)
                || !valid_metadata(&record.license_reference, 2048)
            {
                return Err(CorpusIoError::InvalidManifest);
            }
            validate_relative_path(&record.relative_path)?;
        }

        records.sort_by(|left, right| left.document_id.cmp(&right.document_id));
        let mut hasher = Sha256::new();
        update_length_prefixed(&mut hasher, self.corpus_id.as_bytes());
        update_length_prefixed(&mut hasher, self.corpus_license.as_bytes());
        for record in records {
            update_length_prefixed(&mut hasher, record.document_id.as_bytes());
            update_length_prefixed(&mut hasher, record.relative_path.as_bytes());
            update_length_prefixed(&mut hasher, record.source_uri.as_bytes());
            update_length_prefixed(&mut hasher, record.license_reference.as_bytes());
            hasher.update(record.sha256);
        }
        Ok(hasher.finalize().into())
    }
}

fn update_length_prefixed(hasher: &mut Sha256, bytes: &[u8]) {
    hasher.update((bytes.len() as u64).to_le_bytes());
    hasher.update(bytes);
}

/// Load a verified file-backed corpus and build the corresponding training dataset.
///
/// Corpus ID and license must match between the caller's build configuration and
/// source manifest. The source-manifest SHA-256 is computed and bound into the
/// dataset/run manifest automatically, avoiding a manually supplied fingerprint.
pub fn load_training_dataset(
    corpus_root: impl AsRef<Path>,
    source_manifest: &CorpusSourceManifest,
    config: CorpusBuildConfig,
) -> Result<TrainingDataset, CorpusDatasetError> {
    if config.corpus_id != source_manifest.corpus_id
        || config.corpus_license != source_manifest.corpus_license
    {
        return Err(CorpusDatasetError::IdentityMismatch);
    }

    let source_manifest_sha256 = source_manifest
        .sha256()
        .map_err(CorpusDatasetError::Source)?;
    let documents =
        load_corpus_documents(corpus_root, source_manifest).map_err(CorpusDatasetError::Source)?;
    TrainingDataset::build_with_source_manifest_sha256(documents, config, source_manifest_sha256)
        .map_err(CorpusDatasetError::Dataset)
}

/// Load, re-audit, and build a dataset only after every similarity candidate
/// has a matching curator review record.
///
/// This is the preferred file-backed path when near-duplicate review is required.
/// The supplied review artifact must have been created from the same exact source
/// documents and audit configuration. The source-manifest digest and review digest
/// are both retained independently in the training run manifest.
pub fn load_reviewed_training_dataset(
    corpus_root: impl AsRef<Path>,
    source_manifest: &CorpusSourceManifest,
    config: CorpusBuildConfig,
    review_config: NearDuplicateConfig,
    review: &NearDuplicateReview,
) -> Result<TrainingDataset, CorpusDatasetError> {
    if config.corpus_id != source_manifest.corpus_id
        || config.corpus_license != source_manifest.corpus_license
    {
        return Err(CorpusDatasetError::IdentityMismatch);
    }

    let source_manifest_sha256 = source_manifest
        .sha256()
        .map_err(CorpusDatasetError::Source)?;
    let documents =
        load_corpus_documents(corpus_root, source_manifest).map_err(CorpusDatasetError::Source)?;
    let report = audit_near_duplicate_documents(&documents, review_config)
        .map_err(CorpusDatasetError::Dataset)?;
    let curated = CuratedCorpus::apply_near_duplicate_review(&documents, &report, review)
        .map_err(CorpusDatasetError::Dataset)?;
    curated
        .build_training_dataset(config, source_manifest_sha256)
        .map_err(CorpusDatasetError::Dataset)
}

/// Load and verify all files named by a caller-supplied provenance manifest.
///
/// The loader checks relative-path containment, rejects symlinks, caps document
/// count, per-file size, and aggregate corpus bytes, verifies SHA-256 before UTF-8
/// decoding, and returns documents in document-ID order. License and source
/// references are curator assertions; this function does not make legal determinations.
pub fn load_corpus_documents(
    corpus_root: impl AsRef<Path>,
    manifest: &CorpusSourceManifest,
) -> Result<Vec<CorpusDocument>, CorpusIoError> {
    manifest.sha256()?;

    let root = fs::canonicalize(corpus_root.as_ref())
        .map_err(|error| CorpusIoError::Io(error.to_string()))?;
    let root_metadata =
        fs::metadata(&root).map_err(|error| CorpusIoError::Io(error.to_string()))?;
    if !root_metadata.is_dir() {
        return Err(CorpusIoError::InvalidManifest);
    }

    let mut records: Vec<&CorpusSourceRecord> = manifest.documents.iter().collect();
    records.sort_by(|left, right| left.document_id.cmp(&right.document_id));

    // Resolve and size-check the entire manifest before allocating document contents.
    let mut resolved = Vec::with_capacity(records.len());
    let mut declared_total = 0u64;
    for record in records {
        let path = checked_source_path(&root, &record.relative_path)?;
        let metadata = fs::metadata(&path).map_err(|error| CorpusIoError::Io(error.to_string()))?;
        if !metadata.is_file() {
            return Err(CorpusIoError::NotRegularFile);
        }
        if metadata.len() > MAX_SOURCE_DOCUMENT_BYTES {
            return Err(CorpusIoError::DocumentTooLarge);
        }
        declared_total = declared_total
            .checked_add(metadata.len())
            .ok_or(CorpusIoError::CorpusTooLarge)?;
        if declared_total > MAX_TOTAL_SOURCE_BYTES {
            return Err(CorpusIoError::CorpusTooLarge);
        }
        resolved.push((record, metadata.len()));
    }

    let mut actual_total = 0u64;
    let mut documents = Vec::with_capacity(resolved.len());
    for (record, expected_size) in resolved {
        // Re-check path components immediately before opening each file. Only one
        // file descriptor is kept open at a time, even for the maximum manifest.
        let path = checked_source_path(&root, &record.relative_path)?;
        let file = File::open(&path).map_err(|error| CorpusIoError::Io(error.to_string()))?;
        let metadata = file
            .metadata()
            .map_err(|error| CorpusIoError::Io(error.to_string()))?;
        if !metadata.is_file() {
            return Err(CorpusIoError::NotRegularFile);
        }
        if metadata.len() > MAX_SOURCE_DOCUMENT_BYTES {
            return Err(CorpusIoError::DocumentTooLarge);
        }

        // Read at most one byte beyond the per-file cap so a concurrent file
        // growth cannot turn the metadata check into an unbounded allocation.
        let mut bytes = Vec::with_capacity(
            usize::try_from(expected_size.min(MAX_SOURCE_DOCUMENT_BYTES))
                .map_err(|_| CorpusIoError::DocumentTooLarge)?,
        );
        file.take(MAX_SOURCE_DOCUMENT_BYTES + 1)
            .read_to_end(&mut bytes)
            .map_err(|error| CorpusIoError::Io(error.to_string()))?;
        if bytes.len() as u64 > MAX_SOURCE_DOCUMENT_BYTES {
            return Err(CorpusIoError::DocumentTooLarge);
        }
        actual_total = actual_total
            .checked_add(bytes.len() as u64)
            .ok_or(CorpusIoError::CorpusTooLarge)?;
        if actual_total > MAX_TOTAL_SOURCE_BYTES {
            return Err(CorpusIoError::CorpusTooLarge);
        }

        let digest: [u8; 32] = Sha256::digest(&bytes).into();
        if digest != record.sha256 {
            return Err(CorpusIoError::ChecksumMismatch {
                document_id: record.document_id.clone(),
            });
        }

        let text = String::from_utf8(bytes).map_err(|_| CorpusIoError::InvalidUtf8 {
            document_id: record.document_id.clone(),
        })?;
        documents.push(CorpusDocument {
            document_id: record.document_id.clone(),
            text,
        });
    }

    Ok(documents)
}

fn valid_metadata(value: &str, max_bytes: usize) -> bool {
    !value.trim().is_empty() && value.len() <= max_bytes && !value.chars().any(char::is_control)
}

fn validate_relative_path(value: &str) -> Result<(), CorpusIoError> {
    let path = Path::new(value);
    if value.trim().is_empty()
        || path.is_absolute()
        || path
            .components()
            .any(|component| !matches!(component, Component::Normal(_)))
    {
        return Err(CorpusIoError::InvalidRelativePath);
    }
    Ok(())
}

fn checked_source_path(root: &Path, relative_path: &str) -> Result<PathBuf, CorpusIoError> {
    let relative = Path::new(relative_path);
    let mut current = root.to_path_buf();

    for component in relative.components() {
        let Component::Normal(name) = component else {
            return Err(CorpusIoError::InvalidRelativePath);
        };
        current.push(name);
        let metadata =
            fs::symlink_metadata(&current).map_err(|error| CorpusIoError::Io(error.to_string()))?;
        if metadata.file_type().is_symlink() {
            return Err(CorpusIoError::SymlinkNotAllowed);
        }
    }

    let canonical =
        fs::canonicalize(&current).map_err(|error| CorpusIoError::Io(error.to_string()))?;
    if !canonical.starts_with(root) {
        return Err(CorpusIoError::InvalidRelativePath);
    }
    Ok(canonical)
}

#[cfg(test)]
mod tests {
    use super::{
        load_corpus_documents, load_reviewed_training_dataset, CorpusIoError, CorpusSourceManifest,
        CorpusSourceRecord,
    };
    use sha2::{Digest, Sha256};
    use std::fs;
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicU64, Ordering};

    static NEXT_TEMP_ID: AtomicU64 = AtomicU64::new(0);

    struct TempCorpus(PathBuf);

    impl TempCorpus {
        fn new() -> Self {
            let id = NEXT_TEMP_ID.fetch_add(1, Ordering::Relaxed);
            let path =
                std::env::temp_dir().join(format!("heart011-corpus-{}-{id}", std::process::id()));
            fs::create_dir_all(&path).unwrap();
            Self(path)
        }

        fn write(&self, relative_path: &str, bytes: &[u8]) {
            let path = self.0.join(relative_path);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, bytes).unwrap();
        }
    }

    impl Drop for TempCorpus {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn record(id: &str, path: &str, source: &[u8]) -> CorpusSourceRecord {
        CorpusSourceRecord {
            document_id: id.to_owned(),
            relative_path: path.to_owned(),
            source_uri: format!("https://example.invalid/{id}"),
            license_reference: "CC-BY-4.0".to_owned(),
            sha256: Sha256::digest(source).into(),
        }
    }

    fn manifest(records: Vec<CorpusSourceRecord>) -> CorpusSourceManifest {
        CorpusSourceManifest {
            corpus_id: "fixture-corpus-v1".to_owned(),
            corpus_license: "CC-BY-4.0".to_owned(),
            documents: records,
        }
    }

    #[test]
    fn verified_files_load_in_stable_document_id_order() {
        let root = TempCorpus::new();
        root.write("raw/zeta.txt", b"zeta source");
        root.write("raw/alpha.txt", b"alpha source");

        let documents = load_corpus_documents(
            &root.0,
            &manifest(vec![
                record("zeta", "raw/zeta.txt", b"zeta source"),
                record("alpha", "raw/alpha.txt", b"alpha source"),
            ]),
        )
        .unwrap();

        assert_eq!(documents[0].document_id, "alpha");
        assert_eq!(documents[0].text, "alpha source");
        assert_eq!(documents[1].document_id, "zeta");
    }

    #[test]
    fn verified_source_manifest_builds_a_dataset_and_binds_its_fingerprint() {
        use crate::data::CorpusBuildConfig;

        let root = TempCorpus::new();
        root.write("doc-a.txt", b"alpha source text");
        root.write("doc-b.txt", b"bravo source text");
        root.write("doc-c.txt", b"charlie source text");
        let source_manifest = manifest(vec![
            record("a", "doc-a.txt", b"alpha source text"),
            record("b", "doc-b.txt", b"bravo source text"),
            record("c", "doc-c.txt", b"charlie source text"),
        ]);
        let expected_source_digest = source_manifest.sha256().unwrap();

        let dataset = super::load_training_dataset(
            &root.0,
            &source_manifest,
            CorpusBuildConfig {
                corpus_id: source_manifest.corpus_id.clone(),
                corpus_license: source_manifest.corpus_license.clone(),
                split_seed: 7,
                context_length: 8,
            },
        )
        .unwrap();

        assert_eq!(dataset.source_manifest_sha256(), expected_source_digest);
        assert_eq!(
            dataset
                .run_manifest(2, false, 19)
                .unwrap()
                .source_manifest_sha256,
            expected_source_digest
        );
    }

    #[test]
    fn verified_dataset_loader_rejects_corpus_identity_mismatch() {
        use crate::data::CorpusBuildConfig;

        let root = TempCorpus::new();
        let source_manifest = manifest(vec![
            record("a", "not-read-a.txt", b"alpha source text"),
            record("b", "not-read-b.txt", b"bravo source text"),
            record("c", "not-read-c.txt", b"charlie source text"),
        ]);
        let error = super::load_training_dataset(
            &root.0,
            &source_manifest,
            CorpusBuildConfig {
                corpus_id: "different-corpus".to_owned(),
                corpus_license: source_manifest.corpus_license.clone(),
                split_seed: 7,
                context_length: 8,
            },
        )
        .unwrap_err();

        assert_eq!(error, super::CorpusDatasetError::IdentityMismatch);
    }

    #[test]
    fn checksum_mismatch_is_rejected_before_loading() {
        let root = TempCorpus::new();
        root.write("doc.txt", b"actual bytes");
        let error = load_corpus_documents(
            &root.0,
            &manifest(vec![record("doc", "doc.txt", b"expected bytes")]),
        )
        .unwrap_err();

        assert_eq!(
            error,
            CorpusIoError::ChecksumMismatch {
                document_id: "doc".to_owned()
            }
        );
    }

    #[test]
    fn parent_traversal_and_absolute_paths_are_rejected() {
        let root = TempCorpus::new();
        for path in [
            "../outside.txt",
            "/tmp/outside.txt",
            "nested/../outside.txt",
        ] {
            let error =
                load_corpus_documents(&root.0, &manifest(vec![record("doc", path, b"irrelevant")]))
                    .unwrap_err();
            assert_eq!(error, CorpusIoError::InvalidRelativePath);
        }
    }

    #[cfg(unix)]
    #[test]
    fn symbolic_link_source_paths_are_rejected() {
        use std::os::unix::fs::symlink;

        let root = TempCorpus::new();
        root.write("target.txt", b"inside bytes");
        symlink(root.0.join("target.txt"), root.0.join("linked.txt")).unwrap();

        let error = load_corpus_documents(
            &root.0,
            &manifest(vec![record("doc", "linked.txt", b"inside bytes")]),
        )
        .unwrap_err();

        assert_eq!(error, CorpusIoError::SymlinkNotAllowed);
    }

    #[test]
    fn invalid_utf8_is_rejected_after_checksum_verification() {
        let root = TempCorpus::new();
        let bytes = [0xff, 0xfe, 0xfd];
        root.write("invalid.bin", &bytes);
        let error = load_corpus_documents(
            &root.0,
            &manifest(vec![record("doc", "invalid.bin", &bytes)]),
        )
        .unwrap_err();

        assert_eq!(
            error,
            CorpusIoError::InvalidUtf8 {
                document_id: "doc".to_owned()
            }
        );
    }

    #[test]
    fn source_manifest_digest_is_stable_and_binds_curator_metadata() {
        let first = manifest(vec![
            record("zeta", "raw/zeta.txt", b"zeta source"),
            record("alpha", "raw/alpha.txt", b"alpha source"),
        ]);
        let reversed = manifest(vec![
            record("alpha", "raw/alpha.txt", b"alpha source"),
            record("zeta", "raw/zeta.txt", b"zeta source"),
        ]);
        assert_eq!(first.sha256().unwrap(), reversed.sha256().unwrap());

        let mut changed_uri = first.clone();
        changed_uri.documents[0].source_uri = "https://different.example/source".to_owned();
        assert_ne!(first.sha256().unwrap(), changed_uri.sha256().unwrap());

        let mut changed_license = first.clone();
        changed_license.documents[0].license_reference = "CC0-1.0".to_owned();
        assert_ne!(first.sha256().unwrap(), changed_license.sha256().unwrap());

        let mut changed_checksum = first.clone();
        changed_checksum.documents[0].sha256 = [9; 32];
        assert_ne!(first.sha256().unwrap(), changed_checksum.sha256().unwrap());
    }

    #[test]
    fn manifest_document_count_limit_is_enforced_before_file_access() {
        let records = (0..=super::MAX_SOURCE_DOCUMENTS)
            .map(|index| record(&format!("doc-{index:04}"), "not-present.txt", b"unused"))
            .collect();
        let source_manifest = manifest(records);
        assert_eq!(
            source_manifest.sha256(),
            Err(CorpusIoError::TooManyDocuments)
        );
    }

    #[test]
    fn per_document_size_limit_is_checked_before_reading() {
        let root = TempCorpus::new();
        let name = "oversized.bin";
        let file = fs::File::create(root.0.join(name)).unwrap();
        file.set_len(super::MAX_SOURCE_DOCUMENT_BYTES + 1).unwrap();
        let source_manifest = manifest(vec![record("large", name, b"unused")]);

        assert_eq!(
            load_corpus_documents(&root.0, &source_manifest),
            Err(CorpusIoError::DocumentTooLarge)
        );
    }

    #[test]
    fn aggregate_corpus_byte_limit_is_checked_before_reading_files() {
        let root = TempCorpus::new();
        let file_size = 12 * 1024 * 1024u64;
        let mut records = Vec::new();
        for index in 0..3 {
            let name = format!("sparse-{index}.bin");
            let file = fs::File::create(root.0.join(&name)).unwrap();
            file.set_len(file_size).unwrap();
            records.push(CorpusSourceRecord {
                document_id: format!("doc-{index}"),
                relative_path: name,
                source_uri: format!("https://example.invalid/doc-{index}"),
                license_reference: "CC0-1.0".to_owned(),
                sha256: [0; 32],
            });
        }
        assert_eq!(
            load_corpus_documents(&root.0, &manifest(records)),
            Err(CorpusIoError::CorpusTooLarge)
        );
    }

    #[test]
    fn duplicate_document_ids_are_rejected() {
        let root = TempCorpus::new();
        root.write("one.txt", b"one");
        root.write("two.txt", b"two");
        let error = load_corpus_documents(
            &root.0,
            &manifest(vec![
                record("duplicate", "one.txt", b"one"),
                record("duplicate", "two.txt", b"two"),
            ]),
        )
        .unwrap_err();

        assert_eq!(error, CorpusIoError::DuplicateDocumentId);
    }

    #[test]
    fn reviewed_file_backed_training_binds_source_manifest_and_curator_record() {
        use crate::data::{
            audit_near_duplicate_documents, CorpusBuildConfig, NearDuplicateConfig,
            NearDuplicateResolution, NearDuplicateReview, NearDuplicateReviewDecision,
        };

        let root = TempCorpus::new();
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
            let path = format!("{document_id}.txt");
            root.write(&path, text.as_bytes());
            records.push(record(document_id, &path, text.as_bytes()));
        }
        let source_manifest = manifest(records);
        let source_digest = source_manifest.sha256().unwrap();
        let documents = load_corpus_documents(&root.0, &source_manifest).unwrap();
        let review_config = NearDuplicateConfig {
            shingle_size: 3,
            threshold_ppm: 800_000,
        };
        let report = audit_near_duplicate_documents(&documents, review_config).unwrap();
        assert_eq!(report.candidates.len(), 1);
        let pair = &report.candidates[0];
        let review = NearDuplicateReview {
            audit_sha256: report.audit_sha256,
            reviewer_id: "curator-test-02".to_owned(),
            record_id: "file-review-fixture-001".to_owned(),
            decisions: vec![NearDuplicateReviewDecision {
                document_id_a: pair.document_id_a.clone(),
                document_id_b: pair.document_id_b.clone(),
                resolution: NearDuplicateResolution::QuarantineDocument {
                    document_id: "b-copy".to_owned(),
                },
                rationale: "Near duplicate confirmed by exact source comparison.".to_owned(),
            }],
        };
        let review_digest = review.sha256().unwrap();

        let dataset = load_reviewed_training_dataset(
            &root.0,
            &source_manifest,
            CorpusBuildConfig {
                corpus_id: source_manifest.corpus_id.clone(),
                corpus_license: source_manifest.corpus_license.clone(),
                split_seed: 17,
                context_length: 16,
            },
            review_config,
            &review,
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
        let run_manifest = dataset.run_manifest(2, false, 19).unwrap();
        assert_eq!(run_manifest.source_manifest_sha256, source_digest);
        assert_eq!(run_manifest.curation_review_sha256, review_digest);
    }

    #[test]
    fn reviewed_file_backed_loader_rejects_a_review_from_another_audit_configuration() {
        use crate::data::{
            audit_near_duplicate_documents, CorpusBuildConfig, NearDuplicateConfig,
            NearDuplicateReview,
        };

        let root = TempCorpus::new();
        let values = [
            ("a", "one useful assistant generates careful software tests"),
            ("b", "one useful assistant generates careful software tools"),
            ("c", "astronomy planets galaxies moons and distant stars"),
            ("d", "garden plants flowers trees and seasonal seeds"),
        ];
        let mut records = Vec::new();
        for (document_id, text) in values {
            let path = format!("{document_id}.txt");
            root.write(&path, text.as_bytes());
            records.push(record(document_id, &path, text.as_bytes()));
        }
        let source_manifest = manifest(records);
        let documents = load_corpus_documents(&root.0, &source_manifest).unwrap();
        let original_config = NearDuplicateConfig {
            shingle_size: 3,
            threshold_ppm: 800_000,
        };
        let report = audit_near_duplicate_documents(&documents, original_config).unwrap();
        let review = NearDuplicateReview {
            audit_sha256: report.audit_sha256,
            reviewer_id: "curator-test-03".to_owned(),
            record_id: "file-review-fixture-002".to_owned(),
            decisions: Vec::new(),
        };

        assert!(load_reviewed_training_dataset(
            &root.0,
            &source_manifest,
            CorpusBuildConfig {
                corpus_id: source_manifest.corpus_id.clone(),
                corpus_license: source_manifest.corpus_license.clone(),
                split_seed: 17,
                context_length: 16,
            },
            NearDuplicateConfig {
                shingle_size: 4,
                threshold_ppm: 800_000,
            },
            &review,
        )
        .is_err());
    }
}
