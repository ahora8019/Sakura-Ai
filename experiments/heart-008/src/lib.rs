//! HEART-008 versioned independent sequence benchmark data generator.

use std::collections::HashSet;

pub const GENERATOR_VERSION: &str = "heart008-v1";
pub const VOCAB_SIZE: u8 = 16;
pub const MIN_SEQUENCE_LEN: usize = 3;
pub const MAX_SEQUENCE_LEN: usize = 8;
pub const OUTPUT_CLASSES: u8 = 8;
pub const TRAIN_PER_TASK: usize = 6_000;
pub const VALIDATION_PER_TASK: usize = 1_500;
pub const FINAL_TEST_PER_TASK: usize = 3_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum Task {
    ModularSum8 = 0,
    AlternatingChecksum8 = 1,
    RollingProductOffset8 = 2,
}

impl Task {
    pub const ALL: [Self; 3] = [
        Self::ModularSum8,
        Self::AlternatingChecksum8,
        Self::RollingProductOffset8,
    ];

    pub fn target(self, symbols: &[u8]) -> Result<u8, &'static str> {
        if !(MIN_SEQUENCE_LEN..=MAX_SEQUENCE_LEN).contains(&symbols.len())
            || symbols.iter().any(|&value| value >= VOCAB_SIZE)
        {
            return Err("invalid sequence");
        }
        let value = match self {
            Self::ModularSum8 => symbols.iter().map(|&v| u16::from(v)).sum::<u16>() % 8,
            Self::AlternatingChecksum8 => symbols.iter().enumerate().fold(0i32, |acc, (i, &v)| {
                if i % 2 == 0 { acc + i32::from(v) } else { acc - i32::from(v) }
            }).rem_euclid(8) as u16,
            Self::RollingProductOffset8 => {
                let mut state = 1u16;
                for (i, &value) in symbols.iter().enumerate() {
                    state = (state * (u16::from(value) + 1) + i as u16) % 8;
                }
                state
            }
        };
        Ok(value as u8)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Example {
    pub sample_id: u64,
    pub task: Task,
    pub symbols: Vec<u8>,
    pub target: u8,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Partition {
    pub train: Vec<Example>,
    pub validation: Vec<Example>,
    pub final_test: Vec<Example>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PartitionManifest {
    pub generator_version: &'static str,
    pub train_count: usize,
    pub validation_count: usize,
    pub final_test_count: usize,
    pub train_digest: u64,
    pub validation_digest: u64,
    pub final_test_digest: u64,
    pub cross_partition_duplicates: usize,
    pub task_length_histograms: [[usize; MAX_SEQUENCE_LEN + 1]; 3],
}

#[derive(Debug, Clone, Copy)]
struct SplitSpec {
    count: usize,
    id_base: u64,
    seed: u64,
}

const PARTITION_SEED: u64 = 0xD1B5_4A32_D192_ED03;
const TASK_ID_STRIDE: u64 = 1_000_000;
const PARTITION_NAMESPACE_STRIDE: u64 = 10_000_000;

pub fn generate_partition(seed: u64) -> Result<(Partition, PartitionManifest), &'static str> {
    let mut seen: HashSet<(Task, Vec<u8>)> = HashSet::new();
    generate_partition_with_seen(seed, 0, &mut seen)
}

pub fn generate_disjoint_partitions(
    seeds: &[u64],
) -> Result<Vec<(Partition, PartitionManifest)>, &'static str> {
    if seeds.is_empty() {
        return Err("at least one partition seed is required");
    }
    let mut seen: HashSet<(Task, Vec<u8>)> = HashSet::new();
    let mut partitions = Vec::with_capacity(seeds.len());
    for (index, &seed) in seeds.iter().enumerate() {
        let namespace_index = u64::try_from(index).map_err(|_| "too many partitions")?;
        let namespace_offset = namespace_index
            .checked_mul(PARTITION_NAMESPACE_STRIDE)
            .ok_or("too many partitions")?;
        if namespace_offset.checked_add(3_000_000).is_none() {
            return Err("too many partitions");
        }
        partitions.push(generate_partition_with_seen(seed, namespace_offset, &mut seen)?);
    }
    Ok(partitions)
}

fn generate_partition_with_seen(
    seed: u64,
    namespace_offset: u64,
    seen: &mut HashSet<(Task, Vec<u8>)>,
) -> Result<(Partition, PartitionManifest), &'static str> {
    let mut partition = Partition { train: Vec::new(), validation: Vec::new(), final_test: Vec::new() };
    let mut partition_seen: HashSet<(Task, Vec<u8>)> = HashSet::new();
    let mut histograms = [[0usize; MAX_SEQUENCE_LEN + 1]; 3];

