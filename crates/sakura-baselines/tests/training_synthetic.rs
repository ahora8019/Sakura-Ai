use sakura_baselines::training::run_training;
use sakura_data::run_manifest::{decode_training_run_checkpoint, encode_training_run_checkpoint};
use serde_json::Value;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT_TEMP_ID: AtomicU64 = AtomicU64::new(0);

struct Fixture(PathBuf);

impl Fixture {
    fn new() -> Self {
        let id = NEXT_TEMP_ID.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!("sakura-m5d-b-{}-{id}", std::process::id()));
        fs::create_dir_all(&path).unwrap();
        Self(path)
    }

    fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

const DOCUMENTS: [(&str, &str, &str); 10] = [
    (
        "doc-00",
        "doc-00.txt",
        "36727fc3039a3a201128bb2414fea38bcf45a6bd6944d274aae62e4deff53ac1",
    ),
    (
        "doc-01",
        "doc-01.txt",
        "5bee4050401dc00abe3d6bf3cd2e3635960bfc32b3ecd592616e1ea87fa3b408",
    ),
    (
        "doc-02",
        "doc-02.txt",
        "7e3eb5caed80970ccdd6f68c871e9410988826dea5d8555f5e306aebf320f24c",
    ),
    (
        "doc-03",
        "doc-03.txt",
        "4200b73635830faead4786c95471732411669296228dfa57b1071f7b8a2d2d7e",
    ),
    (
        "doc-04",
        "doc-04.txt",
        "f62c135e52b3da32b8fcfb753160e89b10f33d386e4e0dcb30ff562bb6c3431c",
    ),
    (
        "doc-05",
        "doc-05.txt",
        "3868bfd65edda13d51ba80fea8a9de050f9e3169e392307c3777d1a3b033028e",
    ),
    (
        "doc-06",
        "doc-06.txt",
        "5538d92501cf8047ff8458b5d00e9c043139e0b0ec56a04eeda8eca3c371446a",
    ),
    (
        "doc-07",
        "doc-07.txt",
        "e2561baee491408c0c492281b5ef6a529ca4230d4966a1734840ae99ef8d396d",
    ),
    (
        "doc-08",
        "doc-08.txt",
        "d6b66ee6a921fa17bc5294183c8486fbf311fd2c5898df394f5ee3c091311329",
    ),
    (
        "doc-09",
        "doc-09.txt",
        "d5bfd654b1d3850f417a0d4381c59aa71ca8b2f81d6888d066189700366c864a",
    ),
];

fn document_text(index: usize) -> String {
    let sentence = format!(
        "Sakura synthetic document {index}: English training text. ساکورا متن آزمایشی فارسی شماره {index}. "
    );
    sentence.repeat(2)
}

fn create_corpus(root: &Path) -> PathBuf {
    let corpus_root = root.join("corpus");
    fs::create_dir_all(&corpus_root).unwrap();

    let mut records = Vec::new();
    for (id, relative_path, sha256) in DOCUMENTS {
        let index: usize = id.trim_start_matches("doc-").parse().unwrap();
        let text = document_text(index);
        fs::write(corpus_root.join(relative_path), text).unwrap();
        records.push(serde_json::json!({
            "document_id": id,
            "relative_path": relative_path,
            "source_uri": format!("https://example.invalid/{id}"),
            "license_reference": "CC-BY-4.0",
            "sha256": sha256
        }));
    }

    let manifest = serde_json::json!({
        "corpus_id": "m5d-b-synthetic-v1",
        "corpus_license": "CC-BY-4.0",
        "documents": records
    });
    let manifest_path = root.join("source-manifest.json");
    fs::write(
        &manifest_path,
        serde_json::to_vec_pretty(&manifest).unwrap(),
    )
    .unwrap();
    manifest_path
}

fn read_json(path: &Path) -> Value {
    serde_json::from_slice(&fs::read(path).unwrap()).unwrap()
}

fn run_fixture(root: &Path, output_name: &str) {
    let manifest = create_corpus(root);
    let output = root.join(output_name);
    run_training(root.join("corpus"), &manifest, &output).unwrap();
}

