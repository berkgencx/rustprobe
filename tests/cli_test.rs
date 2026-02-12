use std::process::Command;

fn rustprobe() -> Command {
    Command::new(env!("CARGO_BIN_EXE_rustprobe"))
}

#[test]
fn prints_help() {
    let output = rustprobe().arg("--help").output().expect("failed to run");
    let stdout = String::from_utf8_lossy(&output.stdout);

    assert!(stdout.contains("monitor"));
    assert!(stdout.contains("scan"));
    assert!(stdout.contains("bench"));
}

#[test]
fn prints_version() {
    let output = rustprobe()
        .arg("--version")
        .output()
        .expect("failed to run");

    assert!(output.status.success());
}

#[test]
fn scan_requires_target() {
    let output = rustprobe()
        .args(["scan"])
        .output()
        .expect("failed to run");

    assert!(!output.status.success());
}

#[test]
fn bench_requires_url() {
    let output = rustprobe()
        .args(["bench"])
        .output()
        .expect("failed to run");

    assert!(!output.status.success());
}

#[test]
fn monitor_requires_config() {
    let output = rustprobe()
        .args(["monitor"])
        .output()
        .expect("failed to run");

    assert!(!output.status.success());
}

#[test]
fn monitor_rejects_missing_config_file() {
    let output = rustprobe()
        .args(["monitor", "-c", "nonexistent.toml"])
        .output()
        .expect("failed to run");

    assert!(!output.status.success());
}
