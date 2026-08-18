//! `~/.grok/sessions/**/updates.jsonl` — `turn_completed` usage (ccusage grok adapter).

use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::PathBuf;

use rayon::prelude::*;
use serde_json::Value;

use super::cache::{self, CachedFile, ScanStats};
use super::{json_u64, local_ymd_millis, local_ymd_rfc3339, walk_named_jsonl, RawUse};
use crate::types::{Source, TokenBucket};

pub fn scan(stats: &ScanStats) -> Vec<RawUse> {
    let mut files = Vec::new();
    if let Some(home) = std::env::var_os("HOME").map(PathBuf::from) {
        let root = std::env::var_os("GROK_HOME")
            .map(PathBuf::from)
            .unwrap_or_else(|| home.join(".grok"));
        walk_named_jsonl(&root.join("sessions"), "updates.jsonl", &mut files);
    }
    crate::adapters::note(&format!("  파일 {}개", files.len()));
    let raw: Vec<RawUse> = files
        .par_iter()
        .flat_map(|path| {
            cache::map_file(
                path,
                Source::Grok,
                stats,
                |p| {
                    let file = File::open(p).ok()?;
                    let mut out = Vec::new();
                    parse_reader(BufReader::new(file), &mut out);
                    Some(CachedFile::from_events(out))
                },
                |blob| blob.events,
            )
            .unwrap_or_default()
        })
        .collect();
    crate::adapters::dedup_by_id(raw)
}

pub(crate) fn parse_reader<R: BufRead>(reader: R, out: &mut Vec<RawUse>) {
    for line in reader.lines().map_while(Result::ok) {
        if !line.contains("turn_completed") || !line.contains("usage") {
            continue;
        }
        let Ok(v) = serde_json::from_str::<Value>(&line) else {
            continue;
        };
        let Some(update) = v.pointer("/params/update") else {
            continue;
        };
        if update.get("sessionUpdate").and_then(|s| s.as_str()) != Some("turn_completed") {
            continue;
        }
        let Some(usage) = update.get("usage") else {
            continue;
        };
        let date = timestamp_date(&v, update);
        let Some(date) = date else {
            continue;
        };
        let event_id = v
            .pointer("/params/_meta/eventId")
            .and_then(|x| x.as_str())
            .map(str::to_string);
        let rows = model_rows(usage);
        for (model, input, output, cache_read, cache_write) in rows {
            let cache_read = cache_read.min(input);
            let cache_write = cache_write.min(input.saturating_sub(cache_read));
            let input = input.saturating_sub(cache_read).saturating_sub(cache_write);
            if input == 0 && output == 0 && cache_read == 0 && cache_write == 0 {
                continue;
            }
            out.push(RawUse {
                date: date.clone(),
                source: Source::Grok,
                model,
                tokens: TokenBucket::new(input, output, cache_read, cache_write),
                id: event_id.clone(),
            });
        }
    }
}

fn model_rows(usage: &Value) -> Vec<(String, u64, u64, u64, u64)> {
    if let Some(map) = usage.get("modelUsage").and_then(|m| m.as_object()) {
        if !map.is_empty() {
            return map
                .iter()
                .map(|(name, row)| {
                    (
                        name.clone(),
                        camel_or_snake(row, "inputTokens", "input_tokens"),
                        camel_or_snake(row, "outputTokens", "output_tokens"),
                        camel_or_snake(row, "cachedReadTokens", "cached_read_tokens"),
                        camel_or_snake(row, "cacheCreationTokens", "cache_creation_tokens"),
                    )
                })
                .collect();
        }
    }
    vec![(
        "grok-4.6".into(),
        camel_or_snake(usage, "inputTokens", "input_tokens"),
        camel_or_snake(usage, "outputTokens", "output_tokens"),
        camel_or_snake(usage, "cachedReadTokens", "cached_read_tokens"),
        camel_or_snake(usage, "cacheCreationTokens", "cache_creation_tokens"),
    )]
}

fn camel_or_snake(v: &Value, camel: &str, snake: &str) -> u64 {
    let n = json_u64(v, camel);
    if n > 0 {
        n
    } else {
        json_u64(v, snake)
    }
}

fn timestamp_date(v: &Value, update: &Value) -> Option<String> {
    if let Some(n) = v.get("timestamp").and_then(|t| t.as_i64()) {
        return unix_to_date(n);
    }
    if let Some(s) = v.get("timestamp").and_then(|t| t.as_str()) {
        return local_ymd_rfc3339(s);
    }
    if let Some(n) = v
        .pointer("/params/_meta/agentTimestampMs")
        .and_then(|t| t.as_i64())
    {
        return unix_to_date(n);
    }
    let _ = update;
    None
}

fn unix_to_date(n: i64) -> Option<String> {
    if n >= 100_000_000_000 {
        local_ymd_millis(n)
    } else {
        let dt = chrono::DateTime::from_timestamp(n, 0)?;
        Some(
            dt.with_timezone(&chrono::Local)
                .format("%Y-%m-%d")
                .to_string(),
        )
    }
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

    const TURN: &str = r#"{"timestamp":1786887661,"method":"_x.ai/session/update","params":{"sessionId":"s1","update":{"sessionUpdate":"turn_completed","usage":{"inputTokens":354647,"outputTokens":5877,"cachedReadTokens":291456,"cacheCreationTokens":0,"modelUsage":{"grok-4.6-build":{"inputTokens":354647,"outputTokens":5877,"cachedReadTokens":291456,"cacheCreationTokens":0}}}},"_meta":{"eventId":"evt-1","agentTimestampMs":1786887661135}}}"#;

    #[test]
    fn splits_cache_out_of_input_once() {
        let mut out = Vec::new();
        parse_reader(Cursor::new(TURN), &mut out);
        let out = crate::adapters::dedup_by_id(out);
        // uncached = 354647-291456 = 63191
        assert_eq!(sum(&out), (63191, 5877, 291456, 0));
    }

    #[test]
    fn duplicate_event_id_does_not_double() {
        let replay = format!("{TURN}\n{TURN}");
        let mut out = Vec::new();
        parse_reader(Cursor::new(replay), &mut out);
        let out = crate::adapters::dedup_by_id(out);
        assert_eq!(sum(&out), (63191, 5877, 291456, 0));
    }
}

