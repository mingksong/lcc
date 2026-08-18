use std::process::Command;

fn run(args: &[&str], env: &[(&str, &str)]) -> std::process::Output {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_lcc"));
    if !args.iter().any(|a| *a == "--config") {
        cmd.args(["--config", "example.lcc.toml"]);
    }
    cmd.args(args);
    for (k, v) in env {
        cmd.env(k, v);
    }
    cmd.env_remove("NO_COLOR");
    cmd.output().expect("run lcc")
}

fn stdout_ok(args: &[&str], env: &[(&str, &str)]) -> String {
    let out = run(args, env);
    assert!(
        out.status.success(),
        "stderr={}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout).unwrap()
}

fn monthly(extra: &[&str], env: &[(&str, &str)]) -> String {
    let mut args = vec!["monthly", "--fixture", "fixtures/month.json"];
    args.extend_from_slice(extra);
    stdout_ok(&args, env)
}

fn has_table_box(s: &str) -> bool {
    s.contains('┌') || s.contains('│') || s.contains('╭')
}

fn col_headers(text: &str) -> String {
    text.lines()
        .filter(|l| {
            l.contains("정가") && (l.contains("제조사") || l.contains("모델") || l.contains("주"))
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn assert_money_intact(text: &str) {
    for (i, _) in text.match_indices('$') {
        let token: String = text[i..]
            .chars()
            .take_while(|c| !c.is_whitespace() && *c != '│')
            .collect();
        assert!(
            token.len() >= 5
                && token.chars().nth(token.len() - 3) == Some('.')
                && token.chars().rev().take(2).all(|c| c.is_ascii_digit()),
            "truncated money: {token:?}"
        );
    }
}

#[test]
fn pipe_is_plain_no_table_box() {
    let stdout = monthly(&[], &[("COLUMNS", "200")]);
    assert!(!has_table_box(&stdout), "piped still boxed:\n{stdout}");
    assert!(stdout.contains("제조사별"));
    assert!(col_headers(&stdout).contains("캐시쓰기"));
    assert_money_intact(&stdout);
}

#[test]
fn compact_drops_cache_write_read_hit() {
    let stdout = monthly(&["--compact"], &[("COLUMNS", "200")]);
    let heads = col_headers(&stdout);
    assert!(!heads.contains("캐시쓰기"), "{heads}");
    assert!(!heads.contains("캐시읽기"), "{heads}");
    assert!(!heads.contains("히트"), "{heads}");
    assert!(heads.contains("입력"));
    assert!(heads.contains("출력"));
    assert!(heads.contains("정가"));
    assert!(!has_table_box(&stdout));
    assert_money_intact(&stdout);
}

#[test]
fn columns_80_drops_same_cols() {
    let stdout = monthly(&[], &[("COLUMNS", "80")]);
    let heads = col_headers(&stdout);
    assert!(!heads.contains("캐시쓰기"), "{heads}");
    assert!(!heads.contains("캐시읽기"), "{heads}");
    assert!(!heads.contains("히트"), "{heads}");
    assert_money_intact(&stdout);
}

#[test]
fn columns_100_keeps_cache_cols() {
    let stdout = monthly(&[], &[("COLUMNS", "100")]);
    let heads = col_headers(&stdout);
    assert!(heads.contains("캐시쓰기"), "{heads}");
    assert!(heads.contains("캐시읽기"), "{heads}");
    assert!(heads.contains("히트"), "{heads}");
}

#[test]
fn json_stays_json_with_compact() {
    let stdout = monthly(&["--json", "--compact"], &[("COLUMNS", "80")]);
    assert!(stdout.trim_start().starts_with('{'));
    assert!(stdout.contains("\"cache_write\""));
    assert!(stdout.contains("\"cache_read\""));
    assert!(stdout.contains("\"hit\""));
    assert!(!stdout.contains("제조사별"));
}

#[test]
fn no_color_strips_emphasis() {
    let painted = monthly(&[], &[("COLUMNS", "200"), ("FORCE_COLOR", "1")]);
    let plain = monthly(&["--no-color"], &[("COLUMNS", "200"), ("FORCE_COLOR", "1")]);
    assert!(
        !plain.contains('\u{1b}'),
        "--no-color still has ansi:\n{plain}"
    );
    let _ = painted;
}
