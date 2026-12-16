use sakura_baselines::{
    select_smoothing, BaselineKind, BigramBaseline, RandomBaseline, UnigramBaseline,
};
use sakura_data::data::TrainingSample;

fn sample(id: &str, bytes: &[u8]) -> TrainingSample {
    TrainingSample {
        document_id: id.to_owned(),
        start_byte: 0,
        tokens: bytes.iter().map(|byte| u16::from(*byte)).collect(),
    }
}

fn training() -> Vec<TrainingSample> {
    vec![sample("train-a", b"ababab"), sample("train-b", b"ababac")]
}

fn validation() -> Vec<TrainingSample> {
    vec![sample("validation-a", b"ababaa")]
}

#[test]
fn random_baseline_is_uniform_and_has_perplexity_256() {
    let model = RandomBaseline;
    assert_eq!(model.probability(0, 0), 1.0 / 256.0);
    let metrics = model.evaluate(&validation()).unwrap();
    assert_eq!(metrics.target_bytes, 5);
    assert!((metrics.perplexity - 256.0).abs() < 1e-10);
}

#[test]
fn unigram_counts_only_train_targets_and_normalizes() {
    let train = training();
    let model = UnigramBaseline::fit(&train, 0.5).unwrap();
    assert_eq!(model.counts()[b'a' as usize], 4);
    assert_eq!(model.counts()[b'b' as usize], 5);
    assert_eq!(model.counts()[b'c' as usize], 1);
    assert_eq!(model.counts().iter().sum::<u64>(), 10);
    assert!((model.probabilities().iter().sum::<f64>() - 1.0).abs() < 1e-12);
}

#[test]
fn bigram_counts_only_train_transitions_and_each_row_normalizes() {
    let model = BigramBaseline::fit(&training(), 0.25).unwrap();
    let row = model.probabilities_for_context(b'a');
    assert!((row.iter().sum::<f64>() - 1.0).abs() < 1e-12);
    assert_eq!(model.counts()[b'a' as usize][b'b' as usize], 5);
    assert_eq!(model.counts()[b'a' as usize][b'c' as usize], 1);
    assert_eq!(model.counts()[b'b' as usize][b'a' as usize], 4);
    assert_eq!(model.counts()[b'c' as usize].iter().sum::<u64>(), 0);
}

#[test]
fn additive_smoothing_assigns_nonzero_probability_to_unseen_events() {
    let unigram = UnigramBaseline::fit(&training(), 0.1).unwrap();
    assert!(unigram.probability(255) > 0.0);
    let bigram = BigramBaseline::fit(&training(), 0.1).unwrap();
    assert!(bigram.probability(b'z', 255) > 0.0);
}

#[test]
fn validation_selects_smoothing_deterministically_without_test_input() {
    for kind in [BaselineKind::Unigram, BaselineKind::Bigram] {
        let first = select_smoothing(&training(), &validation(), kind, &[1.0, 0.1, 0.5]).unwrap();
        let second = select_smoothing(&training(), &validation(), kind, &[0.5, 1.0, 0.1]).unwrap();
        assert_eq!(first, second);
    }
}

#[test]
fn smaller_alpha_wins_exact_validation_ties() {
    let train = vec![sample("train", b"aaaa")];
    let validation = vec![sample("validation", b"aaaa")];
    let selected =
        select_smoothing(&train, &validation, BaselineKind::Unigram, &[1.0, 0.1]).unwrap();
    assert_eq!(selected.alpha, 0.1);
}

#[test]
fn all_models_evaluate_the_same_next_byte_target_count() {
    let samples = validation();
    let random = RandomBaseline.evaluate(&samples).unwrap();
    let unigram = UnigramBaseline::fit(&training(), 0.5)
        .unwrap()
        .evaluate(&samples)
        .unwrap();
    let bigram = BigramBaseline::fit(&training(), 0.5)
        .unwrap()
        .evaluate(&samples)
        .unwrap();
    assert_eq!(random.target_bytes, 5);
    assert_eq!(unigram.target_bytes, random.target_bytes);
    assert_eq!(bigram.target_bytes, random.target_bytes);
}

#[test]
fn invalid_alpha_and_out_of_range_byte_tokens_are_rejected() {
    assert!(UnigramBaseline::fit(&training(), 0.0).is_err());
    let invalid = vec![TrainingSample {
        document_id: "bad".to_owned(),
        start_byte: 0,
        tokens: vec![1, 256],
    }];
    assert!(UnigramBaseline::fit(&invalid, 0.5).is_err());
}

#[test]
fn bigram_training_constructs_and_uses_the_full_transition_table() {
    let model = BigramBaseline::fit(&training(), 0.1).unwrap();

    assert_eq!(model.counts()[b'a' as usize][b'b' as usize], 5);
    assert!(model.probability(b'z', 255) > 0.0);
}
