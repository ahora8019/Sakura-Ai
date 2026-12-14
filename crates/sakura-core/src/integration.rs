//! Versioned contracts shared by Core, model, tools, memory, and adapters.

use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc,
};

use serde::{Deserialize, Serialize};

/// Major/minor version of a cross-component contract.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ContractVersion {
    pub major: u16,
    pub minor: u16,
}

impl ContractVersion {
    #[must_use]
    pub const fn new(major: u16, minor: u16) -> Self {
        Self { major, minor }
    }

    /// Whether this version falls within an explicitly supported inclusive range.
    #[must_use]
    pub const fn is_compatible_with(self, minimum: Self, maximum: Self) -> bool {
        self.major == minimum.major
            && self.major == maximum.major
            && self.minor >= minimum.minor
            && self.minor <= maximum.minor
    }
}

/// Stable, validated identity for a runtime component.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct ComponentId(String);

impl ComponentId {
    pub fn new(value: impl Into<String>) -> Result<Self, BoundaryError> {
        let value = value.into();
        if value.trim().is_empty() || value.len() > 128 {
            return Err(BoundaryError::new(
                BoundaryErrorCode::InvalidInput,
                "component identity must contain 1..=128 bytes",
                false,
            ));
        }
        Ok(Self(value))
    }

    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }

    #[must_use]
    pub fn is_valid(&self) -> bool {
        !self.0.trim().is_empty() && self.0.len() <= 128
    }
}

/// Explicit upper bounds for one operation. Zero means no capacity is granted.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct BudgetLimits {
    pub max_input_bytes: u64,
    pub max_context_tokens: u64,
    pub max_output_tokens: u64,
    pub max_actions: u64,
    pub max_wall_time_ms: u64,
    pub max_memory_bytes: u64,
}

impl BudgetLimits {
    /// A child may reduce, but never increase, any parent limit.
    #[must_use]
    pub const fn is_within(&self, parent: &Self) -> bool {
        self.max_input_bytes <= parent.max_input_bytes
            && self.max_context_tokens <= parent.max_context_tokens
            && self.max_output_tokens <= parent.max_output_tokens
            && self.max_actions <= parent.max_actions
            && self.max_wall_time_ms <= parent.max_wall_time_ms
            && self.max_memory_bytes <= parent.max_memory_bytes
    }
}

/// A request crossing a Sakura component boundary.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RequestEnvelope<T> {
    pub contract_version: ContractVersion,
    pub request_id: String,
    pub session_id: String,
    pub trace_id: String,
    pub parent_request_id: Option<String>,
    pub source_component: ComponentId,
    pub target_component: ComponentId,
    pub capability_id: String,
    pub deadline_unix_ms: Option<u64>,
    pub budget: BudgetLimits,
    pub payload: T,
}

impl<T> RequestEnvelope<T> {
    /// Validate required identity fields before dispatching the payload.
    pub fn validate(&self) -> Result<(), BoundaryError> {
        if self.contract_version.major == 0
            || !self.source_component.is_valid()
            || !self.target_component.is_valid()
            || self.request_id.trim().is_empty()
            || self.session_id.trim().is_empty()
            || self.trace_id.trim().is_empty()
            || self.capability_id.trim().is_empty()
        {
            return Err(BoundaryError::new(
                BoundaryErrorCode::InvalidInput,
                "request identity, capability, and non-zero major version are required",
                false,
            ));
        }
        if self.request_id.len() > 128
            || self.session_id.len() > 128
            || self.trace_id.len() > 128
            || self.capability_id.len() > 128
            || self
                .parent_request_id
                .as_ref()
                .is_some_and(|id| id.trim().is_empty() || id.len() > 128)
        {
            return Err(BoundaryError::new(
                BoundaryErrorCode::InvalidInput,
                "request identifiers must contain 1..=128 bytes",
                false,
            ));
        }
        Ok(())
    }

    /// Reject a request unless its version falls in the target component's declared range.
    pub fn validate_version(
        &self,
        minimum: ContractVersion,
        maximum: ContractVersion,
    ) -> Result<(), BoundaryError> {
        if self.contract_version.is_compatible_with(minimum, maximum) {
            Ok(())
        } else {
            Err(BoundaryError::new(
                BoundaryErrorCode::UnsupportedVersion,
                "request contract version is not supported",
                false,
            ))
        }
    }

    /// Deterministic deadline check; callers supply the current wall-clock time.
    pub fn check_deadline(&self, now_unix_ms: u64) -> Result<(), BoundaryError> {
        if self
            .deadline_unix_ms
            .is_some_and(|deadline| now_unix_ms >= deadline)
        {
            Err(BoundaryError::new(
                BoundaryErrorCode::DeadlineExceeded,
                "request deadline has expired",
                false,
            ))
        } else {
            Ok(())
        }
    }

