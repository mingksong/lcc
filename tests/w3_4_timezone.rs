use std::fs;
use std::path::PathBuf;
use std::process::Command;

fn run(args: &[&str]) -> std::process::Output {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_lcc"));
    if !args.iter().any(|a| *a == "--config") {
        cmd.args(["--config", "example.lcc.toml"]);
    }
    cmd.args(args).output().expect("run lcc")
}

fn write_cfg(timezone: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "lcc-w3-4-{}-{}",
        std::process::id(),
        timezone.replace('/', "-")
    ));
    let _ = fs::create_dir_all(&dir);
    let path = dir.join("lcc.toml");
    fs::write(
        &path,
        format!(
            r#"
[subscriptions]
claude_code = {{ usd_per_month = 200, accounts = 2 }}
codex = {{ usd_per_month = 200, accounts = 1 }}
cursor = {{ usd_per_month = 200, accounts = 1 }}
opencode = {{ usd_per_month = 10, accounts = 1 }}
grok = {{ usd_per_month = 300, accounts = 1 }}

[display]
timezone = "{timezone}"
"#
        ),
    )
    .unwrap();
    path
}

#[test]
fn timezone_flag_prints_iana_in_title_and_json() {
    let out = run(&[
        "monthly",
        "--fixture",
        "fixtures/month.json",
        "--timezone",
        "Asia/Seoul",
    ]);
    assert!(
        out.status.success(),
        "stderr={}",
        String::from_utf8_lossy(&out.stderr)
    );
    let stdout = String::from_utf8(out.stdout).unwrap();
    assert!(stdout.contains("사용량 · 월간 · Asia/Seoul"));
    assert!(stdout.contains("2026-08  ·  1일 – 31일"));

    let json = run(&[
        "monthly",
        "--json",
        "--fixture",
        "fixtures/month.json",
        "--timezone",
        "Asia/Seoul",
    ]);
    assert!(json.status.success());
    let stdout = String::from_utf8(json.stdout).unwrap();
    assert!(stdout.contains("\"timezone\": \"Asia/Seoul\""));
    assert!(stdout.contains("\"start\": \"2026-08-01\""));
}

#[test]
fn default_title_omits_iana_and_json_says_local() {
    let out = run(&["monthly", "--fixture", "fixtures/month.json"]);
    assert!(out.status.success());
    let stdout = String::from_utf8(out.stdout).unwrap();
    assert!(stdout.contains("사용량 · 월간"));
    assert!(!stdout.contains("Asia/Seoul"));
    assert!(!stdout.contains("사용량 · 월간 ·"));

    let json = run(&["monthly", "--json", "--fixture", "fixtures/month.json"]);
    assert!(json.status.success());
    let stdout = String::from_utf8(json.stdout).unwrap();
    assert!(stdout.contains("\"timezone\": \"local\""));
}

#[test]
fn unknown_timezone_exits_nonzero() {
    let out = run(&[
        "monthly",
        "--fixture",
        "fixtures/month.json",
        "--timezone",
        "Not/AZone",
    ]);
    assert!(!out.status.success());
    assert_eq!(out.status.code(), Some(2));
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("Not/AZone"));
    assert!(String::from_utf8_lossy(&out.stdout).is_empty());
}

#[test]
fn config_timezone_applies_cli_wins() {
    let seoul = write_cfg("Asia/Seoul");
    let out = run(&[
        "monthly",
        "--fixture",
        "fixtures/month.json",
        "--config",
        seoul.to_str().unwrap(),
    ]);
    assert!(
        out.status.success(),
        "stderr={}",
        String::from_utf8_lossy(&out.stderr)
    );
    let stdout = String::from_utf8(out.stdout).unwrap();
    assert!(stdout.contains("사용량 · 월간 · Asia/Seoul"));

    let utc = run(&[
        "monthly",
        "--fixture",
        "fixtures/month.json",
        "--config",
        seoul.to_str().unwrap(),
        "--timezone",
        "UTC",
    ]);
    assert!(utc.status.success());
    let stdout = String::from_utf8(utc.stdout).unwrap();
    assert!(stdout.contains("사용량 · 월간 · UTC"));
    assert!(!stdout.contains("Asia/Seoul"));
}
