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

#[test]
fn two_windows_print_and_exit() {
    let start = Instant::now();
    let (stdout, _) = stdout_ok(&[
        "blocks",
        "--fixture",
        "fixtures/blocks.jsonl",
        "--timezone",
        "UTC",
        "--no-color",
    ]);
    assert!(
        start.elapsed().as_secs() < 5,
        "blocks looped or hung: {:?}",
        start.elapsed()
    );
    assert!(stdout.contains("Claude 5시간 창"));
    assert!(stdout.contains("2026-08-10 10:00"));
    assert!(stdout.contains("2026-08-10 15:00"));
    assert!(stdout.contains("2026-08-11 09:00"));
    assert!(stdout.contains("2026-08-11 14:00"));
    assert!(stdout.contains("300.0k"));
    assert!(stdout.contains("500.0k"));
    assert!(stdout.contains("$4.81"));
    assert!(stdout.contains("$1.60"));
    assert!(stdout.contains("$3.21/h"));
    assert!(stdout.contains("$2.14/h"));
    assert!(!stdout.contains("999"));
}

#[test]
fn json_is_window_array() {
    let (stdout, stderr) = stdout_ok(&[
        "blocks",
        "--fixture",
        "fixtures/blocks.jsonl",
        "--timezone",
        "UTC",
        "--json",
    ]);
    assert!(stderr.is_empty() || !stderr.contains("스캔"));
    let v: serde_json::Value = serde_json::from_str(&stdout).unwrap();
    let arr = v.as_array().expect("창 배열");
    assert_eq!(arr.len(), 2);
    assert_eq!(arr[0]["start"], "2026-08-10T10:00:00Z");
    assert_eq!(arr[0]["end"], "2026-08-10T15:00:00Z");
    assert_eq!(arr[0]["input"], 300_000);
    assert_eq!(arr[0]["output"], 3_000);
    assert_eq!(arr[0]["cache_read"], 60_000);
    assert_eq!(arr[0]["active"], false);
    assert!((arr[0]["cost"].as_f64().unwrap() - 4.815).abs() < 1e-9);
    assert!((arr[0]["burn_per_hour"].as_f64().unwrap() - 3.21).abs() < 1e-9);
    assert_eq!(arr[1]["start"], "2026-08-11T09:00:00Z");
    assert_eq!(arr[1]["end"], "2026-08-11T14:00:00Z");
    assert_eq!(arr[1]["input"], 500_000);
    assert_eq!(arr[1]["output"], 5_000);
    assert_eq!(arr[1]["cache_read"], 100_000);
}

#[test]
fn since_keeps_second_window_only() {
    let (stdout, _) = stdout_ok(&[
        "blocks",
        "--fixture",
        "fixtures/blocks.jsonl",
        "--timezone",
        "UTC",
        "--json",
        "--since",
        "2026-08-11",
    ]);
    let v: serde_json::Value = serde_json::from_str(&stdout).unwrap();
    let arr = v.as_array().unwrap();
    assert_eq!(arr.len(), 1);
    assert_eq!(arr[0]["start"], "2026-08-11T09:00:00Z");
}

#[test]
fn default_command_is_not_blocks() {
    let (stdout, _) = stdout_ok(&["--fixture", "fixtures/month.json"]);
    assert!(stdout.contains("제조사별"));
    assert!(!stdout.contains("Claude 5시간 창"));
}

#[test]
fn help_has_watch() {
    let out = run(&["blocks", "--help"]);
    assert!(out.status.success());
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(text.contains("5시간"));
    assert!(text.to_ascii_lowercase().contains("watch"));
}

#[test]
fn watch_zero_rejected() {
    let out = run(&["blocks", "--watch", "0"]);
    assert!(!out.status.success());
    let code = out.status.code().unwrap_or(0);
    assert_eq!(code, 2);
}
