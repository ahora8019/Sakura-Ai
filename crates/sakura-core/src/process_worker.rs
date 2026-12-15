//! Portable subprocess-backed worker execution.
//!
//! Process separation is not an OS sandbox. Callers must still constrain the
//! executable, environment, filesystem, network, and operating-system identity.

use std::collections::BTreeMap;
use std::ffi::OsString;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

use crate::{CancellationToken, Worker, WorkerDescriptor, WorkerFailure, WorkerRequest};

/// Executes one worker request in a fresh child process.
pub struct ProcessWorker {
    descriptor: WorkerDescriptor,
    program: PathBuf,
    args: Vec<OsString>,
    environment: BTreeMap<OsString, OsString>,
    timeout: Duration,
    max_output_bytes: usize,
    max_request_bytes: usize,
}

impl ProcessWorker {
    /// Build a process worker. The command is invoked directly, never through a shell.
    #[must_use]
    pub fn new(
        id: impl Into<String>,
        capabilities: Vec<String>,
        program: impl AsRef<Path>,
        args: Vec<String>,
        timeout: Duration,
        max_output_bytes: usize,
    ) -> Self {
        Self {
            descriptor: WorkerDescriptor::new(id, capabilities),
            program: program.as_ref().to_path_buf(),
            args: args.into_iter().map(OsString::from).collect(),
            environment: BTreeMap::new(),
            timeout,
            max_output_bytes,
            max_request_bytes: 1024 * 1024,
        }
    }

    /// Add one explicitly permitted environment variable to the child process.
    #[must_use]
    pub fn with_env(mut self, key: impl Into<OsString>, value: impl Into<OsString>) -> Self {
        self.environment.insert(key.into(), value.into());
        self
    }

    /// Set the maximum combined UTF-8 bytes accepted for one worker request.
    ///
    /// The limit is checked before hex encoding so untrusted task input cannot
    /// cause an unbounded allocation in the parent process or child stdin pipe.
    #[must_use]
    pub fn with_max_request_bytes(mut self, limit: usize) -> Self {
        self.max_request_bytes = limit;
        self
    }

    /// Return the executable path configured for this worker.
    #[must_use]
    pub fn program(&self) -> &Path {
        &self.program
    }
}

impl Worker for ProcessWorker {
    fn descriptor(&self) -> WorkerDescriptor {
        self.descriptor.clone()
    }

    fn execute(&mut self, request: WorkerRequest) -> Result<String, WorkerFailure> {
        self.execute_cancellable(request, &CancellationToken::new())
    }

    fn execute_with_step_budget_and_cancellation(
        &mut self,
        request: WorkerRequest,
        consume_step: &mut dyn FnMut() -> Result<(), WorkerFailure>,
        cancellation: &CancellationToken,
    ) -> Result<String, WorkerFailure> {
        if cancellation.is_cancelled() {
            return Err(WorkerFailure::new(
                "executor.cancelled",
                "worker process cancelled before execution",
            ));
        }
        consume_step()?;
        self.execute_cancellable(request, cancellation)
    }
}

impl ProcessWorker {
    fn execute_cancellable(
        &mut self,
        request: WorkerRequest,
        cancellation: &CancellationToken,
    ) -> Result<String, WorkerFailure> {
        if !self
            .descriptor
            .capabilities
            .iter()
            .any(|capability| capability == &request.capability)
        {
            return Err(WorkerFailure::new(
                "worker_process.capability_mismatch",
                "request capability is not declared by this process worker",
            ));
        }

        if cancellation.is_cancelled() {
            return Err(WorkerFailure::new(
                "executor.cancelled",
                "worker process cancelled before spawn",
            ));
        }

        let request_bytes = request
            .capability
            .len()
            .checked_add(request.input.len())
            .ok_or_else(|| {
                WorkerFailure::new(
                    "worker_process.input_too_large",
                    "worker request size overflowed the configured limit",
                )
            })?;
        if request_bytes > self.max_request_bytes {
            return Err(WorkerFailure::new(
                "worker_process.input_too_large",
                format!(
                    "worker request contains {request_bytes} bytes; limit is {}",
                    self.max_request_bytes
                ),
            ));
        }

        let request_line = format!(
            "{}|{}\n",
            encode_hex(request.capability.as_bytes()),
            encode_hex(request.input.as_bytes())
        );
        let mut child = Command::new(&self.program)
            .args(&self.args)
            .env_clear()
            .envs(&self.environment)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|error| {
                WorkerFailure::new(
                    "worker_process.spawn_failed",
                    format!("failed to start worker process: {error}"),
                )
            })?;

