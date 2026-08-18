use std::process::Command;

fn run(args: &[&str]) -> std::process::Output {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_lcc"));
    if !args.iter().any(|a| *a == "--config") {
        cmd.args(["--config", "example.lcc.toml"]);
    }
    cmd.args(args)
        .env("NO_COLOR", "1")
        .output()
        .expect("run lcc")
}

fn stdout_ok(args: &[&str]) -> String {
    let out = run(args);
    assert!(
        out.status.success(),
        "stderr={}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout).unwrap()
}

fn sub_line<'a>(text: &'a str, vendor: &str) -> &'a str {
    text.split("구독")
        .nth(1)
        .unwrap()
        .lines()
        .find(|l| l.contains(vendor))
        .unwrap()
}

#[test]
fn monthly_fixture_anthropic_bar_cursor_none() {
    let stdout = stdout_ok(&["monthly", "--fixture", "fixtures/month.json", "--no-color"]);
    let anthro = sub_line(&stdout, "Anthropic");
    assert!(anthro.contains("$27.81"), "{anthro}");
    assert!(anthro.contains("$200.00"), "{anthro}");
    assert!(anthro.contains("[=---------]"), "{anthro}");
    assert!(!anthro.contains('\u{1b}'), "{anthro}");

    let cursor = sub_line(&stdout, "Cursor");
    assert!(cursor.contains("없음"), "{cursor}");
    assert!(!cursor.contains('['), "{cursor}");
    assert!(!cursor.contains(']'), "{cursor}");
}

#[test]
fn monthly_json_fill_keeps_old_keys() {
    let stdout = stdout_ok(&["monthly", "--json", "--fixture", "fixtures/month.json"]);
    let v: serde_json::Value = serde_json::from_str(&stdout).unwrap();
    let subs = v["subscriptions"].as_array().unwrap();
    let anthro = subs.iter().find(|r| r["vendor"] == "Anthropic").unwrap();
    for key in ["api", "slice", "delta", "fill"] {
        assert!(anthro.get(key).is_some(), "missing {key}");
    }
    let fill = anthro["fill"].as_f64().unwrap();
    let api = anthro["api"].as_f64().unwrap();
    let slice = anthro["slice"].as_f64().unwrap();
    assert!((fill - api / slice).abs() < 1e-12);
    assert!((fill - 0.139).abs() < 0.01, "fill={fill}");
    let cursor = subs.iter().find(|r| r["vendor"] == "Cursor").unwrap();
    assert!(cursor["api"].is_null());
    assert!(cursor.get("fill").is_none());
}
