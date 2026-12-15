use std::io::{Read, Write};
use std::process;
use std::thread;
use std::time::Duration;

use sakura_core::{CancellationToken, ProcessWorker, Worker, WorkerRequest};

#[test]
fn subprocess_worker_fixture() {
    let Ok(mode) = std::env::var("SAKURA_PROCESS_FIXTURE") else {
        return;
    };

    match mode.as_str() {
        "echo" => {
            let mut input = String::new();
            std::io::stdin().read_to_string(&mut input).unwrap();
            let payload = input.split('|').nth(1).unwrap().trim();
            println!("SAKURA/1 OK {payload}");
            std::io::stdout().flush().unwrap();
        }
        "exit" => process::exit(7),
        "sleep" => {
            thread::sleep(Duration::from_millis(500));
            println!("SAKURA/1 OK 6f6b");
        }
        "malformed" => println!("not-a-protocol-record"),
        "remote_error" => println!("SAKURA/1 ERR remote.failure 6e6f7065"),
        "oversized" => println!("SAKURA/1 OK {}", "a".repeat(8192)),
        _ => process::exit(9),
    }
}

fn fixture(mode: &str, timeout: Duration, max_output_bytes: usize) -> ProcessWorker {
    ProcessWorker::new(
        "test.fixture",
        vec!["test.echo".to_owned()],
        std::env::current_exe().unwrap(),
        vec![
            "--exact".to_owned(),
            "subprocess_worker_fixture".to_owned(),
            "--nocapture".to_owned(),
        ],
        timeout,
        max_output_bytes,
    )
    .with_env("SAKURA_PROCESS_FIXTURE", mode)
}

#[test]
fn subprocess_worker_round_trips_utf8_and_delimiter_data() {
    let mut worker = fixture("echo", Duration::from_secs(3), 4096);
    let output = worker
        .execute(WorkerRequest::new("test.echo", "hello | Sakura 🌸"))
        .unwrap();
    assert_eq!(output, "hello | Sakura 🌸");
}

#[test]
fn subprocess_worker_maps_nonzero_exit_to_typed_failure() {
    let mut worker = fixture("exit", Duration::from_secs(3), 4096);
    let failure = worker
        .execute(WorkerRequest::new("test.echo", "ignored"))
        .unwrap_err();
    assert_eq!(failure.code(), "worker_process.nonzero_exit");
}

#[test]
fn subprocess_worker_enforces_wall_clock_timeout() {
    let mut worker = fixture("sleep", Duration::from_millis(50), 4096);
    let failure = worker
        .execute(WorkerRequest::new("test.echo", "ignored"))
        .unwrap_err();
    assert_eq!(failure.code(), "worker_process.timeout");
}

#[test]
fn subprocess_worker_rejects_malformed_protocol_output() {
    let mut worker = fixture("malformed", Duration::from_secs(3), 4096);
    let failure = worker
        .execute(WorkerRequest::new("test.echo", "ignored"))
        .unwrap_err();
    assert_eq!(failure.code(), "worker_process.invalid_protocol");
}

#[test]
fn subprocess_worker_enforces_stdout_size_limit() {
    let mut worker = fixture("oversized", Duration::from_secs(3), 128);
    let failure = worker
        .execute(WorkerRequest::new("test.echo", "ignored"))
        .unwrap_err();
    assert_eq!(failure.code(), "worker_process.output_too_large");
}

#[test]
fn subprocess_worker_maps_remote_error_records_to_typed_failure() {
    let mut worker = fixture("remote_error", Duration::from_secs(3), 4096);
    let failure = worker
        .execute(WorkerRequest::new("test.echo", "ignored"))
        .unwrap_err();
    assert_eq!(failure.code(), "worker_process.remote_failure");
    assert_eq!(failure.message(), "nope");
}

#[test]
fn subprocess_worker_rejects_undeclared_capabilities_before_spawning() {
    let mut worker = fixture("echo", Duration::from_secs(3), 4096);
    let failure = worker
        .execute(WorkerRequest::new("test.other", "ignored"))
        .unwrap_err();
    assert_eq!(failure.code(), "worker_process.capability_mismatch");
}

#[test]
fn subprocess_worker_reports_missing_executable() {
    let mut worker = ProcessWorker::new(
        "missing",
        vec!["test.echo".to_owned()],
        "/definitely/not/a/real/sakura-worker",
        Vec::new(),
        Duration::from_secs(1),
        4096,
    );
    let failure = worker
        .execute(WorkerRequest::new("test.echo", "ignored"))
        .unwrap_err();
    assert_eq!(failure.code(), "worker_process.spawn_failed");
}

#[test]
fn subprocess_worker_rejects_input_over_configured_limit_before_spawning() {
    let mut worker = fixture("echo", Duration::from_secs(3), 4096).with_max_request_bytes(16);

    let failure = worker
        .execute(WorkerRequest::new("test.echo", "0123456789"))
        .unwrap_err();

    assert_eq!(failure.code(), "worker_process.input_too_large");
}


#[test]
fn subprocess_worker_terminates_when_cancellation_is_requested() {
    let cancellation = CancellationToken::new();
    let worker_cancellation = cancellation.clone();
    let execution = thread::spawn(move || {
        let mut worker = fixture("sleep", Duration::from_secs(3), 4096);
        let mut consume_step = || Ok(());
        worker.execute_with_step_budget_and_cancellation(
            WorkerRequest::new("test.echo", "ignored"),
            &mut consume_step,
            &worker_cancellation,
        )
    });

    thread::sleep(Duration::from_millis(50));
    cancellation.cancel();

    let failure = execution.join().unwrap().unwrap_err();
    assert_eq!(failure.code(), "executor.cancelled");
    assert!(cancellation.is_cancelled());
}
