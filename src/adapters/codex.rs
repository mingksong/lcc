use std::collections::{HashMap, HashSet};
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::PathBuf;

use rayon::prelude::*;
use serde_json::Value;

use super::cache::{self, CachedFile, ScanStats};
use super::{json_u64, local_ymd_rfc3339, walk_jsonl, RawUse};
use crate::types::{Source, TokenBucket};

#[derive(Clone, Copy, Default, PartialEq, Eq)]
struct Totals {
    input: u64,
    cached: u64,
    output: u64,
}

#[derive(Default)]
struct SessionParse {
    session_id: Option<String>,
    parent_id: Option<String>,
    events: Vec<RawUse>,
    raw_keys: Vec<(u64, u64, u64)>,
    millis: Vec<Option<i64>>,
}

/// Longest pause still treated as a rewritten replay burst (ccusage: 1s).
const REPLAY_BURST_PAUSE_MS: i64 = 1_000;

pub fn scan(stats: &ScanStats) -> Vec<RawUse> {
    let files = collect_files();
    crate::adapters::note(&format!("  파일 {}개", files.len()));
    let parsed: Vec<SessionParse> = files
        .par_iter()
        .filter_map(|path| {
            cache::map_file(
                path,
                Source::Codex,
                stats,
                |p| {
                    let file = File::open(p).ok()?;
                    let mut session = SessionParse::default();
                    parse_session_reader(BufReader::new(file), &mut session);
                    Some(CachedFile {
                        events: session.events,
                        session_id: session.session_id,
                        parent_id: session.parent_id,
                        raw_keys: session.raw_keys,
                        millis: session.millis,
                        ..CachedFile::default()
                    })
                },
                |blob| SessionParse {
                    session_id: blob.session_id,
                    parent_id: blob.parent_id,
                    events: blob.events,
                    raw_keys: blob.raw_keys,
                    millis: blob.millis,
                },
            )
        })
        .collect();
    stitch_replay(parsed)
}

