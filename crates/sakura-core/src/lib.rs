//! Foundational contracts and runtime primitives for Sakura AI.

pub mod agent;
pub mod authority_store;
pub mod config;
pub mod dataset;
pub mod dataset_import;
pub mod dataset_quality;
pub mod dataset_store;
pub mod event_store;
pub mod executor;
pub mod generation;
pub mod heart;
pub mod integration;
pub mod learning;
pub mod model_backend;
pub mod model_package;
pub mod policy;
pub mod process_worker;
pub mod provenance_registry;
pub mod publication;
pub mod scheduler;
pub mod session_context;
pub mod task;
pub mod tokenizer;
pub mod tool;
pub mod worker_request;

pub use agent::{
    Agent, AgentDependency, AgentDescriptor, AgentError, AgentExecutor, AgentPlan, AgentPlanGraph,
    AgentStep, AgentTask, MAX_AGENT_PLAN_STEPS,
};
pub use authority_store::{
    AuthorityStoreError, HmacReviewerAuthenticator, ReviewerAuthError, ReviewerDecisionAudit,
    ReviewerKeyResolver, ReviewerProof, SqliteAuthorityStore,
};
pub use config::{ConfigError, LogLevel, RuntimeConfig, MIN_MEMORY_BYTES};
pub use dataset::{
    training_payload_sha256, DatasetArtifact, DatasetBuilder, DatasetConfig, DatasetError,
    DatasetManifest, DatasetSplit, TrainingExample,
};
pub use dataset_import::{
    DatasetImportError, DatasetImportOptions, DatasetImporter, ProvenanceResolutionError,
    PublishedTrajectoryResolver, DATASET_IMPORT_SCHEMA_VERSION,
};
pub use dataset_quality::{
    CrossSplitCollision, DatasetQualityDecision, DatasetQualityError, DatasetQualityReport,
    DatasetQualityService, DatasetSplitQuality,
};
pub use dataset_store::{DatasetStore, DatasetStoreError, DEFAULT_MAX_JSONL_RECORD_BYTES};
pub use event_store::{EventStoreError, FileEventStore};
pub use executor::{
    EventSink, EventSinkError, InMemoryEventSink, RuntimeEvent, RuntimeEventKind, Worker,
    WorkerDescriptor, WorkerExecution, WorkerExecutor, WorkerFailure, WorkerRegistryError,
};
pub use generation::{GenerationError, GenerationResult, GenerationRunner, GenerationStopReason};
pub use heart::HeartTrainer;
pub use learning::{
    EligibilityStatus, GovernanceAssessment, GovernanceStatus, LearningError, PublishedTrajectory,
    PublishedTrajectoryError, QualityStatus, TrajectoryCandidate,
};
pub use model_backend::{ModelBackend, ModelDescriptor, ModelError, ModelOutput, ModelRunner};
pub use model_package::{
    ModelPackage, ModelPackageError, ModelPackageManifest, ModelPackageStage, VerifiedModelPackage,
};
pub use policy::{
    CapabilityPolicy, DecisionOutcome, DecisionReason, PolicyConfigurationError, PolicyDecision,
    PolicyEvaluator,
};
pub use process_worker::ProcessWorker;
pub use provenance_registry::{ProvenanceRegistry, ProvenanceRegistryError};
pub use publication::{
    EvidenceStatus, GovernanceEvidence, GovernanceEvidenceResolver, SourceAuthorityError,
    TrustedPublicationError, TrustedPublicationRequest, TrustedPublicationResult,
    TrustedPublicationService, TrustedSourceRecord, TrustedSourceResolver,
};
pub use scheduler::{Scheduler, SchedulerError};
pub use session_context::{
    SessionContext, SessionContextError, SessionTurn, TokenizedSessionContext, TokenizedTurn,
    TurnRole,
};
pub use task::{TaskError, TaskEvent, TaskRecord, TaskStatus};
pub use tokenizer::{
    sha256_hex, TokenizerBackend, TokenizerDescriptor, TokenizerError, TokenizerManifest,
    TokenizerRunner,
};

pub use tool::{
    execute_tool, PermissionScope, SideEffect, Tool, ToolContext, ToolDescriptor, ToolError,
};
pub use worker_request::WorkerRequest;