#[test]
fn synthetic_training_writes_private_deterministic_results_and_selects_validation_checkpoint() {
    let fixture = Fixture::new();
    run_fixture(fixture.path(), "output-a");
    run_fixture(fixture.path(), "output-b");

    let output_a = fixture.path().join("output-a");
    let output_b = fixture.path().join("output-b");
    let names = [
        "config.json",
        "corpus-metadata.json",
        "split-manifest.json",
        "baseline-results.json",
        "training-history.json",
        "final-results.json",
    ];

    for name in names {
        let first = read_json(&output_a.join(name));
        let second = read_json(&output_b.join(name));
        assert_eq!(first, second, "{name} must be deterministic");
        let serialized = fs::read_to_string(output_a.join(name)).unwrap();
        assert!(
            !serialized.contains("Sakura synthetic document 0"),
            "{name} must not contain corpus text"
        );
    }

    let checkpoint_a = fs::read(output_a.join("training-checkpoint.bin"))
        .expect("training harness must persist the selected resumable checkpoint");
    let checkpoint_b = fs::read(output_b.join("training-checkpoint.bin"))
        .expect("repeated run must persist its selected checkpoint");
    assert_eq!(
        checkpoint_a, checkpoint_b,
        "checkpoint bytes must be deterministic"
    );
    assert!(
        !checkpoint_a
            .windows(b"Sakura synthetic document 0".len())
            .any(|window| window == b"Sakura synthetic document 0"),
        "checkpoint must not contain corpus text"
    );
    let (checkpoint_model, checkpoint_trainer, checkpoint_manifest) =
        decode_training_run_checkpoint(&checkpoint_a).unwrap();
    assert_eq!(
        checkpoint_manifest.completed_steps,
        checkpoint_trainer.step()
    );
    assert_eq!(checkpoint_manifest.corpus_id, "m5d-b-synthetic-v1");
    assert_eq!(checkpoint_manifest.batch_size, 4);
    assert_eq!(
        encode_training_run_checkpoint(
            &checkpoint_model,
            &checkpoint_trainer,
            &checkpoint_manifest
        )
        .unwrap(),
        checkpoint_a
    );

    let config = read_json(&output_a.join("config.json"));
    for key in [
        "epochs",
        "batch_size",
        "learning_rate",
        "context_length",
        "seed",
        "weight_decay",
        "split_seed",
        "model_config",
    ] {
        assert!(config.get(key).is_some(), "missing config field {key}");
    }
    assert_eq!(config["epochs"], 20);
    assert_eq!(config["batch_size"], 4);
    assert_eq!(config["learning_rate"], 0.001);
    assert_eq!(config["context_length"], 32);
    assert_eq!(config["weight_decay"], 0.01);

    let split_manifest = read_json(&output_a.join("split-manifest.json"));
    for split in ["train", "validation", "test"] {
        let digest = split_manifest[format!("{split}_sha256")].as_str().unwrap();
        assert_eq!(digest.len(), 64);
        assert!(digest
            .chars()
            .all(|character| character.is_ascii_hexdigit()));
    }

    let history = read_json(&output_a.join("training-history.json"));
    let epochs = history["epochs"].as_array().unwrap();
    assert_eq!(epochs.len(), 7);
    assert_eq!(
        epochs
            .iter()
            .map(|entry| entry["epoch"].as_u64().unwrap())
            .collect::<Vec<_>>(),
        vec![0, 1, 2, 5, 10, 15, 20]
    );

    let final_results = read_json(&output_a.join("final-results.json"));
    assert!(final_results["transformer_test_perplexity"]
        .as_f64()
        .unwrap()
        .is_finite());
    assert!(final_results["best_baseline_name"].as_str().is_some());
    assert!(final_results["best_baseline_test_perplexity"]
        .as_f64()
        .unwrap()
        .is_finite());
    assert!(final_results["accepted"].is_boolean());
    assert!(final_results["best_checkpoint_epoch"].as_u64().is_some());
}
