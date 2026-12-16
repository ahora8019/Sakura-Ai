use sakura_core::{LogLevel, RuntimeConfig};

#[test]
fn default_runtime_configuration_is_valid() {
    assert!(RuntimeConfig::default().validate().is_ok());
}

#[test]
fn configuration_rejects_zero_concurrency() {
    let config = RuntimeConfig {
        max_concurrent_tasks: 0,
        ..RuntimeConfig::default()
    };
    assert_eq!(
        config.validate().unwrap_err().code(),
        "config.zero_concurrency"
    );
}

#[test]
fn configuration_rejects_zero_step_budget() {
    let config = RuntimeConfig {
        max_task_steps: 0,
        ..RuntimeConfig::default()
    };
    assert_eq!(
        config.validate().unwrap_err().code(),
        "config.zero_step_budget"
    );
}

#[test]
fn configuration_rejects_memory_below_minimum() {
    let config = RuntimeConfig {
        max_memory_bytes: RuntimeConfig::MIN_MEMORY_BYTES - 1,
        ..RuntimeConfig::default()
    };
    assert_eq!(
        config.validate().unwrap_err().code(),
        "config.memory_below_minimum"
    );
}

#[test]
fn configuration_accepts_explicit_log_level_and_valid_limits() {
    let config = RuntimeConfig {
        max_concurrent_tasks: 8,
        max_task_steps: 10_000,
        max_memory_bytes: 512 * 1024 * 1024,
        log_level: LogLevel::Debug,
    };
    assert!(config.validate().is_ok());
}
