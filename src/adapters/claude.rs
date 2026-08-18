use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::PathBuf;

use rayon::prelude::*;
use serde_json::Value;

use super::{json_u64, local_ymd_rfc3339, walk_jsonl, RawUse};
use crate::types::{Source, TokenBucket};

pub fn scan() -> Vec<RawUse> {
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
            let mut out = Vec::new();
            if let Ok(file) = File::open(path) {
                parse_file(BufReader::new(file), &mut out);
            }
            out
        })
        .collect();
    crate::adapters::dedup_by_id(raw)
}

fn dirs_home() -> Option<PathBuf> {
    std::env::var_os("HOME").map(PathBuf::from)
}

fn parse_file(reader: BufReader<File>, out: &mut Vec<RawUse>) {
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
        out.push(RawUse {
            date,
            source: Source::ClaudeCode,
            model,
            tokens,
            id: message_key(&v),
        });
    }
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
    v.get("timestamp")
        .and_then(|t| t.as_str())
        .or_else(|| v.pointer("/data/message/timestamp").and_then(|t| t.as_str()))
}

fn skip_non_assistant(v: &Value) -> bool {
    let typ = v
        .get("type")
        .and_then(|t| t.as_str())
        .or_else(|| v.pointer("/data/type").and_then(|t| t.as_str()));
    matches!(typ, Some("user") | Some("progress") | Some("system") | Some("tool_result"))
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
