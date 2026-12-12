use sakura_core::{
    InMemoryStructuredLogSink, LogLevel, RuntimeConfig, StructuredLogRecord, StructuredLogSink,
    StructuredLogValue,
};

#[test]
fn structured_log_record_contains_only_typed_non_text_fields() {
    let record = StructuredLogRecord::new(LogLevel::Info, "worker.completed")
        .with_field("duration_ms", StructuredLogValue::Unsigned(42))
        .with_field("cache_hit", StructuredLogValue::Boolean(true));

    assert_eq!(record.level(), LogLevel::Info);
    assert_eq!(record.event_code(), "worker.completed");
    assert_eq!(record.fields().len(), 2);
    assert_eq!(record.fields()[0].key(), "duration_ms");
    assert_eq!(
        record.fields()[0].value(),
        StructuredLogValue::Unsigned(42)
    );
}

#[test]
fn structured_log_sink_receives_records_without_payload_strings() {
    let mut sink = InMemoryStructuredLogSink::default();
    let record = StructuredLogRecord::new(LogLevel::Warn, "runtime.queue_full")
        .with_field("queue_depth", StructuredLogValue::Unsigned(8));

    sink.emit(record);

    assert_eq!(sink.records().len(), 1);
    assert_eq!(sink.records()[0].event_code(), "runtime.queue_full");
}

#[test]
fn configured_log_level_filters_lower_severity_records() {
    let config = RuntimeConfig {
        log_level: LogLevel::Warn,
        ..RuntimeConfig::default()
    };
    let mut sink = InMemoryStructuredLogSink::default();

    assert!(!sakura_core::emit_structured_log(
        &config,
        &mut sink,
        StructuredLogRecord::new(LogLevel::Info, "worker.started"),
    ));
    assert!(sakura_core::emit_structured_log(
        &config,
        &mut sink,
        StructuredLogRecord::new(LogLevel::Error, "worker.failed"),
    ));
    assert_eq!(sink.records().len(), 1);
    assert_eq!(sink.records()[0].level(), LogLevel::Error);
}

#[test]
fn log_level_order_is_error_through_trace() {
    let levels = [
        LogLevel::Error,
        LogLevel::Warn,
        LogLevel::Info,
        LogLevel::Debug,
        LogLevel::Trace,
    ];
    for (index, level) in levels.iter().enumerate() {
        assert_eq!(sakura_core::log_level_rank(*level), index as u8);
    }
}