/// `sessions/` wins over `archived_sessions/` when the relative path matches.
fn collect_files() -> Vec<PathBuf> {
    let Some(home) = std::env::var_os("HOME").map(PathBuf::from) else {
        return Vec::new();
    };
    let root = std::env::var_os("CODEX_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| home.join(".codex"));
    let sessions_dir = root.join("sessions");
    let archived_dir = root.join("archived_sessions");
    let mut sessions = Vec::new();
    let mut archived = Vec::new();
    walk_jsonl(&sessions_dir, &mut sessions);
    walk_jsonl(&archived_dir, &mut archived);
    let mut seen = std::collections::HashSet::new();
    let mut out = Vec::new();
    for path in sessions {
        if let Ok(rel) = path.strip_prefix(&sessions_dir) {
            seen.insert(rel.to_path_buf());
        }
        out.push(path);
    }
    for path in archived {
        if let Ok(rel) = path.strip_prefix(&archived_dir) {
            if seen.contains(rel) {
                continue;
            }
        }
        out.push(path);
    }
    out
}

/// Parse one session JSONL. Tests feed vendor fixtures here.
#[cfg(test)]
pub(crate) fn parse_reader<R: BufRead>(reader: R, out: &mut Vec<RawUse>) {
    let mut session = SessionParse::default();
    parse_session_reader(reader, &mut session);
    out.extend(session.events);
}

fn parse_session_reader<R: BufRead>(reader: R, session: &mut SessionParse) {
    let mut model = String::from("gpt-5.6-terra");
    let mut prev = Totals::default();
    for line in reader.lines().map_while(Result::ok) {
        if session.session_id.is_none() || session.parent_id.is_none() {
            if line.contains("session_meta")
                || line.contains("forked_from_id")
                || line.contains("parent_thread_id")
            {
                if let Ok(v) = serde_json::from_str::<Value>(&line) {
                    take_meta(&v, &mut session.session_id, &mut session.parent_id);
                }
            }
        }
        if line.contains("\"model\"") {
            if let Ok(v) = serde_json::from_str::<Value>(&line) {
                if let Some(m) = extract_model(&v) {
                    model = m;
                }
            }
        }
        if !line.contains("token_count") {
            continue;
        }
        let Ok(v) = serde_json::from_str::<Value>(&line) else {
            continue;
        };
        let Some(info) = token_info(&v) else {
            continue;
        };
        let last = info.get("last_token_usage");
        let total = info.get("total_token_usage").map(read_usage);
        let advanced = match total {
            None => true,
            Some(now) => {
                now.input != prev.input || now.cached != prev.cached || now.output != prev.output
            }
        };
        let usage = if advanced {
            if let Some(last) = last {
                read_usage(last)
            } else if let Some(now) = total {
                Totals {
                    input: now.input.saturating_sub(prev.input),
                    cached: now.cached.saturating_sub(prev.cached),
                    output: now.output.saturating_sub(prev.output),
                }
            } else {
                continue;
            }
        } else {
            continue;
        };
        if let Some(now) = total {
            prev = now;
        }
        if usage.input == 0 && usage.cached == 0 && usage.output == 0 {
            continue;
        }
        let cached = usage.cached.min(usage.input);
        let input = usage.input.saturating_sub(cached);
        let ts = v.get("timestamp").and_then(|t| t.as_str());
        let Some(date) = ts.and_then(local_ymd_rfc3339) else {
            continue;
        };
        session
            .raw_keys
            .push((usage.input, usage.cached, usage.output));
        session.millis.push(ts.and_then(rfc3339_millis));
        session.events.push(RawUse {
            date,
            source: Source::Codex,
            model: model.clone(),
            tokens: TokenBucket::new(input, usage.output, cached, 0),
            id: ts.map(str::to_string),
        });
    }
}

fn take_meta(v: &Value, session_id: &mut Option<String>, parent_id: &mut Option<String>) {
    if v.get("type").and_then(|t| t.as_str()) != Some("session_meta") {
        return;
    }
    let Some(payload) = v.get("payload") else {
        return;
    };
    if session_id.is_none() {
        *session_id = payload
            .get("id")
            .and_then(|x| x.as_str())
            .filter(|s| !s.is_empty())
            .map(str::to_string);
    }
    if parent_id.is_none() {
        *parent_id = payload
            .get("forked_from_id")
            .and_then(|x| x.as_str())
            .or_else(|| {
                payload
                    .pointer("/source/subagent/thread_spawn/parent_thread_id")
                    .and_then(|x| x.as_str())
            })
            .filter(|s| !s.is_empty())
            .map(str::to_string);
    }
}

fn stitch_replay(sessions: Vec<SessionParse>) -> Vec<RawUse> {
    let mut parent_keys: HashMap<String, Vec<(u64, u64, u64)>> = HashMap::new();
    for session in &sessions {
        if let Some(id) = &session.session_id {
            parent_keys
                .entry(id.clone())
                .or_insert_with(|| session.raw_keys.clone());
        }
    }
    let mut seen = HashSet::new();
    let mut out = Vec::new();
    for session in sessions {
        let skip = replay_skip(&session, &parent_keys);
        for ev in session.events.into_iter().skip(skip) {
            let key = (
                ev.date.clone(),
                ev.model.clone(),
                ev.tokens.input,
                ev.tokens.output,
                ev.tokens.cache_read,
                ev.id.clone(),
            );
            if seen.insert(key) {
                out.push(ev);
            }
        }
    }
    out
}

fn replay_skip(session: &SessionParse, parents: &HashMap<String, Vec<(u64, u64, u64)>>) -> usize {
    let Some(parent_id) = session.parent_id.as_ref() else {
        return 0;
    };
    if session.session_id.as_ref() == Some(parent_id) {
        return 0;
    }
    if let Some(parent) = parents.get(parent_id) {
        let n = prefix_len(parent, &session.raw_keys);
        if n > 0 {
            return n;
        }
    }
    burst_skip_len(&session.millis)
}

fn prefix_len(parent: &[(u64, u64, u64)], child: &[(u64, u64, u64)]) -> usize {
    parent.iter().zip(child).take_while(|(a, b)| a == b).count()
}

fn burst_skip_len(millis: &[Option<i64>]) -> usize {
    if millis.len() < 2 {
        return 0;
    }
    let (Some(first), Some(second)) = (millis[0], millis[1]) else {
        return 0;
    };
    if (second - first).abs() > REPLAY_BURST_PAUSE_MS {
        return 0;
    }
    let mut last = first;
    let mut skip = 1;
    for stamp in millis.iter().skip(1) {
        let Some(now) = *stamp else {
            break;
        };
        if now.saturating_sub(last) > REPLAY_BURST_PAUSE_MS {
            break;
        }
        skip += 1;
        last = now;
    }
    skip
}

fn rfc3339_millis(ts: &str) -> Option<i64> {
    chrono::DateTime::parse_from_rfc3339(ts)
        .ok()
        .map(|d| d.timestamp_millis())
}

fn token_info(v: &Value) -> Option<&Value> {
    let typ = v.get("type").and_then(|t| t.as_str());
    let payload = v.get("payload")?;
    let ptype = payload
        .get("type")
        .and_then(|t| t.as_str())
        .or_else(|| payload.get("payload_type").and_then(|t| t.as_str()));
    if typ == Some("event_msg") && ptype == Some("token_count") {
        return payload.get("info");
    }
    None
}

fn extract_model(v: &Value) -> Option<String> {
    v.pointer("/payload/model")
        .or_else(|| v.pointer("/payload/turn_context/model"))
        .or_else(|| v.pointer("/payload/info/model"))
        .and_then(|m| m.as_str())
        .map(str::to_string)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn ignores_non_token_count_payloads() {
        let v = json!({
            "type": "event_msg",
            "payload": { "type": "agent_message", "info": { "last_token_usage": { "input_tokens": 9 } } }
        });
        assert!(token_info(&v).is_none());
    }

    #[test]
    fn accepts_event_msg_token_count() {
        let v = json!({
            "type": "event_msg",
            "payload": { "type": "token_count", "info": { "last_token_usage": { "input_tokens": 9 } } }
        });
        assert!(token_info(&v).is_some());
    }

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

    // vendor/ccusage/apps/ccusage/test/fixtures/codex/sessions/project-alpha/session-alpha.jsonl
    const VENDOR_CODEX: &str = r#"{"timestamp":"2026-05-13T09:00:00.000Z","type":"turn_context","payload":{"model":"gpt-5.2-codex"}}
{"timestamp":"2026-05-13T09:01:00.000Z","type":"event_msg","payload":{"type":"token_count","info":{"model":"gpt-5.2-codex","last_token_usage":{"input_tokens":1000,"cached_input_tokens":250,"output_tokens":125,"reasoning_output_tokens":75,"total_tokens":1200},"total_token_usage":{"input_tokens":1000,"cached_input_tokens":250,"output_tokens":125,"reasoning_output_tokens":75,"total_tokens":1200}}}}
{"timestamp":"2026-05-14T10:00:00.000Z","type":"event_msg","payload":{"type":"token_count","info":{"model":"gpt-5.3-codex","last_token_usage":{"input_tokens":2500,"cached_input_tokens":500,"output_tokens":300,"reasoning_output_tokens":200,"total_tokens":3000},"total_token_usage":{"input_tokens":3500,"cached_input_tokens":750,"output_tokens":425,"reasoning_output_tokens":275,"total_tokens":4200}}}}
"#;

    #[test]
    fn vendor_fixture_tokens_are_not_doubled() {
        let mut out = Vec::new();
        parse_reader(std::io::Cursor::new(VENDOR_CODEX), &mut out);
        // uncached input = (1000-250)+(2500-500)=2750; cache=750; output=425
        assert_eq!(sum(&out), (2750, 425, 750, 0));
    }

    #[test]
    fn ignores_last_token_usage_when_totals_unchanged() {
        let replay = format!(
            r#"{VENDOR_CODEX}{{"timestamp":"2026-05-14T10:01:00.000Z","type":"event_msg","payload":{{"type":"token_count","info":{{"last_token_usage":{{"input_tokens":2500,"cached_input_tokens":500,"output_tokens":300,"reasoning_output_tokens":200,"total_tokens":3000}},"total_token_usage":{{"input_tokens":3500,"cached_input_tokens":750,"output_tokens":425,"reasoning_output_tokens":275,"total_tokens":4200}}}}}}}}"#
        );
        let mut out = Vec::new();
        parse_reader(std::io::Cursor::new(replay), &mut out);
        assert_eq!(sum(&out), (2750, 425, 750, 0));
    }

    #[test]
    fn vendor_on_disk_matches_inline_when_present() {
        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(
            "vendor/ccusage/apps/ccusage/test/fixtures/codex/sessions/project-alpha/session-alpha.jsonl",
        );
        if !path.is_file() {
            return;
        }
        let mut out = Vec::new();
        parse_reader(BufReader::new(File::open(path).unwrap()), &mut out);
        assert_eq!(sum(&out), (2750, 425, 750, 0));
    }

    fn ev(ts: &str, input: u64, cached: u64, output: u64) -> RawUse {
        RawUse {
            date: "2026-08-01".into(),
            source: Source::Codex,
            model: "gpt-5.6-terra".into(),
            tokens: TokenBucket::new(
                input.saturating_sub(cached.min(input)),
                output,
                cached.min(input),
                0,
            ),
            id: Some(ts.into()),
        }
    }

    #[test]
    fn drops_matching_parent_prefix_only() {
        let parent = SessionParse {
            session_id: Some("parent".into()),
            parent_id: None,
            events: vec![ev("t1", 1000, 250, 10), ev("t2", 500, 100, 5)],
            raw_keys: vec![(1000, 250, 10), (500, 100, 5)],
            millis: vec![Some(1_000), Some(10_000)],
        };
        let child = SessionParse {
            session_id: Some("child".into()),
            parent_id: Some("parent".into()),
            events: vec![
                ev("t1", 1000, 250, 10),
                ev("t2", 500, 100, 5),
                ev("t3", 50, 10, 2),
            ],
            raw_keys: vec![(1000, 250, 10), (500, 100, 5), (50, 10, 2)],
            millis: vec![Some(1_000), Some(10_000), Some(20_000)],
        };
        let out = stitch_replay(vec![parent, child]);
        // parent uncached 750+400 plus child-only 40
        assert_eq!(sum(&out), (1190, 17, 360, 0));
    }

    #[test]
    fn keeps_child_when_prefix_does_not_match() {
        let parent = SessionParse {
            session_id: Some("parent".into()),
            parent_id: None,
            events: vec![ev("t1", 1000, 0, 1)],
            raw_keys: vec![(1000, 0, 1)],
            millis: vec![Some(1_000)],
        };
        let child = SessionParse {
            session_id: Some("child".into()),
            parent_id: Some("parent".into()),
            events: vec![ev("t9", 50, 0, 3)],
            raw_keys: vec![(50, 0, 3)],
            millis: vec![Some(20_000)],
        };
        let out = stitch_replay(vec![parent, child]);
        assert_eq!(sum(&out), (1050, 4, 0, 0));
    }

    #[test]
    fn burst_skips_dense_head_then_keeps_pause() {
        assert_eq!(
            burst_skip_len(&[Some(1_000), Some(1_020), Some(1_040), Some(8_000)]),
            3
        );
        assert_eq!(burst_skip_len(&[Some(1_000), Some(8_000)]), 0);
    }

    #[test]
    fn exact_event_dedup_does_not_double() {
        let a = SessionParse {
            session_id: Some("a".into()),
            parent_id: None,
            events: vec![ev("2026-08-01T00:00:00Z", 100, 10, 5)],
            raw_keys: vec![(100, 10, 5)],
            millis: vec![Some(1)],
        };
        let b = SessionParse {
            session_id: Some("b".into()),
            parent_id: None,
            events: vec![ev("2026-08-01T00:00:00Z", 100, 10, 5)],
            raw_keys: vec![(100, 10, 5)],
            millis: vec![Some(1)],
        };
        let out = stitch_replay(vec![a, b]);
        assert_eq!(sum(&out), (90, 5, 10, 0));
    }
}

fn read_usage(v: &Value) -> Totals {
    Totals {
        input: json_u64(v, "input_tokens"),
        cached: json_u64(v, "cached_input_tokens").max(json_u64(v, "cache_read_input_tokens")),
        output: json_u64(v, "output_tokens"),
    }
}