        let max_output_bytes = self.max_output_bytes;
        let mut stdin = child.stdin.take().expect("piped stdin must be available");
        let writer = thread::spawn(move || stdin.write_all(request_line.as_bytes()));

        let overflow = Arc::new(AtomicBool::new(false));
        let stdout = child.stdout.take().expect("piped stdout must be available");
        let stdout_overflow = Arc::clone(&overflow);
        let stdout_reader =
            thread::spawn(move || read_bounded(stdout, max_output_bytes, stdout_overflow));

        let stderr = child.stderr.take().expect("piped stderr must be available");
        let stderr_reader =
            thread::spawn(move || read_bounded(stderr, 4096, Arc::new(AtomicBool::new(false))));

        let started = Instant::now();
        let status = loop {
            match child.try_wait() {
                Ok(Some(status)) => break status,
                Ok(None) => {}
                Err(error) => {
                    let _ = child.kill();
                    let _ = child.wait();
                    return Err(WorkerFailure::new(
                        "worker_process.wait_failed",
                        format!("failed while waiting for worker process: {error}"),
                    ));
                }
            }

            if overflow.load(Ordering::Relaxed) {
                let _ = child.kill();
                let _ = child.wait();
                // Descendants may inherit stdout/stderr and keep the pipes open.
                // Detach readers so cancellation/timeout remains bounded by the
                // direct-child kill instead of waiting indefinitely for EOF.
                drop(writer);
                drop(stdout_reader);
                drop(stderr_reader);
                return Err(WorkerFailure::new(
                    "worker_process.output_too_large",
                    "worker stdout exceeded the configured output limit",
                ));
            }

            if cancellation.is_cancelled() {
                let _ = child.kill();
                let _ = child.wait();
                // Descendants may inherit stdout/stderr and keep the pipes open.
                // Detach readers so cancellation/timeout remains bounded by the
                // direct-child kill instead of waiting indefinitely for EOF.
                drop(writer);
                drop(stdout_reader);
                drop(stderr_reader);
                return Err(WorkerFailure::new(
                    "executor.cancelled",
                    "worker process cancelled during execution",
                ));
            }

            if started.elapsed() >= self.timeout {
                let _ = child.kill();
                let _ = child.wait();
                // Descendants may inherit stdout/stderr and keep the pipes open.
                // Detach readers so cancellation/timeout remains bounded by the
                // direct-child kill instead of waiting indefinitely for EOF.
                drop(writer);
                drop(stdout_reader);
                drop(stderr_reader);
                return Err(WorkerFailure::new(
                    "worker_process.timeout",
                    "worker process exceeded its wall-clock time limit",
                ));
            }
            thread::sleep(Duration::from_millis(5));
        };

        let write_result = writer.join().map_err(|_| {
            WorkerFailure::new(
                "worker_process.stdin_failed",
                "stdin writer thread panicked",
            )
        })?;
        let (stdout, stdout_overflow) = stdout_reader
            .join()
            .map_err(|_| {
                WorkerFailure::new(
                    "worker_process.stdout_failed",
                    "stdout reader thread panicked",
                )
            })?
            .map_err(|error| {
                WorkerFailure::new("worker_process.stdout_failed", error.to_string())
            })?;
        let (stderr, _) = stderr_reader
            .join()
            .map_err(|_| {
                WorkerFailure::new(
                    "worker_process.stderr_failed",
                    "stderr reader thread panicked",
                )
            })?
            .map_err(|error| {
                WorkerFailure::new("worker_process.stderr_failed", error.to_string())
            })?;

