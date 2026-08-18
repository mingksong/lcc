use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};

use rayon::prelude::*;
use serde_json::Value;

use super::cache::{self, CachedFile, ScanStats};
use super::{json_u64, local_ymd_rfc3339, set_workspace, stamp_workspace, walk_jsonl, RawUse};
use crate::types::{Source, TokenBucket};

pub fn scan(stats: &ScanStats) -> Vec<RawUse> {
    let mut files = Vec::new();
    if let Some(home) = dirs_home() {
        walk_jsonl(&home.join(".claude/projects"), &mut files);
        let xdg = std::env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .unwrap_or_else(|| home.join(".config"));
        walk_jsonl(&xdg.join("claude/projects"), &mut files);
    }
    crate::adapters::note(&format!("  파일 {}개", files.len()));
    let raw: Vec<RawUse> = files
        .par_iter()
        .flat_map(|path| {
            cache::map_file(
                path,
                Source::ClaudeCode,
                stats,
                |p| {
                    let file = File::open(p).ok()?;
                    let mut out = Vec::new();
                    parse_reader_at(BufReader::new(file), Some(p), &mut out);
                    Some(CachedFile::from_events(out))
                },
                |blob| {
                    let slug = slug_from_path(Path::new(&blob.path));
                    blob.events
                        .into_iter()
                        .map(|mut ev| {
                            if let Some(slug) = slug.as_deref() {
                                ev.id = set_workspace(ev.id, Some(slug));
                            }
                            ev
                        })
                        .collect::<Vec<_>>()
                },
            )
            .unwrap_or_default()
        })
        .collect();
    crate::adapters::dedup_by_id(raw)
}

fn dirs_home() -> Option<PathBuf> {
    std::env::var_os("HOME").map(PathBuf::from)
}

/// Parse one JSONL stream. Tests feed vendor fixtures here.
#[cfg(test)]
pub(crate) fn parse_reader<R: BufRead>(reader: R, out: &mut Vec<RawUse>) {
    parse_reader_at(reader, None, out);
}

fn parse_reader_at<R: BufRead>(reader: R, path: Option<&Path>, out: &mut Vec<RawUse>) {
    let path_slug = path.and_then(slug_from_path);
    for line in reader.lines().map_while(Result::ok) {
        if !line.contains("\"usage\"") {
            continue;
        }
        let Ok(v) = serde_json::from_str::<Value>(&line) else {
            continue;
        };
        if sidechain(&v) || skip_non_assistant(&v) {
            continue;
        }
        let Some(usage) = usage_obj(&v) else {
            continue;
        };
        let model = model_of(&v);
        if model.as_deref() == Some("<synthetic>") {
            continue;
        }
        let Some(model) = model else {
            continue;
        };
        let Some(date) = timestamp_of(&v).and_then(local_ymd_rfc3339) else {
            continue;
        };
        let tokens = TokenBucket::new(
            json_u64(usage, "input_tokens"),
            json_u64(usage, "output_tokens"),
            json_u64(usage, "cache_read_input_tokens"),
            cache_write(usage),
        );
        if tokens.input == 0
            && tokens.output == 0
            && tokens.cache_read == 0
            && tokens.cache_write == 0
        {
            continue;
        }
        let ws = path_slug
            .clone()
            .or_else(|| jsonl_workspace(&v));
        out.push(RawUse {
            date,
            source: Source::ClaudeCode,
            model,
            tokens,
            id: stamp_workspace(message_key(&v), ws.as_deref()),
        });
    }
}

/// First segment after `projects/`. Empty / missing → None (skip, not "unknown").
pub(crate) fn slug_from_path(path: &Path) -> Option<String> {
    let mut saw_projects = false;
    for part in path
        .components()
        .filter_map(|c| c.as_os_str().to_str())
    {
        if saw_projects {
            let part = part.trim();
            if part.is_empty() || part == "." || part == ".." {
                return None;
            }
            return Some(part.to_string());
        }
        if part == "projects" {
            saw_projects = true;
        }
    }
    None
}

