//! Append-only, crash-aware persistence for structured runtime events.
//!
//! Records use a versionless, delimiter-safe text format:
//! sequence|kind|hex(task_id UTF-8)|hex(detail UTF-8)\n
//! Hex encoding keeps arbitrary UTF-8 payloads unambiguous without dependencies.

use std::fs::OpenOptions;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

use crate::{EventSink, EventSinkError, RuntimeEvent, RuntimeEventKind};

/// A durable local event log. Every successful append is synced before returning.
#[derive(Debug)]
pub struct FileEventStore {
    path: PathBuf,
    events: Vec<RuntimeEvent>,
}

impl EventSink for FileEventStore {
    fn next_sequence(&self) -> Result<u64, EventSinkError> {
        self.events
            .last()
            .map_or(Some(1), |event| event.sequence.checked_add(1))
            .ok_or_else(|| {
                EventSinkError::new("event_sink.sequence_overflow", "event sequence overflow")
            })
    }

    fn emit(&mut self, event: RuntimeEvent) -> Result<(), EventSinkError> {
        self.append(event)
            .map_err(|error| EventSinkError::new(error.code(), error.message()))
    }
}

impl FileEventStore {
    /// Open an existing event log and validate every record, or create a new one.
    pub fn open(path: impl AsRef<Path>) -> Result<Self, EventStoreError> {
        let path = path.as_ref().to_path_buf();
        let mut file = OpenOptions::new()
            .create(true)
            .read(true)
            .append(true)
            .open(&path)
            .map_err(EventStoreError::io)?;
        let mut contents = String::new();
        file.read_to_string(&mut contents)
            .map_err(EventStoreError::io)?;

        let mut events = Vec::new();
        if !contents.is_empty() && !contents.ends_with('\n') {
            return Err(EventStoreError::corrupt(
                "event log ends with an incomplete record",
            ));
        }

        for line in contents.lines() {
            let event = decode_record(line)?;
            let expected = events
                .last()
                .map_or(Some(1), |last: &RuntimeEvent| last.sequence.checked_add(1))
                .ok_or_else(|| EventStoreError::sequence("event sequence overflow"))?;
            if event.sequence != expected {
                return Err(EventStoreError::sequence(format!(
                    "expected sequence {expected}, found {}",
                    event.sequence
                )));
            }
            events.push(event);
        }

        Ok(Self { path, events })
    }

    /// Append one event, enforcing contiguous sequence numbers and syncing it.
    pub fn append(&mut self, event: RuntimeEvent) -> Result<(), EventStoreError> {
        let expected = self
            .events
            .last()
            .map_or(Some(1), |last| last.sequence.checked_add(1))
            .ok_or_else(|| EventStoreError::sequence("event sequence overflow"))?;
        if event.sequence != expected {
            return Err(EventStoreError::sequence(format!(
                "expected sequence {expected}, found {}",
                event.sequence
            )));
        }

        let record = encode_record(&event);
        let mut file = OpenOptions::new()
            .read(true)
            .append(true)
            .open(&self.path)
            .map_err(EventStoreError::io)?;
        let original_len = file.metadata().map_err(EventStoreError::io)?.len();
        let write_result = file
            .write_all(record.as_bytes())
            .and_then(|()| file.sync_data());
        if let Err(error) = write_result {
            // Best-effort rollback prevents a failed append from poisoning recovery.
            let rollback = file.set_len(original_len).and_then(|()| file.sync_data());
            return Err(match rollback {
                Ok(()) => EventStoreError::io(error),
                Err(rollback_error) => EventStoreError::io(std::io::Error::new(
                    rollback_error.kind(),
                    format!("append failed ({error}); rollback failed ({rollback_error})"),
                )),
            });
        }

        self.events.push(event);
        Ok(())
    }

    /// Return the validated events currently present in the log.
    #[must_use]
    pub fn events(&self) -> &[RuntimeEvent] {
        &self.events
    }

    /// Return the path backing this event log.
    #[must_use]
    pub fn path(&self) -> &Path {
        &self.path
    }
}

