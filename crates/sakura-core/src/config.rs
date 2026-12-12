//! Validated, dependency-free runtime configuration.

/// Minimum memory budget required before a runtime can be initialized.
pub const MIN_MEMORY_BYTES: u64 = 16 * 1024 * 1024;

/// Runtime verbosity for structured event consumers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LogLevel {
    Error,
    Warn,
    Info,
    Debug,
    Trace,
}

/// Resource and workload limits for one Sakura runtime instance.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuntimeConfig {
    pub max_concurrent_tasks: usize,
    pub max_task_steps: u32,
    pub max_memory_bytes: u64,
    pub log_level: LogLevel,
}

impl RuntimeConfig {
    /// The smallest practical starting profile; callers should override limits
    /// after measuring the target machine.
    pub const MIN_MEMORY_BYTES: u64 = MIN_MEMORY_BYTES;

    /// Validate configuration before constructing runtime services.
    pub fn validate(&self) -> Result<(), ConfigError> {
        if self.max_concurrent_tasks == 0 {
            return Err(ConfigError::ZeroConcurrency);
        }
        if self.max_task_steps == 0 {
            return Err(ConfigError::ZeroStepBudget);
        }
        if self.max_memory_bytes < Self::MIN_MEMORY_BYTES {
            return Err(ConfigError::MemoryBelowMinimum {
                minimum: Self::MIN_MEMORY_BYTES,
                actual: self.max_memory_bytes,
            });
        }
        Ok(())
    }
}

impl Default for RuntimeConfig {
    fn default() -> Self {
        Self {
            max_concurrent_tasks: 2,
            max_task_steps: 1_000,
            max_memory_bytes: 256 * 1024 * 1024,
            log_level: LogLevel::Info,
        }
    }
}

/// A configuration validation failure with a stable machine-readable code.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ConfigError {
    ZeroConcurrency,
    ZeroStepBudget,
    MemoryBelowMinimum { minimum: u64, actual: u64 },
}

impl ConfigError {
    #[must_use]
    pub const fn code(&self) -> &'static str {
        match self {
            Self::ZeroConcurrency => "config.zero_concurrency",
            Self::ZeroStepBudget => "config.zero_step_budget",
            Self::MemoryBelowMinimum { .. } => "config.memory_below_minimum",
        }
    }
}

impl std::fmt::Display for ConfigError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(self.code())
    }
}

impl std::error::Error for ConfigError {}