    for task in Task::ALL {
        let task_index = task as usize;
        let specs = [
            SplitSpec { count: TRAIN_PER_TASK, id_base: 0, seed: seed ^ PARTITION_SEED ^ (task_index as u64 * 0x9E37_79B9) },
            SplitSpec { count: VALIDATION_PER_TASK, id_base: 100_000, seed: seed ^ PARTITION_SEED.rotate_left(13) ^ (task_index as u64 * 0xA076_1D64) },
            SplitSpec { count: FINAL_TEST_PER_TASK, id_base: 200_000, seed: seed ^ PARTITION_SEED.rotate_left(29) ^ (task_index as u64 * 0xE703_7ED1) },
        ];
        for (split_index, spec) in specs.into_iter().enumerate() {
            let destination = match split_index {
                0 => &mut partition.train,
                1 => &mut partition.validation,
                _ => &mut partition.final_test,
            };
            let mut rng = SplitMix64::new(spec.seed);
            let per_length = spec.count / (MAX_SEQUENCE_LEN - MIN_SEQUENCE_LEN + 1);
            let remainder = spec.count % (MAX_SEQUENCE_LEN - MIN_SEQUENCE_LEN + 1);
            let mut local_index = 0usize;
            for (length, histogram_count) in histograms[task_index]
                .iter_mut()
                .enumerate()
                .take(MAX_SEQUENCE_LEN + 1)
                .skip(MIN_SEQUENCE_LEN)
            {
                let quota = per_length + if length - MIN_SEQUENCE_LEN < remainder { 1 } else { 0 };
                let mut accepted = 0usize;
                let mut attempts = 0usize;
                while accepted < quota {
                    attempts += 1;
                    if attempts > quota.saturating_mul(100) + 10_000 {
                        return Err("unable to generate enough unique sequences");
                    }
                    let symbols: Vec<u8> = (0..length).map(|_| (rng.next() % u64::from(VOCAB_SIZE)) as u8).collect();
                    let key = (task, symbols.clone());
                    if !partition_seen.insert(key.clone()) { continue; }
                    if split_index < 2 && !seen.insert(key) { continue; }
                    let target = task.target(&symbols)?;
                    let sample_id = namespace_offset + task_index as u64 * TASK_ID_STRIDE + spec.id_base + local_index as u64;
                    destination.push(Example { sample_id, task, symbols, target });
                    *histogram_count += 1;
                    local_index += 1;
                    accepted += 1;
                }
            }
        }
    }

    let train_digest = digest(&partition.train);
    let validation_digest = digest(&partition.validation);
    let final_test_digest = digest(&partition.final_test);
    let manifest = PartitionManifest {
        generator_version: GENERATOR_VERSION,
        train_count: partition.train.len(),
        validation_count: partition.validation.len(),
        final_test_count: partition.final_test.len(),
        train_digest,
        validation_digest,
        final_test_digest,
        cross_partition_duplicates: 0,
        task_length_histograms: histograms,
    };
    Ok((partition, manifest))
}

fn digest(rows: &[Example]) -> u64 {
    let mut hash = 0xcbf2_9ce4_8422_2325u64;
    for row in rows {
        for byte in row.sample_id.to_le_bytes()
            .into_iter()
            .chain([row.task as u8])
            .chain([row.symbols.len() as u8])
            .chain(row.symbols.iter().copied())
            .chain([row.target])
        {
            hash ^= u64::from(byte);
            hash = hash.wrapping_mul(0x0000_0100_0000_01B3);
        }
    }
    hash
}

struct SplitMix64(u64);
impl SplitMix64 {
    fn new(seed: u64) -> Self { Self(seed) }
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn generator_is_deterministic_and_manifest_digests_match() {
        let (first, manifest) = generate_partition(20261213).unwrap();
        let (second, second_manifest) = generate_partition(20261213).unwrap();
        assert_eq!(first, second);
        assert_eq!(manifest, second_manifest);
        assert_eq!(manifest.train_digest, digest(&first.train));
        assert_eq!(manifest.validation_digest, digest(&first.validation));
        assert_eq!(manifest.final_test_digest, digest(&first.final_test));
    }

