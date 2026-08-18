use std::process::Command;

fn run(args: &[&str]) -> std::process::Output {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_lcc"));
    if !args.iter().any(|a| *a == "--config") {
        cmd.args(["--config", "example.lcc.toml"]);
    }
    cmd.args(args).output().expect("run lcc")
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

#[test]
fn default_monthly_has_no_tree_and_keeps_two_tables() {
    let stdout = stdout_ok(&["monthly", "--fixture", "fixtures/month.json"]);
    assert!(!stdout.contains("└─ "));
    assert!(stdout.contains("제조사별"));
    assert!(stdout.contains("모델별"));
    assert!(stdout.contains("opus-4-6"));
}

#[test]
fn breakdown_prints_tree_under_vendor() {
    let stdout = stdout_ok(&["monthly", "--fixture", "fixtures/month.json", "--breakdown"]);
    assert!(stdout.contains("└─ opus-4-6"));
    assert!(stdout.contains("└─ sonnet-4-6"));
    assert!(stdout.contains("└─ terra"));
    assert!(stdout.contains("└─ grok-4.6"));
    assert!(stdout.contains("모델별"));
    let vendor_sec = stdout.split("모델별").next().unwrap();
    let anthro = vendor_sec.find("Anthropic").unwrap();
    let opus = vendor_sec.find("└─ opus-4-6").unwrap();
    let openai = vendor_sec.find("OpenAI").unwrap();
    assert!(anthro < opus && opus < openai);
}

#[test]
fn default_json_omits_vendor_models() {
    let stdout = stdout_ok(&["monthly", "--json", "--fixture", "fixtures/month.json"]);
    assert!(stdout.contains("\"models\""));
    let after_vendors = stdout.split("\"vendors\"").nth(1).expect("vendors");
    let before_top_models = after_vendors
        .split("\"models\"")
        .next()
        .expect("top models");
    assert!(
        !before_top_models.contains("\"models\""),
        "default vendors must omit nested models: {before_top_models}"
    );
}

#[test]
fn json_breakdown_nests_models_under_vendors() {
    let stdout = stdout_ok(&[
        "monthly",
        "--json",
        "--fixture",
        "fixtures/month.json",
        "--breakdown",
    ]);
    let after_vendors = stdout.split("\"vendors\"").nth(1).expect("vendors");
    assert!(
        after_vendors.matches("\"models\"").count() >= 2,
        "vendors[].models + top-level models"
    );
    assert!(after_vendors.contains("claude-opus-4-6"));
    assert!(after_vendors.contains("claude-sonnet-4-6"));
}

#[test]
fn breakdown_with_source_anthropic() {
    let stdout = stdout_ok(&[
        "monthly",
        "--fixture",
        "fixtures/month.json",
        "--breakdown",
        "--source",
        "anthropic",
    ]);
    assert!(stdout.contains("└─ opus-4-6"));
    assert!(!stdout.contains("└─ terra"));
    assert!(!stdout.contains("OpenAI"));
}
