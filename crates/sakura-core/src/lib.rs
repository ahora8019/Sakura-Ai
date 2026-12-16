//! Foundational contracts and runtime primitives for Sakura AI.

pub mod agent;
pub mod config;
#[allow(clippy::manual_is_multiple_of, clippy::chunks_exact_to_as_chunks)]
pub mod event_store;
pub mod executor;
pub mod policy;
#[allow(clippy::manual_is_multiple_of, clippy::chunks_exact_to_as_chunks)]
pub mod process_worker;
#[allow(clippy::unnecessary_map_or)]
pub mod scheduler;
pub mod task;
pub mod tool;
pub mod worker_request;

pub use agent::{
    Agent, AgentDependency, AgentDescriptor, AgentError, AgentExecutor, AgentPlan, AgentPlanGraph,
    AgentStep, AgentTask, MAX_AGENT_PLAN_STEPS,
};
pub use config::{ConfigError, LogLevel, RuntimeConfig, MIN_MEMORY_BYTES};
pub use event_store::{EventStoreError, FileEventStore};
pub use executor::{
    EventSink, EventSinkError, InMemoryEventSink, RuntimeEvent, RuntimeEventKind, Worker,
    WorkerDescriptor, WorkerExecution, WorkerExecutor, WorkerFailure, WorkerRegistryError,
};
pub use policy::{
    CapabilityPolicy, DecisionOutcome, DecisionReason, PolicyConfigurationError, PolicyDecision,
    PolicyEvaluator,
};
pub use process_worker::ProcessWorker;
pub use scheduler::{Scheduler, SchedulerError};
pub use task::{TaskError, TaskEvent, TaskRecord, TaskStatus};
pub use tool::{
    execute_tool, PermissionScope, SideEffect, Tool, ToolContext, ToolDescriptor, ToolError,
};
pub use worker_request::WorkerRequest;

pub mod model_backend;
pub mod session_context;
pub mod tokenizer;

pub use model_backend::{
    ModelBackend, ModelDescriptor, ModelError, ModelRunner,
};

pub use session_context::{
    SessionContext, SessionContextError, SessionTurn,
    TokenizedSessionContext, TokenizedTurn, TurnRole,
};

pub use tokenizer::{
    sha256_hex, TokenizerBackend, TokenizerDescriptor,
    TokenizerError, TokenizerManifest, TokenizerRunner,
};