    /// Build a child request while preserving session/trace correlation.
    pub fn child<U>(
        &self,
        request_id: impl Into<String>,
        source_component: ComponentId,
        target_component: ComponentId,
        capability_id: impl Into<String>,
        budget: BudgetLimits,
        payload: U,
    ) -> Result<RequestEnvelope<U>, BoundaryError> {
        if !budget.is_within(&self.budget) {
            return Err(BoundaryError::new(
                BoundaryErrorCode::ResourceExhausted,
                "child budget exceeds parent budget",
                false,
            ));
        }
        let child = RequestEnvelope {
            contract_version: self.contract_version,
            request_id: request_id.into(),
            session_id: self.session_id.clone(),
            trace_id: self.trace_id.clone(),
            parent_request_id: Some(self.request_id.clone()),
            source_component,
            target_component,
            capability_id: capability_id.into(),
            deadline_unix_ms: self.deadline_unix_ms,
            budget,
            payload,
        };
        child.validate()?;
        Ok(child)
    }
}

/// Stable machine-readable failure categories for component boundaries.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BoundaryErrorCode {
    InvalidInput,
    UnsupportedVersion,
    PolicyDenied,
    ConfirmationRequired,
    MissingCapability,
    ResourceExhausted,
    DeadlineExceeded,
    Cancelled,
    AdapterFailure,
    IntegrityFailure,
}

impl BoundaryErrorCode {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::InvalidInput => "invalid_input",
            Self::UnsupportedVersion => "unsupported_version",
            Self::PolicyDenied => "policy_denied",
            Self::ConfirmationRequired => "confirmation_required",
            Self::MissingCapability => "missing_capability",
            Self::ResourceExhausted => "resource_exhausted",
            Self::DeadlineExceeded => "deadline_exceeded",
            Self::Cancelled => "cancelled",
            Self::AdapterFailure => "adapter_failure",
            Self::IntegrityFailure => "integrity_failure",
        }
    }
}

/// Bounded, serializable failure information; callers branch on `code`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BoundaryError {
    pub code: BoundaryErrorCode,
    pub diagnostic: String,
    pub retryable: bool,
}

impl BoundaryError {
    #[must_use]
    pub fn new(code: BoundaryErrorCode, diagnostic: impl Into<String>, retryable: bool) -> Self {
        let mut diagnostic = diagnostic.into();
        if diagnostic.len() > 256 {
            let mut boundary = 256;
            while !diagnostic.is_char_boundary(boundary) {
                boundary -= 1;
            }
            diagnostic.truncate(boundary);
        }
        Self {
            code,
            diagnostic,
            retryable,
        }
    }
}

impl BoundaryErrorCode {
    /// Stable string form for logs and external protocols.
    #[must_use]
    pub const fn code(self) -> &'static str {
        self.as_str()
    }
}

/// Provenance fields attached to a successful component result.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Provenance {
    pub component_version: Option<String>,
    pub model_id: Option<String>,
    pub model_version: Option<String>,
    pub checkpoint_digest: Option<String>,
    pub tokenizer_digest: Option<String>,
    pub policy_version: Option<String>,
    pub capability_id: Option<String>,
    pub result_digest: Option<String>,
}

/// Correlated result of a component operation.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ResponseEnvelope<T> {
    pub contract_version: ContractVersion,
    pub request_id: String,
    pub session_id: String,
    pub trace_id: String,
    pub responding_component: ComponentId,
    pub result: Result<T, BoundaryError>,
    pub provenance: Provenance,
}

impl<T> ResponseEnvelope<T> {
    #[must_use]
    pub fn success(
        request: &RequestEnvelope<impl Sized>,
        responding_component: ComponentId,
        payload: T,
        provenance: Provenance,
    ) -> Self {
        Self {
            contract_version: request.contract_version,
            request_id: request.request_id.clone(),
            session_id: request.session_id.clone(),
            trace_id: request.trace_id.clone(),
            responding_component,
            result: Ok(payload),
            provenance,
        }
    }

    #[must_use]
    pub fn failure(
        request: &RequestEnvelope<impl Sized>,
        responding_component: ComponentId,
        error: BoundaryError,
    ) -> Self {
        Self {
            contract_version: request.contract_version,
            request_id: request.request_id.clone(),
            session_id: request.session_id.clone(),
            trace_id: request.trace_id.clone(),
            responding_component,
            result: Err(error),
            provenance: Provenance::default(),
        }
    }
}

/// Cooperative cancellation signal shared by one operation and its adapters.
#[derive(Debug, Clone, Default)]
pub struct CancellationToken(Arc<AtomicBool>);

impl CancellationToken {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    pub fn cancel(&self) {
        self.0.store(true, Ordering::Release);
    }

    #[must_use]
    pub fn is_cancelled(&self) -> bool {
        self.0.load(Ordering::Acquire)
    }

    pub fn check(&self) -> Result<(), BoundaryError> {
        if self.is_cancelled() {
            Err(BoundaryError::new(
                BoundaryErrorCode::Cancelled,
                "operation was cancelled",
                false,
            ))
        } else {
            Ok(())
        }
    }
}

/// Confirmation is bound to the exact request and action digest.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ConfirmationBinding {
    pub request_id: String,
    pub action_digest: String,
}

impl ConfirmationBinding {
    pub fn validate_for(&self, request_id: &str, action_digest: &str) -> Result<(), BoundaryError> {
        if self.request_id != request_id || self.action_digest != action_digest {
            return Err(BoundaryError::new(
                BoundaryErrorCode::PolicyDenied,
                "confirmation does not match the requested action",
                false,
            ));
        }
        Ok(())
    }
}
