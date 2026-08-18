use std::process::Command;

fn run(args: &[&str]) -> std::process::Output {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_lcc"));
    if !args.iter().any(|a| *a == "--config") {
        cmd.args(["--config", "example.lcc.toml"]);
    }
    cmd.args(args).output().expect("run lcc")
}

#[test]
fn monthly_json_fixture_stdout_has_no_scan_lines() {
    let out = run(&["monthly", "--json", "--fixture", "fixtures/month.json"]);
    assert!(
        out.status.success(),
        "stderr={}",
        String::from_utf8_lossy(&out.stderr)
    );
    let stdout = String::from_utf8(out.stdout).unwrap();
    let stderr = String::from_utf8(out.stderr).unwrap();
    assert!(stdout.trim_start().starts_with('{'));
    assert!(stdout.contains("\"start\": \"2026-08-01\""));
    assert!(stdout.contains("\"end\": \"2026-08-31\""));
    assert!(!stdout.contains("lcc:"));
    assert!(!stdout.contains("스캔"));
    assert!(!stderr.contains("lcc:"), "stderr={stderr}");
    assert!(!stderr.contains("스캔"), "stderr={stderr}");
}

#[test]
fn monthly_json_source_anthropic_omits_openai_xai() {
    let out = run(&[
        "monthly",
        "--json",
        "--fixture",
        "fixtures/month.json",
        "--source",
        "anthropic",
    ]);
    assert!(out.status.success());
    let stdout = String::from_utf8(out.stdout).unwrap();
    assert!(stdout.contains("Anthropic"));
    assert!(!stdout.contains("OpenAI"));
    assert!(!stdout.contains("xAI"));
}
