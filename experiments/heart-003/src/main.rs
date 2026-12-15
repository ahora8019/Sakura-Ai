use heart003_bench::benchmark;
use std::fs;
use std::time::Duration;

fn peak_rss_kib() -> Option<u64> {
    let status = fs::read_to_string("/proc/self/status").ok()?;
    status.lines().find_map(|line| {
        let value = line.strip_prefix("VmHWM:")?.split_whitespace().next()?;
        value.parse().ok()
    })
}

fn executable_size_bytes() -> Option<u64> {
    fs::metadata(std::env::current_exe().ok()?)
        .ok()
        .map(|metadata| metadata.len())
}

fn cpu_model() -> String {
    fs::read_to_string("/proc/cpuinfo")
        .ok()
        .and_then(|contents| {
            contents.lines().find_map(|line| {
                line.strip_prefix("model name")
                    .and_then(|value| value.split_once(':'))
                    .map(|(_, value)| value.trim().to_owned())
            })
        })
        .unwrap_or_else(|| "unavailable".to_owned())
}

fn nanos(duration: Duration) -> u128 {
    duration.as_nanos()
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let report = benchmark(100).map_err(std::io::Error::other)?;
    println!("HEART-003 benchmark (same 4x4 linear forward/backward workload)");
    println!(
        "os={} arch={}",
        std::env::consts::OS,
        std::env::consts::ARCH
    );
    println!("cpu={}", cpu_model());
    println!(
        "iterations_per_sample={} samples=5 warmup=5",
        report.iterations
    );
    println!(
        "burn_flex_device_init_ns={}",
        nanos(report.device_initialization)
    );
    println!(
        "pure_rust_reference_avg_step_ns={}",
        nanos(report.baseline_step)
    );
    println!("burn_flex_avg_step_ns={}", nanos(report.burn_step));
    println!("loss={:.9}", report.result.loss);
    println!("gradient_l2={:.9}", report.result.gradient_l2);
    println!(
        "executable_size_bytes={}",
        executable_size_bytes().unwrap_or(0)
    );
    println!("peak_rss_kib={}", peak_rss_kib().unwrap_or(0));
    Ok(())
}
