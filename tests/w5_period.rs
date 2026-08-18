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

fn week_range_count(text: &str) -> usize {
    let chars: Vec<char> = text.chars().collect();
    let mut n = 0;
    let mut i = 0;
    while i + 11 <= chars.len() {
        if chars[i].is_ascii_digit()
            && chars[i + 1].is_ascii_digit()
            && chars[i + 2] == '-'
            && chars[i + 3].is_ascii_digit()
            && chars[i + 4].is_ascii_digit()
            && chars[i + 5] == '–'
            && chars[i + 6].is_ascii_digit()
            && chars[i + 7].is_ascii_digit()
            && chars[i + 8] == '-'
            && chars[i + 9].is_ascii_digit()
            && chars[i + 10].is_ascii_digit()
        {
            n += 1;
            i += 11;
        } else {
            i += 1;
        }
    }
    n
}

fn unique_labels(v: &serde_json::Value) -> Vec<String> {
    let mut out = Vec::new();
    for row in v["buckets"].as_array().unwrap() {
        let label = row["label"].as_str().unwrap().to_string();
        if out.last() != Some(&label) {
            out.push(label);
        }
    }
    out
}

#[test]
fn daily_fixture_stdout_has_no_week_range_or_month_caption() {
    let stdout = stdout_ok(&["daily", "--fixture", "fixtures/month.json", "--no-color"]);
    assert!(stdout.contains("사용량 · 일간"), "{stdout}");
    assert!(stdout.contains("날짜 · 제조사"), "{stdout}");
    assert!(!stdout.contains("이번 달 주별"), "{stdout}");
    assert!(!stdout.contains("08-17–08-23"), "{stdout}");
    assert_eq!(week_range_count(&stdout), 0, "{stdout}");
}

#[test]
fn weekly_fixture_stdout_is_not_month_weeks() {
    let stdout = stdout_ok(&["weekly", "--fixture", "fixtures/month.json", "--no-color"]);
    assert!(stdout.contains("사용량 · 주간"), "{stdout}");
    assert!(stdout.contains("이번 주 · 제조사"), "{stdout}");
    assert!(!stdout.contains("이번 달 주별"), "{stdout}");
    assert!(
        week_range_count(&stdout) < 4,
        "weekly week-range cols\n{stdout}"
    );
}

#[test]
fn monthly_fixture_stdout_keeps_week_slots() {
    let stdout = stdout_ok(&["monthly", "--fixture", "fixtures/month.json", "--no-color"]);
    assert!(stdout.contains("이번 달 주별"), "{stdout}");
    assert!(stdout.contains("08-17–08-23"), "{stdout}");
    assert!(stdout.contains("08-01–08-02"), "{stdout}");
    assert!(week_range_count(&stdout) >= 4, "{stdout}");
    assert!(stdout.contains("$27.81"), "{stdout}");
}

#[test]
fn json_period_matches_start_end_and_bucket_kind() {
    let daily: serde_json::Value = serde_json::from_str(&stdout_ok(&[
        "daily",
        "--json",
        "--fixture",
        "fixtures/month.json",
    ]))
    .unwrap();
    assert_eq!(daily["period"], "daily");
    assert_eq!(daily["start"], "2026-08-18");
    assert_eq!(daily["end"], "2026-08-31");
    for label in unique_labels(&daily) {
        assert!(!label.contains('–'), "daily label {label}");
    }

    let weekly: serde_json::Value = serde_json::from_str(&stdout_ok(&[
        "weekly",
        "--json",
        "--fixture",
        "fixtures/month.json",
    ]))
    .unwrap();
    assert_eq!(weekly["period"], "weekly");
    assert_eq!(weekly["start"], "2026-08-31");
    assert_eq!(weekly["end"], "2026-09-06");
    assert!(week_range_count(&unique_labels(&weekly).join("\n")) < 4);

    let monthly: serde_json::Value = serde_json::from_str(&stdout_ok(&[
        "monthly",
        "--json",
        "--fixture",
        "fixtures/month.json",
    ]))
    .unwrap();
    assert_eq!(monthly["period"], "monthly");
    assert_eq!(monthly["start"], "2026-08-01");
    assert_eq!(monthly["end"], "2026-08-31");
    let labels = unique_labels(&monthly);
    assert!(labels.iter().any(|l| l == "08-17–08-23"), "{labels:?}");
}

#[test]
fn since_until_keeps_period_bucket_kind() {
    let weekly: serde_json::Value = serde_json::from_str(&stdout_ok(&[
        "weekly",
        "--json",
        "--fixture",
        "fixtures/month.json",
        "--since",
        "2026-08-01",
        "--until",
        "2026-08-31",
    ]))
    .unwrap();
    assert_eq!(weekly["period"], "weekly");
    assert_eq!(weekly["start"], "2026-08-01");
    assert_eq!(weekly["end"], "2026-08-31");
    let labels = unique_labels(&weekly);
    assert!(labels.len() >= 10, "{labels:?}");
    assert!(!labels.iter().any(|l| l.contains('–')), "{labels:?}");

    let monthly: serde_json::Value = serde_json::from_str(&stdout_ok(&[
        "monthly",
        "--json",
        "--fixture",
        "fixtures/month.json",
        "--since",
        "2026-08-12",
        "--until",
        "2026-08-18",
    ]))
    .unwrap();
    assert_eq!(monthly["period"], "monthly");
    assert!(
        unique_labels(&monthly).iter().any(|l| l.contains('–')),
        "monthly clipped window still weeks"
    );
}
