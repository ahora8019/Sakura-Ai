use std::fs;
use std::time::{SystemTime, UNIX_EPOCH};

use sakura_core::{FileEventStore, RuntimeEvent, RuntimeEventKind};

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
fn event_store_writes_versioned_records_and_recovers_them() {
    let path = temp_path("versioned");
    {
        let mut store = FileEventStore::open(&path).unwrap();
        store.append(event(1, "task-v1", "versioned")).unwrap();
    }

    let contents = fs::read_to_string(&path).unwrap();
    assert!(contents.starts_with("1|1|task_completed|"));

    let store = FileEventStore::open(&path).unwrap();
    assert_eq!(store.events(), &[event(1, "task-v1", "versioned")]);
    fs::remove_file(path).unwrap();
}

#[test]
fn event_store_reads_legacy_records_and_appends_versioned_records() {
    let path = temp_path("legacy-mixed");
    fs::write(&path, b"1|task_completed|6c6567616379|6f6c64\\n").unwrap();

    {
        let mut store = FileEventStore::open(&path).unwrap();
        assert_eq!(store.events(), &[event(1, "legacy", "old")]);
        store.append(event(2, "new", "v1")).unwrap();
    }

    let contents = fs::read_to_string(&path).unwrap();
    let lines: Vec<&str> = contents.lines().collect();
    assert_eq!(lines.len(), 2);
    assert!(lines[0].starts_with("1|task_completed|"));
    assert!(lines[1].starts_with("1|2|task_completed|"));

    let store = FileEventStore::open(&path).unwrap();
    assert_eq!(
        store.events(),
        &[event(1, "legacy", "old"), event(2, "new", "v1")]
    );
    fs::remove_file(path).unwrap();
}

#[test]
fn event_store_fails_closed_on_unknown_record_versions() {
    let path = temp_path("future-version");
    fs::write(&path, b"99|1|task_completed|61|6f6b\\n").unwrap();

    let error = FileEventStore::open(&path).unwrap_err();
    assert_eq!(error.code(), "event_store.unsupported_version");
    fs::remove_file(path).unwrap();
}
