use sakura_core::{MemoryError, Provenance, SessionMemory, SessionMemoryConfig, TurnRole};

fn config(max_turns: usize, max_total_bytes: usize, max_turn_bytes: usize) -> SessionMemoryConfig {
    SessionMemoryConfig {
        max_turns,
        max_total_bytes,
        max_turn_bytes,
    }
}

#[test]
fn memory_assigns_monotonic_sequences_and_preserves_provenance() {
    let mut memory = SessionMemory::new("session-a", config(4, 128, 64)).unwrap();
    let provenance = Provenance {
        model_id: Some("heart011.transformer".into()),
        tokenizer_digest: Some("abc123".into()),
        ..Provenance::default()
    };

    let first = memory
        .append(TurnRole::User, "سلام", Provenance::default())
        .unwrap();
    let second = memory
        .append(TurnRole::Assistant, "درود", provenance.clone())
        .unwrap();

    let snapshot = memory.snapshot();
    assert_eq!(first.sequence, 0);
    assert_eq!(second.sequence, 1);
    assert_eq!(snapshot.turns.len(), 2);
    assert_eq!(snapshot.turns[1].provenance, provenance);
    assert_eq!(snapshot.total_content_bytes, "سلام".len() + "درود".len());
}

#[test]
fn memory_evicts_oldest_turns_to_respect_count_and_byte_budgets() {
    let mut memory = SessionMemory::new("session-a", config(2, 8, 8)).unwrap();
    memory
        .append(TurnRole::User, "1234", Provenance::default())
        .unwrap();
    memory
        .append(TurnRole::Assistant, "5678", Provenance::default())
        .unwrap();

    let mutation = memory
        .append(TurnRole::User, "abcd", Provenance::default())
        .unwrap();
    let snapshot = memory.snapshot();

    assert_eq!(mutation.evicted_turns, 1);
    assert_eq!(snapshot.turns.len(), 2);
    assert_eq!(snapshot.turns[0].content, "5678");
    assert_eq!(snapshot.turns[1].content, "abcd");
    assert_eq!(snapshot.total_content_bytes, 8);
}

#[test]
fn memory_rejects_oversized_turn_without_mutating_state() {
    let mut memory = SessionMemory::new("session-a", config(3, 16, 4)).unwrap();
    memory
        .append(TurnRole::User, "ok", Provenance::default())
        .unwrap();

    assert_eq!(
        memory.append(TurnRole::Assistant, "too-long", Provenance::default()),
        Err(MemoryError::TurnTooLarge)
    );
    assert_eq!(memory.snapshot().turns.len(), 1);
    assert_eq!(memory.snapshot().total_content_bytes, 2);
}

#[test]
fn memory_clear_keeps_sequence_monotonic() {
    let mut memory = SessionMemory::new("session-a", config(3, 64, 32)).unwrap();
    let first = memory
        .append(TurnRole::User, "one", Provenance::default())
        .unwrap();
    assert_eq!(memory.clear(), 1);
    let second = memory
        .append(TurnRole::User, "two", Provenance::default())
        .unwrap();

    assert_eq!(first.sequence, 0);
    assert_eq!(second.sequence, 1);
}

#[test]
fn memory_is_session_scoped_and_validates_configuration() {
    let mut a = SessionMemory::new("session-a", config(2, 32, 16)).unwrap();
    let b = SessionMemory::new("session-b", config(2, 32, 16)).unwrap();
    a.append(TurnRole::User, "private to a", Provenance::default())
        .unwrap();

    assert!(b.snapshot().turns.is_empty());
    assert_eq!(
        SessionMemory::new(" ", config(2, 32, 16)).unwrap_err(),
        MemoryError::InvalidSessionId
    );
    assert_eq!(
        SessionMemory::new("session-c", config(0, 32, 16)).unwrap_err(),
        MemoryError::InvalidConfiguration
    );
}