        if stdout_overflow {
            return Err(WorkerFailure::new(
                "worker_process.output_too_large",
                "worker stdout exceeded the configured output limit",
            ));
        }
        if !status.success() {
            return Err(WorkerFailure::new(
                "worker_process.nonzero_exit",
                format!(
                    "worker exited with status {status}; stderr: {}",
                    String::from_utf8_lossy(&stderr)
                ),
            ));
        }

        let response = decode_response(&stdout)?;

        if let Err(error) = write_result {
            return Err(WorkerFailure::new(
                "worker_process.stdin_failed",
                format!("failed to send request to worker: {error}"),
            ));
        }

        Ok(response)
    }
}

fn read_bounded<R: Read>(
    mut reader: R,
    limit: usize,
    overflow_signal: Arc<AtomicBool>,
) -> std::io::Result<(Vec<u8>, bool)> {
    let mut output = Vec::new();
    let mut overflow = false;
    let mut buffer = [0_u8; 4096];
    loop {
        let read = reader.read(&mut buffer)?;
        if read == 0 {
            break;
        }
        let remaining = limit.saturating_sub(output.len());
        let keep = remaining.min(read);
        output.extend_from_slice(&buffer[..keep]);
        if keep < read {
            overflow = true;
            overflow_signal.store(true, Ordering::Relaxed);
        }
    }
    Ok((output, overflow))
}

fn decode_response(output: &[u8]) -> Result<String, WorkerFailure> {
    let text = std::str::from_utf8(output).map_err(|_| {
        WorkerFailure::new(
            "worker_process.invalid_protocol",
            "worker response is not valid UTF-8",
        )
    })?;
    let records: Vec<&str> = text
        .lines()
        .filter(|line| line.starts_with("SAKURA/1 "))
        .collect();
    if records.len() != 1 {
        return Err(WorkerFailure::new(
            "worker_process.invalid_protocol",
            "worker must emit exactly one SAKURA/1 response record",
        ));
    }

    let fields: Vec<&str> = records[0].split_whitespace().collect();
    match fields.as_slice() {
        ["SAKURA/1", "OK", payload] => decode_hex(payload)
            .map_err(|message| WorkerFailure::new("worker_process.invalid_protocol", message)),
        ["SAKURA/1", "ERR", _code, message] => {
            let message = decode_hex(message).unwrap_or_else(|_| "invalid remote error".to_owned());
            Err(WorkerFailure::new("worker_process.remote_failure", message))
        }
        _ => Err(WorkerFailure::new(
            "worker_process.invalid_protocol",
            "worker response record has an unsupported shape",
        )),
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

fn decode_hex(value: &str) -> Result<String, String> {
    if value.len() % 2 != 0 {
        return Err("worker response payload has odd-length hexadecimal data".to_owned());
    }
    let mut bytes = Vec::with_capacity(value.len() / 2);
    for pair in value.as_bytes().chunks_exact(2) {
        let high = hex_digit(pair[0])?;
        let low = hex_digit(pair[1])?;
        bytes.push((high << 4) | low);
    }
    String::from_utf8(bytes).map_err(|_| "worker response payload is not valid UTF-8".to_owned())
}

fn hex_digit(value: u8) -> Result<u8, String> {
    match value {
        b'0'..=b'9' => Ok(value - b'0'),
        b'a'..=b'f' => Ok(value - b'a' + 10),
        b'A'..=b'F' => Ok(value - b'A' + 10),
        _ => Err("worker response payload contains invalid hexadecimal data".to_owned()),
    }
}
