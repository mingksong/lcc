use std::path::Path;
use std::process::Command;
use std::time::Instant;

fn run(args: &[&str]) -> std::process::Output {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_lcc"));
    if !args.iter().any(|a| *a == "--config") {
        cmd.args(["--config", "example.lcc.toml"]);
    }
    cmd.args(args).output().expect("run lcc")
}

fn stdout_ok(args: &[&str]) -> (String, String) {
    let out = run(args);
    assert!(
        out.status.success(),
        "stderr={}",
        String::from_utf8_lossy(&out.stderr)
    );
    (
        String::from_utf8(out.stdout).unwrap(),
        String::from_utf8(out.stderr).unwrap(),
    )
}

fn code_of(args: &[&str]) -> i32 {
    run(args).status.code().unwrap_or(0)
}

#[test]
fn default_monthly_fixture_has_no_sleep_or_watch() {
    let start = Instant::now();
    let (stdout, stderr) = stdout_ok(&["monthly", "--fixture", "fixtures/month.json"]);
    assert!(
        start.elapsed().as_secs() < 5,
        "monthly slept or hung: {:?}",
        start.elapsed()
    );
    let blob = format!("{stdout}{stderr}").to_ascii_lowercase();
    assert!(!blob.contains("sleep"));
    assert!(!blob.contains("watch"));
    assert!(stdout.contains("제조사별"));
}

#[test]
fn watch_zero_rejected() {
    let out = run(&[
        "monthly",
        "--watch",
        "0",
        "--fixture",
        "fixtures/month.json",
    ]);
    assert_eq!(out.status.code().unwrap_or(0), 2);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("--watch"));
    assert!(out.stdout.is_empty());
}

#[test]
fn watch_negative_rejected() {
    let out = run(&["monthly", "--watch=-1", "--fixture", "fixtures/month.json"]);
    assert_eq!(out.status.code().unwrap_or(0), 2);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("--watch"));
    assert!(out.stdout.is_empty());
}

#[test]
fn json_watch_rejected_no_stream() {
    let out = run(&[
        "monthly",
        "--json",
        "--watch",
        "2",
        "--fixture",
        "fixtures/month.json",
    ]);
    assert_eq!(out.status.code().unwrap_or(0), 2);
    let stdout = String::from_utf8_lossy(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("--json"));
    assert!(stderr.contains("--watch"));
    assert!(!stdout.contains('{'));
    assert_eq!(stderr.lines().count(), 1);
}

#[test]
fn json_watch_blocks_rejected() {
    let out = run(&[
        "blocks",
        "--json",
        "--watch",
        "2",
        "--fixture",
        "fixtures/blocks.jsonl",
    ]);
    assert_eq!(out.status.code().unwrap_or(0), 2);
    assert!(!String::from_utf8_lossy(&out.stdout).contains('['));
}

#[test]
fn doctor_watch_rejected() {
    assert_eq!(code_of(&["doctor", "--watch", "2"]), 2);
}

#[test]
fn help_lists_watch() {
    let out = run(&["--help"]);
    assert!(out.status.success());
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(text.contains("--watch"));
}

#[test]
fn tick_twice_same_stdout() {
    let path = Path::new("fixtures/month.json");
    let a = lcc::tick(path).expect("tick 1");
    let b = lcc::tick(path).expect("tick 2");
    assert_eq!(a, b);
    assert!(a.contains("제조사별"));
}