fn encode_record(event: &RuntimeEvent) -> String {
    format!(
        "{}|{}|{}|{}\n",
        event.sequence,
        kind_name(event.kind),
        encode_hex(event.task_id.as_bytes()),
        encode_hex(event.detail.as_bytes())
    )
}

fn decode_record(line: &str) -> Result<RuntimeEvent, EventStoreError> {
    let fields: Vec<&str> = line.split('|').collect();
    if fields.len() != 4 {
        return Err(EventStoreError::corrupt("record must contain four fields"));
    }
    let sequence = fields[0]
        .parse::<u64>()
        .map_err(|_| EventStoreError::corrupt("invalid event sequence"))?;
    let kind = parse_kind(fields[1])?;
    let task_id = decode_hex(fields[2])?;
    let detail = decode_hex(fields[3])?;
    Ok(RuntimeEvent::new(sequence, task_id, kind, detail))
}

fn kind_name(kind: RuntimeEventKind) -> &'static str {
    match kind {
        RuntimeEventKind::TaskAccepted => "task_accepted",
        RuntimeEventKind::WorkerStarted => "worker_started",
        RuntimeEventKind::TaskCompleted => "task_completed",
        RuntimeEventKind::TaskFailed => "task_failed",
        RuntimeEventKind::PolicyEvaluated => "policy_evaluated",
        RuntimeEventKind::TaskAwaitingConfirmation => "task_awaiting_confirmation",
        RuntimeEventKind::TaskCancelled => "task_cancelled",
    }
}

fn parse_kind(value: &str) -> Result<RuntimeEventKind, EventStoreError> {
    match value {
        "task_accepted" => Ok(RuntimeEventKind::TaskAccepted),
        "worker_started" => Ok(RuntimeEventKind::WorkerStarted),
        "task_completed" => Ok(RuntimeEventKind::TaskCompleted),
        "task_failed" => Ok(RuntimeEventKind::TaskFailed),
        "policy_evaluated" => Ok(RuntimeEventKind::PolicyEvaluated),
        "task_awaiting_confirmation" => Ok(RuntimeEventKind::TaskAwaitingConfirmation),
        "task_cancelled" => Ok(RuntimeEventKind::TaskCancelled),
        _ => Err(EventStoreError::corrupt("unknown runtime event kind")),
    }
}

fn encode_hex(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut encoded = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        encoded.push(HEX[(byte >> 4) as usize] as char);
        encoded.push(HEX[(byte & 0x0f) as usize] as char);
    }
    encoded
}

fn decode_hex(value: &str) -> Result<String, EventStoreError> {
    if value.len() % 2 != 0 {
        return Err(EventStoreError::corrupt("hex field has odd length"));
    }
    let mut bytes = Vec::with_capacity(value.len() / 2);
    for pair in value.as_bytes().chunks_exact(2) {
        let high = hex_digit(pair[0])?;
        let low = hex_digit(pair[1])?;
        bytes.push((high << 4) | low);
    }
    String::from_utf8(bytes).map_err(|_| EventStoreError::corrupt("field is not valid UTF-8"))
}

fn hex_digit(value: u8) -> Result<u8, EventStoreError> {
    match value {
        b'0'..=b'9' => Ok(value - b'0'),
        b'a'..=b'f' => Ok(value - b'a' + 10),
        b'A'..=b'F' => Ok(value - b'A' + 10),
        _ => Err(EventStoreError::corrupt("invalid hexadecimal field")),
    }
}

/// A stable, machine-readable event-store failure.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EventStoreError {
    code: &'static str,
    message: String,
}

impl EventStoreError {
    fn io(error: std::io::Error) -> Self {
        Self {
            code: "event_store.io",
            message: error.to_string(),
        }
    }

    fn corrupt(message: impl Into<String>) -> Self {
        Self {
            code: "event_store.corrupt_record",
            message: message.into(),
        }
    }

    fn sequence(message: impl Into<String>) -> Self {
        Self {
            code: "event_store.invalid_sequence",
            message: message.into(),
        }
    }

    /// Return the stable error identifier.
    #[must_use]
    pub const fn code(&self) -> &'static str {
        self.code
    }

    /// Return the diagnostic message.
    #[must_use]
    pub fn message(&self) -> &str {
        &self.message
    }
}
