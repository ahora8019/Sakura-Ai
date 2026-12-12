//! Payload-safe, backend-neutral structured telemetry.
//!
//! This API intentionally has no string-valued fields. Prompts, tool inputs and
//! outputs, secrets, and arbitrary diagnostics belong outside this telemetry
//! contract and must never be copied into its records.

use crate::config::{LogLevel, RuntimeConfig};

/// A scalar telemetry value that cannot carry user-provided text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StructuredLogValue {
    Unsigned(u64),
    Signed(i64),
    Boolean(bool),
}

/// One allowlisted scalar field in a structured log record.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StructuredLogField {
    key: &'static str,
    value: StructuredLogValue,
}

impl StructuredLogField {
    #[must_use]
    pub const fn key(&self) -> &'static str {
        self.key
    }

    #[must_use]
    pub const fn value(&self) -> StructuredLogValue {
        self.value
    }
}

/// A structured event containing a stable code and scalar-only metadata.
///
/// Event codes and field keys are static identifiers. This record deliberately
/// cannot contain arbitrary strings or serialized request/response payloads.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StructuredLogRecord {
    level: LogLevel,
    event_code: &'static str,
    fields: Vec<StructuredLogField>,
}

impl StructuredLogRecord {
    #[must_use]
    pub fn new(level: LogLevel, event_code: &'static str) -> Self {
        Self {
            level,
            event_code,
            fields: Vec::new(),
        }
    }

    #[must_use]
    pub fn with_field(mut self, key: &'static str, value: StructuredLogValue) -> Self {
        self.fields.push(StructuredLogField { key, value });
        self
    }

    #[must_use]
    pub const fn level(&self) -> LogLevel {
        self.level
    }

    #[must_use]
    pub const fn event_code(&self) -> &'static str {
        self.event_code
    }

    #[must_use]
    pub fn fields(&self) -> &[StructuredLogField] {
        &self.fields
    }
}

/// Destination for structured telemetry records.
pub trait StructuredLogSink {
    fn emit(&mut self, record: StructuredLogRecord);
}

/// In-memory structured sink for tests and local diagnostics.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct InMemoryStructuredLogSink {
    records: Vec<StructuredLogRecord>,
}

impl InMemoryStructuredLogSink {
    #[must_use]
    pub fn records(&self) -> &[StructuredLogRecord] {
        &self.records
    }
}

impl StructuredLogSink for InMemoryStructuredLogSink {
    fn emit(&mut self, record: StructuredLogRecord) {
        self.records.push(record);
    }
}

/// Return the stable severity rank: Error=0 through Trace=4.
#[must_use]
pub const fn log_level_rank(level: LogLevel) -> u8 {
    match level {
        LogLevel::Error => 0,
        LogLevel::Warn => 1,
        LogLevel::Info => 2,
        LogLevel::Debug => 3,
        LogLevel::Trace => 4,
    }
}

/// Emit a record only when it meets the configured minimum severity.
///
/// Returns true when the sink receives the record. The function performs no
/// formatting, serialization, I/O, or payload inspection.
pub fn emit_structured_log(
    config: &RuntimeConfig,
    sink: &mut impl StructuredLogSink,
    record: StructuredLogRecord,
) -> bool {
    if log_level_rank(record.level()) > log_level_rank(config.log_level) {
        return false;
    }

    sink.emit(record);
    true
}
