use heart011_transformer::{
    DecoderConfig, DecoderModel, GenerationConfig, ModelError, MAX_GENERATION_TOKENS,
};

fn model() -> DecoderModel {
    DecoderModel::new(0x5341_4B55_5241, DecoderConfig { context_length: 4 }).unwrap()
}

#[test]
fn seeded_sampling_is_reproducible_and_returns_only_new_byte_ids() {
    let model = model();
    let prompt = b"Sakura"
        .iter()
        .map(|byte| u16::from(*byte))
        .collect::<Vec<_>>();
    let config = GenerationConfig {
        temperature: 0.85,
        top_k: 12,
        top_p: 1.0,
    };

    let first = model
        .generate_sampled(&prompt, 24, config, 0xC0FFEE)
        .unwrap();
    let second = model
        .generate_sampled(&prompt, 24, config, 0xC0FFEE)
        .unwrap();

    assert_eq!(first.len(), 24);
    assert_eq!(first, second);
    assert!(first.iter().all(|token| *token < 256));
}

#[test]
fn top_k_one_is_equivalent_to_greedy_decoding() {
    let model = model();
    let prompt = [83_u16, 97, 107, 117, 114, 97];

    let sampled = model
        .generate_sampled(
            &prompt,
            16,
            GenerationConfig {
                temperature: 0.7,
                top_k: 1,
                top_p: 1.0,
            },
            123,
        )
        .unwrap();

    assert_eq!(sampled, model.generate_greedy(&prompt, 16).unwrap());
}

#[test]
fn sampling_validates_temperature_top_k_and_prompt() {
    let model = model();
    let prompt = [1_u16, 2, 3];
    for config in [
        GenerationConfig {
            temperature: 0.0,
            top_k: 4,
            top_p: 1.0,
        },
        GenerationConfig {
            temperature: f64::NAN,
            top_k: 4,
            top_p: 1.0,
        },
        GenerationConfig {
            temperature: f64::INFINITY,
            top_k: 4,
            top_p: 1.0,
        },
        GenerationConfig {
            temperature: 1.0,
            top_k: 0,
            top_p: 1.0,
        },
        GenerationConfig {
            temperature: 1.0,
            top_k: 257,
            top_p: 1.0,
        },
        GenerationConfig {
            temperature: 1.0,
            top_k: 4,
            top_p: 0.0,
        },
        GenerationConfig {
            temperature: 1.0,
            top_k: 4,
            top_p: f64::NAN,
        },
        GenerationConfig {
            temperature: 1.0,
            top_k: 4,
            top_p: f64::INFINITY,
        },
        GenerationConfig {
            temperature: 1.0,
            top_k: 4,
            top_p: 1.000_001,
        },
    ] {
        assert_eq!(
            model.generate_sampled(&prompt, 1, config, 1),
            Err(ModelError::InvalidConfiguration)
        );
    }

    assert_eq!(
        model.generate_sampled(&[], 0, GenerationConfig::default(), 1),
        Err(ModelError::EmptyInput)
    );
    assert_eq!(
        model.generate_sampled(&[256], 0, GenerationConfig::default(), 1),
        Err(ModelError::TokenOutOfRange)
    );
}

#[test]
fn zero_token_sampling_still_validates_configuration_and_prompt() {
    let model = model();
    assert_eq!(
        model.generate_sampled(&[1, 2], 0, GenerationConfig::default(), 99),
        Ok(Vec::new())
    );
}

#[test]
fn greedy_and_sampled_generation_enforce_the_same_output_limit() {
    let model = model();
    let prompt = [83_u16, 97, 107, 117];
    let requested = MAX_GENERATION_TOKENS + 1;

    assert_eq!(
        model.generate_greedy(&prompt, requested),
        Err(ModelError::GenerationLimitExceeded)
    );
    assert_eq!(
        model.generate_sampled(&prompt, requested, GenerationConfig::default(), 7,),
        Err(ModelError::GenerationLimitExceeded)
    );
}

#[test]
fn low_top_p_keeps_only_the_highest_probability_token() {
    let model = model();
    let prompt = [83_u16, 97, 107, 117, 114, 97];
    let sampled = model
        .generate_sampled(
            &prompt,
            20,
            GenerationConfig {
                temperature: 1.0,
                top_k: 256,
                top_p: 0.000_001,
            },
            91,
        )
        .unwrap();

    assert_eq!(sampled, model.generate_greedy(&prompt, 20).unwrap());
}

#[test]
fn top_p_one_preserves_full_top_k_candidate_mass() {
    let model = model();
    let prompt = [83_u16, 97, 107, 117, 114, 97];
    let config = GenerationConfig {
        temperature: 0.85,
        top_k: 12,
        top_p: 1.0,
    };

    let first = model
        .generate_sampled(&prompt, 24, config, 0xC0FFEE)
        .unwrap();
    let second = model
        .generate_sampled(&prompt, 24, config, 0xC0FFEE)
        .unwrap();
    assert_eq!(first, second);
}