fn jsonl_workspace(v: &Value) -> Option<String> {
    let raw = v
        .get("cwd")
        .and_then(|x| x.as_str())
        .or_else(|| v.get("gitRoot").and_then(|x| x.as_str()))
        .or_else(|| v.get("project").and_then(|x| x.as_str()))
        .map(str::trim)
        .filter(|s| !s.is_empty())?;
    Path::new(raw)
        .file_name()
        .and_then(|s| s.to_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
}

fn usage_obj(v: &Value) -> Option<&Value> {
    v.pointer("/message/usage")
        .or_else(|| v.pointer("/data/message/message/usage"))
        .or_else(|| v.pointer("/data/message/usage"))
        .filter(|u| u.is_object())
}

fn model_of(v: &Value) -> Option<String> {
    v.pointer("/message/model")
        .or_else(|| v.pointer("/data/message/message/model"))
        .or_else(|| v.pointer("/data/message/model"))
        .and_then(|m| m.as_str())
        .map(str::to_string)
}

fn timestamp_of(v: &Value) -> Option<&str> {
    v.get("timestamp").and_then(|t| t.as_str()).or_else(|| {
        v.pointer("/data/message/timestamp")
            .and_then(|t| t.as_str())
    })
}

fn skip_non_assistant(v: &Value) -> bool {
    let typ = v
        .get("type")
        .and_then(|t| t.as_str())
        .or_else(|| v.pointer("/data/type").and_then(|t| t.as_str()));
    matches!(
        typ,
        Some("user") | Some("progress") | Some("system") | Some("tool_result")
    )
}

fn sidechain(v: &Value) -> bool {
    matches!(v.get("isSidechain"), Some(Value::Bool(true)))
        || matches!(v.pointer("/message/isSidechain"), Some(Value::Bool(true)))
        || matches!(
            v.pointer("/data/message/isSidechain"),
            Some(Value::Bool(true))
        )
}

fn message_key(v: &Value) -> Option<String> {
    let id = v
        .pointer("/message/id")
        .or_else(|| v.pointer("/data/message/message/id"))
        .or_else(|| v.pointer("/data/message/id"))
        .and_then(|x| x.as_str())?;
    let req = v
        .get("requestId")
        .or_else(|| v.pointer("/data/message/requestId"))
        .and_then(|x| x.as_str())
        .unwrap_or("");
    Some(format!("{id}:{req}"))
}

fn cache_write(usage: &Value) -> u64 {
    let flat = json_u64(usage, "cache_creation_input_tokens");
    if flat > 0 {
        return flat;
    }
    let Some(cc) = usage.get("cache_creation") else {
        return 0;
    };
    json_u64(cc, "ephemeral_5m_input_tokens") + json_u64(cc, "ephemeral_1h_input_tokens")
}

/// Walk a Claude `projects/` tree (vendor fixture or live). Dedup by message.id+requestId.
#[cfg(test)]
pub(crate) fn scan_dir(root: &std::path::Path) -> Vec<RawUse> {
    let mut files = Vec::new();
    walk_jsonl(root, &mut files);
    let mut out = Vec::new();
    for path in files {
        if let Ok(file) = File::open(&path) {
            parse_reader_at(BufReader::new(file), Some(&path), &mut out);
        }
    }
    crate::adapters::dedup_by_id(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    fn sum(rows: &[RawUse]) -> (u64, u64, u64, u64) {
        rows.iter().fold((0, 0, 0, 0), |a, r| {
            (
                a.0 + r.tokens.input,
                a.1 + r.tokens.output,
                a.2 + r.tokens.cache_read,
                a.3 + r.tokens.cache_write,
            )
        })
    }

    // vendor/ccusage/apps/ccusage/test/fixtures/claude (alpha + beta)
    const VENDOR_CLAUDE: &str = r#"{"timestamp":"2026-01-09T10:00:00.000Z","sessionId":"session-alpha","message":{"role":"assistant","id":"msg-alpha-1","model":"claude-sonnet-4-20250514","usage":{"input_tokens":100,"output_tokens":50,"cache_creation_input_tokens":25,"cache_read_input_tokens":10}},"requestId":"req-alpha-1","costUSD":0.12,"version":"1.0.0"}
{"timestamp":"2026-01-09T12:30:00.000Z","sessionId":"session-alpha","message":{"role":"assistant","id":"msg-alpha-2","model":"claude-opus-4-20250514","usage":{"input_tokens":200,"output_tokens":75,"cache_creation_input_tokens":50,"cache_read_input_tokens":20,"speed":"fast"}},"requestId":"req-alpha-2","costUSD":0.34,"version":"1.0.0"}
{"timestamp":"2026-01-10T09:15:00.000Z","sessionId":"session-alpha","message":{"role":"assistant","id":"msg-alpha-3","model":"claude-sonnet-4-20250514","usage":{"input_tokens":300,"output_tokens":125,"cache_creation_input_tokens":0,"cache_read_input_tokens":40}},"requestId":"req-alpha-3","costUSD":0.56,"version":"1.1.0"}
{"timestamp":"2026-02-03T08:00:00.000Z","sessionId":"session-beta","message":{"role":"assistant","id":"msg-beta-1","model":"claude-haiku-4-5-20251001","usage":{"input_tokens":50,"output_tokens":25,"cache_creation_input_tokens":5,"cache_read_input_tokens":15}},"requestId":"req-beta-1","costUSD":0.03,"version":"1.0.0"}
{"timestamp":"2026-02-03T11:45:00.000Z","sessionId":"session-beta","message":{"role":"assistant","id":"msg-beta-2","model":"claude-haiku-4-5-20251001","usage":{"input_tokens":80,"output_tokens":35,"cache_creation_input_tokens":10,"cache_read_input_tokens":25}},"requestId":"req-beta-2","costUSD":0.04,"version":"1.0.0"}
"#;

    #[test]
    fn vendor_fixture_tokens_match_once() {
        let mut out = Vec::new();
        parse_reader(Cursor::new(VENDOR_CLAUDE), &mut out);
        let out = crate::adapters::dedup_by_id(out);
        assert_eq!(sum(&out), (730, 310, 110, 90));
    }

    #[test]
    fn duplicate_message_request_max_merges_not_sums() {
        let replay = format!("{VENDOR_CLAUDE}{VENDOR_CLAUDE}");
        let mut out = Vec::new();
        parse_reader(Cursor::new(replay), &mut out);
        let out = crate::adapters::dedup_by_id(out);
        assert_eq!(sum(&out), (730, 310, 110, 90));
    }

    #[test]
    fn vendor_on_disk_matches_inline_when_present() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("vendor/ccusage/apps/ccusage/test/fixtures/claude");
        if !root.is_dir() {
            return;
        }
        assert_eq!(sum(&scan_dir(&root)), (730, 310, 110, 90));
    }

    #[test]
    fn skips_user_and_sidechain() {
        let line = r#"{"timestamp":"2026-01-09T10:00:00.000Z","type":"user","isSidechain":true,"message":{"id":"msg-x","model":"claude-sonnet-4-20250514","usage":{"input_tokens":999,"output_tokens":999,"cache_read_input_tokens":999}},"requestId":"req-x"}"#;
        let mut out = Vec::new();
        parse_reader(Cursor::new(line), &mut out);
        assert!(out.is_empty());
    }

    #[test]
    fn slug_from_path_takes_segment_after_projects() {
        assert_eq!(
            slug_from_path(Path::new(
                "/home/me/.claude/projects/project-alpha/session-a.jsonl"
            ))
            .as_deref(),
            Some("project-alpha")
        );
        assert_eq!(
            slug_from_path(Path::new(
                "/home/me/.claude/projects/project-beta/session-b/chat.jsonl"
            ))
            .as_deref(),
            Some("project-beta")
        );
        assert_eq!(
            slug_from_path(Path::new("/tmp/no-projects/chat.jsonl")),
            None
        );
        assert_eq!(
            slug_from_path(Path::new("/home/me/.claude/projects/")),
            None
        );
    }

    #[test]
    fn path_slug_beats_jsonl_cwd() {
        let line = r#"{"timestamp":"2026-01-09T10:00:00.000Z","cwd":"/tmp/other-repo","message":{"role":"assistant","id":"msg-a","model":"claude-sonnet-4-20250514","usage":{"input_tokens":1,"output_tokens":1,"cache_read_input_tokens":0}},"requestId":"req-a"}"#;
        let path = Path::new("/home/me/.claude/projects/project-alpha/session.jsonl");
        let mut out = Vec::new();
        parse_reader_at(Cursor::new(line), Some(path), &mut out);
        assert_eq!(out.len(), 1);
        assert_eq!(
            crate::adapters::workspace_of(&out[0].id),
            Some("project-alpha")
        );
    }

    #[test]
    fn jsonl_cwd_when_path_has_no_slug() {
        let line = r#"{"timestamp":"2026-01-09T10:00:00.000Z","cwd":"/Users/me/Documents/llm_cost_checker","message":{"role":"assistant","id":"msg-a","model":"claude-sonnet-4-20250514","usage":{"input_tokens":1,"output_tokens":1,"cache_read_input_tokens":0}},"requestId":"req-a"}"#;
        let mut out = Vec::new();
        parse_reader(Cursor::new(line), &mut out);
        assert_eq!(
            crate::adapters::workspace_of(&out[0].id),
            Some("llm_cost_checker")
        );
    }
}
