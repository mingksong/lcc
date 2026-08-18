use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::PathBuf;

use rayon::prelude::*;
use serde_json::Value;

use super::{json_u64, local_ymd_rfc3339, walk_jsonl, RawUse};
use crate::types::{Source, TokenBucket};

#[derive(Clone, Copy, Default)]
struct Totals {
    input: u64,
    cached: u64,
    output: u64,
}

pub fn scan() -> Vec<RawUse> {
    let files = collect_files();
    crate::adapters::note(&format!("  파일 {}개", files.len()));
    files
        .par_iter()
        .flat_map(|path| {
            let mut out = Vec::new();
            if let Ok(file) = File::open(path) {
                parse_file(BufReader::new(file), &mut out);
            }
            out
        })
        .collect()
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

fn parse_file(reader: BufReader<File>, out: &mut Vec<RawUse>) {
    let mut model = String::from("gpt-5.6-terra");
    let mut prev = Totals::default();
    for line in reader.lines().map_while(Result::ok) {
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
            Some(now) => now.input != prev.input || now.cached != prev.cached || now.output != prev.output,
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
        let Some(date) = v
            .get("timestamp")
            .and_then(|t| t.as_str())
            .and_then(local_ymd_rfc3339)
        else {
            continue;
        };
        out.push(RawUse {
            date,
            source: Source::Codex,
            model: model.clone(),
            tokens: TokenBucket::new(input, usage.output, cached, 0),
            id: None,
        });
    }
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
}

fn read_usage(v: &Value) -> Totals {
    Totals {
        input: json_u64(v, "input_tokens"),
        cached: json_u64(v, "cached_input_tokens")
            .max(json_u64(v, "cache_read_input_tokens")),
        output: json_u64(v, "output_tokens"),
    }
}