    #[test]
    fn partitions_have_expected_sizes_and_disjoint_ids() {
        let (data, manifest) = generate_partition(7).unwrap();
        assert_eq!(data.train.len(), 18_000);
        assert_eq!(data.validation.len(), 4_500);
        assert_eq!(data.final_test.len(), 9_000);
        assert_eq!(manifest.cross_partition_duplicates, 0);
        let mut ids = HashSet::new();
        for row in data.train.iter().chain(&data.validation).chain(&data.final_test) {
            assert!(ids.insert(row.sample_id));
        }
    }

    #[test]
    fn sequences_are_valid_and_unique_across_partitions_per_task() {
        let (data, _) = generate_partition(77).unwrap();
        let mut seen = HashSet::new();
        for row in data.train.iter().chain(&data.validation).chain(&data.final_test) {
            assert!((MIN_SEQUENCE_LEN..=MAX_SEQUENCE_LEN).contains(&row.symbols.len()));
            assert!(row.symbols.iter().all(|&v| v < VOCAB_SIZE));
            assert!(row.target < OUTPUT_CLASSES);
            assert!(seen.insert((row.task, row.symbols.clone())));
            assert_eq!(row.target, row.task.target(&row.symbols).unwrap());
        }
    }

    #[test]
    fn every_task_is_balanced_across_all_sequence_lengths() {
        let (_, manifest) = generate_partition(99).unwrap();
        for task_histogram in &manifest.task_length_histograms {
            for count in task_histogram.iter().take(MAX_SEQUENCE_LEN + 1).skip(MIN_SEQUENCE_LEN) {
                assert_eq!(*count, 1_750);
            }
        }
    }

    #[test]
    fn task_rules_match_hand_computed_examples() {
        assert_eq!(Task::ModularSum8.target(&[1, 2, 3]).unwrap(), 6);
        assert_eq!(Task::AlternatingChecksum8.target(&[5, 2, 4]).unwrap(), 7);
        assert_eq!(Task::RollingProductOffset8.target(&[1, 2, 3]).unwrap(), 6);
    }

    #[test]
    fn rejects_invalid_lengths_and_symbols() {
        assert!(Task::ModularSum8.target(&[1, 2]).is_err());
        assert!(Task::ModularSum8.target(&[1, 2, 16]).is_err());
    }

    #[test]
    fn independent_split_seeds_change_train_and_validation_partitions() {
        let (_, first) = generate_partition(13).unwrap();
        let (_, second) = generate_partition(77).unwrap();
        assert_ne!(first.train_digest, second.train_digest);
        assert_ne!(first.validation_digest, second.validation_digest);
    }


    #[test]
    fn disjoint_partition_group_has_no_cross_split_sequence_or_id_overlap() {
        let partitions = generate_disjoint_partitions(&[13, 77, 2027]).unwrap();
        assert_eq!(partitions.len(), 3);

        let mut ids = HashSet::new();
        let mut sequences = HashSet::new();
        for (partition, manifest) in partitions {
            assert_eq!(partition.train.len(), 18_000);
            assert_eq!(partition.validation.len(), 4_500);
            assert_eq!(partition.final_test.len(), 9_000);
            assert_eq!(manifest.cross_partition_duplicates, 0);
            let mut within_partition = HashSet::new();
            for row in partition.train.iter().chain(&partition.validation) {
                assert!(ids.insert(row.sample_id), "sample ID reused across split group");
                assert!(within_partition.insert((row.task, row.symbols.clone())), "sequence reused within train/validation");
                assert!(sequences.insert((row.task, row.symbols.clone())), "task-conditioned train/validation sequence reused across split group");
            }
            for row in &partition.final_test {
                assert!(ids.insert(row.sample_id), "sample ID reused across split group");
                assert!(within_partition.insert((row.task, row.symbols.clone())), "final-test sequence overlaps its own train/validation partition");
            }
        }
    }

}

mod model;
pub use model::{Heart008Model, Metrics, ModelError, TrainingConfig};

#[cfg(test)]
mod model_tests;
