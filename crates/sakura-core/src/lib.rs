//! Foundational contracts and runtime primitives for Sakura AI.

pub mod config;
pub mod policy;
#[allow(clippy::unnecessary_map_or)]
pub mod scheduler;
pub mod task;
pub mod tool;
pub mod worker_request;

pub use config::{ConfigError, LogLevel, RuntimeConfig, MIN_MEMORY_BYTES};
pub use policy::{
    CapabilityPolicy, DecisionOutcome, DecisionReason, PolicyConfigurationError, PolicyDecision,
    PolicyEvaluator,
};
pub use scheduler::{Scheduler, SchedulerError};
pub use task::{TaskError, TaskEvent, TaskRecord, TaskStatus};
pub use tool::{
    execute_tool, PermissionScope, SideEffect, Tool, ToolContext, ToolDescriptor, ToolError,
};
pub use worker_request::WorkerRequest;
