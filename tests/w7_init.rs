use std::fs;
use std::path::PathBuf;
use std::process::Command;

fn bin() -> Command {
    Command::new(env!("CARGO_BIN_EXE_lcc"))
}

fn isolated_home(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "lcc-init-{}-{}-{}",
        tag,
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn run_in(home: &std::path::Path, args: &[&str]) -> std::process::Output {
    bin()
        .args(args)
        .env("HOME", home)
        .env_remove("XDG_CONFIG_HOME")
        .output()
        .expect("run lcc")
}

#[test]
fn monthly_without_config_exits_and_points_to_init() {
    let home = isolated_home("none");
    let out = run_in(
        &home,
        &["monthly", "--json", "--fixture", "fixtures/month.json"],
    );
    assert_eq!(out.status.code(), Some(2));
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("lcc init"), "{stderr}");
    assert!(out.stdout.is_empty());
}

#[test]
fn init_flags_write_toml_and_monthly_uses_it() {
    let home = isolated_home("write");
    let init = run_in(
        &home,
        &[
            "init",
            "--claude-code",
            "20",
            "--codex",
            "none",
            "--cursor",
            "60",
            "--opencode",
            "10",
            "--grok",
            "30",
        ],
    );
    assert!(
        init.status.success(),
        "stderr={}",
        String::from_utf8_lossy(&init.stderr)
    );
    let path = home.join(".config/lcc/lcc.toml");
    let src = fs::read_to_string(&path).unwrap();
    assert!(src.contains("usd_per_month = 20"));
    assert!(src.contains("usd_per_month = 60"));
    assert!(src.contains("usd_per_month = 10"));
    assert!(src.contains("usd_per_month = 30"));
    assert!(src.contains("include_in_total = true"));
    assert!(String::from_utf8_lossy(&init.stderr).contains("저장"));

    let monthly = run_in(
        &home,
        &["monthly", "--fixture", "fixtures/month.json", "--no-color"],
    );
    assert!(
        monthly.status.success(),
        "stderr={}",
        String::from_utf8_lossy(&monthly.stderr)
    );
    let stdout = String::from_utf8(monthly.stdout).unwrap();
    assert!(stdout.contains("$20.00"), "{stdout}");
    assert!(stdout.contains("$60.00"), "{stdout}");
}

#[test]
fn init_print_does_not_write() {
    let home = isolated_home("print");
    let out = run_in(
        &home,
        &["init", "--print", "--claude-code", "100", "--codex", "none"],
    );
    assert!(out.status.success());
    let stdout = String::from_utf8(out.stdout).unwrap();
    assert!(stdout.contains("usd_per_month = 100"));
    assert!(!home.join(".config/lcc/lcc.toml").exists());
}

#[test]
fn init_refuses_overwrite_without_force() {
    let home = isolated_home("exists");
    let first = run_in(&home, &["init", "--claude-code", "20"]);
    assert!(first.status.success());
    let second = run_in(&home, &["init", "--claude-code", "200"]);
    assert_eq!(second.status.code(), Some(2));
    let src = fs::read_to_string(home.join(".config/lcc/lcc.toml")).unwrap();
    assert!(src.contains("usd_per_month = 20"));
    assert!(!src.contains("usd_per_month = 200"));
}

#[test]
fn init_force_overwrites() {
    let home = isolated_home("force");
    let _ = run_in(&home, &["init", "--claude-code", "20"]);
    let out = run_in(&home, &["init", "--force", "--claude-code", "200x2"]);
    assert!(
        out.status.success(),
        "stderr={}",
        String::from_utf8_lossy(&out.stderr)
    );
    let src = fs::read_to_string(home.join(".config/lcc/lcc.toml")).unwrap();
    assert!(src.contains("usd_per_month = 200"));
    assert!(src.contains("accounts = 2"));
}

#[test]
fn init_without_flags_or_tty_exits() {
    let home = isolated_home("tty");
    let out = run_in(&home, &["init"]);
    assert!(!out.status.success());
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        stderr.contains("TTY") || stderr.contains("--claude-code"),
        "{stderr}"
    );
}

#[test]
fn doctor_mentions_missing_init() {
    let home = isolated_home("doctor");
    let out = run_in(&home, &["doctor"]);
    assert!(out.status.success());
    let stdout = String::from_utf8(out.stdout).unwrap();
    assert!(stdout.contains("구독 없음"), "{stdout}");
    assert!(stdout.contains("lcc init"), "{stdout}");
}
