use std::fs;
use std::time::{SystemTime, UNIX_EPOCH};

use sakura_core::{EventSink, FileEventStore, RuntimeEvent, RuntimeEventKind};

fn temp_path(label: &str) -> std::path::PathBuf {
    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    std::env::temp_dir().join(format!(
        "sakura-{label}-{}-{nonce}.events",
        std::process::id()
    ))
}

fn event(sequence: u64, task_id: &str, detail: &str) -> RuntimeEvent {
    RuntimeEvent::new(sequence, task_id, RuntimeEventKind::TaskCompleted, detail)
}

#[test]
fn event_store_persists_events_and_recovers_them_after_reopen() {
    let path = temp_path("recovery");
    {
        let mut store = FileEventStore::open(&path).unwrap();
        store.append(event(1, "task-1", "completed")).unwrap();
        store
            .append(event(2, "task-2", "output contains | and unicode 🌸"))
            .unwrap();
    }

    let store = FileEventStore::open(&path).unwrap();
    assert_eq!(
        store.events(),
        &[
            event(1, "task-1", "completed"),
            event(2, "task-2", "output contains | and unicode 🌸")
        ]
    );
    fs::remove_file(path).unwrap();
}

#[test]
fn event_store_rejects_non_monotonic_sequences_without_appending() {
    let path = temp_path("sequence");
    let mut store = FileEventStore::open(&path).unwrap();
    store.append(event(1, "task-1", "first")).unwrap();

    let error = store.append(event(3, "task-2", "gap")).unwrap_err();
    assert_eq!(error.code(), "event_store.invalid_sequence");
    assert_eq!(store.events(), &[event(1, "task-1", "first")]);
    drop(store);
    fs::remove_file(path).unwrap();
}

#[test]
fn event_store_reports_corrupt_records_instead_of_silently_truncating() {
    let path = temp_path("corrupt");
    fs::write(&path, b"1|task_completed|not-hex|broken\n").unwrap();

    let error = FileEventStore::open(&path).unwrap_err();
    assert_eq!(error.code(), "event_store.corrupt_record");
    fs::remove_file(path).unwrap();
}

#[test]
fn event_store_rejects_unknown_event_kinds() {
    let path = temp_path("kind");
    fs::write(&path, b"1|unknown|7461736b|64657461696c\n").unwrap();

    let error = FileEventStore::open(&path).unwrap_err();
    assert_eq!(error.code(), "event_store.corrupt_record");
    fs::remove_file(path).unwrap();
}

#[test]
fn event_store_rejects_sequence_gaps_during_recovery() {
    let path = temp_path("gap");
    fs::write(&path, b"1|task_completed|61|6f6b\n3|task_failed|62|6e6f\n").unwrap();

    let error = FileEventStore::open(&path).unwrap_err();
    assert_eq!(error.code(), "event_store.invalid_sequence");
    fs::remove_file(path).unwrap();
}

#[test]
fn event_store_round_trips_policy_confirmation_and_cancellation_events() {
    let path = temp_path("policy-events");
    let expected = [
        RuntimeEvent::new(
            1,
            "policy-1",
            RuntimeEventKind::PolicyEvaluated,
            "version=v1;outcome=allow;reason=authorized_and_feasible;constraints=",
        ),
        RuntimeEvent::new(
            2,
            "policy-2",
            RuntimeEventKind::TaskAwaitingConfirmation,
            "policy requires confirmation: consent_required",
        ),
        RuntimeEvent::new(
            3,
            "cancelled-1",
            RuntimeEventKind::TaskCancelled,
            "worker execution cancelled",
        ),
    ];
    {
        let mut store = FileEventStore::open(&path).unwrap();
        for event in expected.iter().cloned() {
            store.append(event).unwrap();
        }
    }
    let recovered = FileEventStore::open(&path).unwrap();
    assert_eq!(recovered.events(), &expected);
    fs::remove_file(path).unwrap();
}

#[test]
fn file_event_store_is_a_fallible_sink_and_continues_sequence_after_reopen() {
    let path = temp_path("event-sink");
    {
        let mut store = FileEventStore::open(&path).unwrap();
        assert_eq!(store.next_sequence().unwrap(), 1);
        store
            .emit(RuntimeEvent::new(
                1,
                "first",
                RuntimeEventKind::PolicyEvaluated,
                "version=v1;outcome=allow",
            ))
            .unwrap();
    }
    let mut reopened = FileEventStore::open(&path).unwrap();
    assert_eq!(reopened.next_sequence().unwrap(), 2);
    reopened
        .emit(RuntimeEvent::new(
            2,
            "second",
            RuntimeEventKind::TaskCompleted,
            "done",
        ))
        .unwrap();
    assert_eq!(reopened.events().len(), 2);
    assert_eq!(reopened.events()[1].sequence, 2);
    fs::remove_file(path).unwrap();
}
