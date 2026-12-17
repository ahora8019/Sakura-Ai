use sakura_data::corpus_io::{CorpusSourceManifest, CorpusSourceRecord};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MirrorCorpusSourceManifest {
    pub corpus_id: String,
    pub corpus_license: String,
    pub documents: Vec<MirrorCorpusSourceRecord>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MirrorCorpusSourceRecord {
    pub document_id: String,
    pub relative_path: String,
    pub source_uri: String,
    pub license_reference: String,
    pub sha256: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CorpusMetadata {
    pub corpus_id: String,
    pub corpus_license: String,
    pub document_count: usize,
    pub source_manifest_sha256: String,
    pub corpus_sha256: String,
    pub train_sample_count: usize,
    pub validation_sample_count: usize,
    pub test_sample_count: usize,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SplitManifest {
    pub split_seed: u64,
    pub context_length: usize,
    pub train_sample_count: usize,
    pub validation_sample_count: usize,
    pub test_sample_count: usize,
    pub train_sha256: String,
    pub validation_sha256: String,
    pub test_sha256: String,
}

pub fn read_source_manifest(
    path: impl AsRef<Path>,
) -> Result<CorpusSourceManifest, Box<dyn std::error::Error + Send + Sync>> {
    let bytes = fs::read(path)?;
    let mirror: MirrorCorpusSourceManifest = serde_json::from_slice(&bytes)?;
    let documents = mirror
        .documents
        .into_iter()
        .map(|record| {
            Ok(CorpusSourceRecord {
                document_id: record.document_id,
                relative_path: record.relative_path,
                source_uri: record.source_uri,
                license_reference: record.license_reference,
                sha256: decode_sha256(&record.sha256)?,
            })
        })
        .collect::<Result<Vec<_>, String>>()
        .map_err(|_| "invalid source manifest checksum encoding")?;

    Ok(CorpusSourceManifest {
        corpus_id: mirror.corpus_id,
        corpus_license: mirror.corpus_license,
        documents,
    })
}

pub fn encode_sha256(digest: &[u8; 32]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut encoded = String::with_capacity(64);
    for byte in digest {
        encoded.push(HEX[(byte >> 4) as usize] as char);
        encoded.push(HEX[(byte & 0x0f) as usize] as char);
    }
    encoded
}

fn decode_sha256(value: &str) -> Result<[u8; 32], String> {
    if value.len() != 64 || !value.is_ascii() {
        return Err("invalid checksum".to_owned());
    }
    let mut digest = [0_u8; 32];
    for (index, pair) in value.as_bytes().as_chunks::<2>().0.iter().enumerate() {
        let high = hex_nibble(pair[0]).ok_or_else(|| "invalid checksum".to_owned())?;
        let low = hex_nibble(pair[1]).ok_or_else(|| "invalid checksum".to_owned())?;
        digest[index] = (high << 4) | low;
    }
    Ok(digest)
}

fn hex_nibble(value: u8) -> Option<u8> {
    match value {
        b'0'..=b'9' => Some(value - b'0'),
        b'a'..=b'f' => Some(value - b'a' + 10),
        b'A'..=b'F' => Some(value - b'A' + 10),
        _ => None,
    }
}
