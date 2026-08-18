use std::io::Write;
use std::process::Command;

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

fn two_slug_path() -> std::path::PathBuf {
    let dir = std::env::temp_dir().join("lcc-w43");
    let _ = std::fs::create_dir_all(&dir);
    let path = dir.join("two-slug.json");
    let mut f = std::fs::File::create(&path).unwrap();
    f.write_all(
        br#"{
  "days": [
    {
      "date": "2026-08-18",
      "sources": {
        "claude-code": [
          { "model": "claude-opus-4-6", "workspace": "repo-a", "input": 100000, "output": 1000, "cache_read": 0, "cache_write": 0 },
          { "model": "claude-opus-4-6", "workspace": "repo-b", "input": 200000, "output": 2000, "cache_read": 0, "cache_write": 0 }
        ],
        "codex": [
          { "model": "gpt-5.6-terra", "input": 50000, "output": 500, "cache_read": 0, "cache_write": 0 }
        ]
      }
    }
  ]
}
"#,
    )
    .unwrap();
    path
}

#[test]
fn default_monthly_is_one_table_no_workspace_heading() {
    let (stdout, _) = stdout_ok(&["monthly", "--fixture", "fixtures/month.json"]);
    assert!(stdout.contains("제조사별"));
    assert!(stdout.contains("모델별"));
    assert!(!stdout.contains("워크스페이스"));
    assert_eq!(stdout.matches("제조사별").count(), 1);
}

#[test]
fn group_by_workspace_two_slugs_two_tables() {
    let path = two_slug_path();
    let path = path.to_str().unwrap();
    let (stdout, stderr) = stdout_ok(&["monthly", "--fixture", path, "--group-by", "workspace"]);
    assert!(stdout.contains("워크스페이스  repo-a"));
    assert!(stdout.contains("워크스페이스  repo-b"));
    assert_eq!(stdout.matches("워크스페이스  ").count(), 2);
    assert!(stdout.contains("Anthropic"));
    let tables = stdout.split("구독").next().unwrap();
    assert!(!tables.contains("OpenAI"));
    assert!(stderr.contains("workspace 없음"));
    assert!(stderr.contains("Codex"));
}

#[test]
fn group_by_project_alias() {
    let path = two_slug_path();
    let path = path.to_str().unwrap();
    let (stdout, _) = stdout_ok(&["monthly", "--fixture", path, "--group-by", "project"]);
    assert!(stdout.contains("워크스페이스  repo-a"));
    assert!(stdout.contains("워크스페이스  repo-b"));
}

#[test]
fn group_by_json_workspaces() {
    let path = two_slug_path();
    let path = path.to_str().unwrap();
    let (stdout, _) = stdout_ok(&[
        "monthly",
        "--json",
        "--fixture",
        path,
        "--group-by",
        "workspace",
    ]);
    let v: serde_json::Value = serde_json::from_str(&stdout).unwrap();
    for key in ["vendors", "models", "buckets", "subscriptions"] {
        assert!(v[key].is_array(), "{key}");
    }
    let spaces = v["workspaces"].as_array().unwrap();
    assert_eq!(spaces.len(), 2);
    assert_eq!(spaces[0]["workspace"], "repo-a");
    assert_eq!(spaces[1]["workspace"], "repo-b");
}

#[test]
fn default_json_omits_workspaces() {
    let (stdout, _) = stdout_ok(&["monthly", "--json", "--fixture", "fixtures/month.json"]);
    let v: serde_json::Value = serde_json::from_str(&stdout).unwrap();
    assert!(v.get("workspaces").is_none());
}

#[test]
fn unknown_group_by_exits_2() {
    let out = run(&[
        "monthly",
        "--fixture",
        "fixtures/month.json",
        "--group-by",
        "session",
    ]);
    assert_eq!(out.status.code(), Some(2));
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("unknown --group-by"));
}
