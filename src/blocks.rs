//! Claude 5h session windows. Static snapshot — no loop.
//!
//! Gap rule pointer: vendor/ccusage/rust/crates/ccusage/src/blocks.rs:75
//! (`since_start > session_duration || since_last > session_duration`).
//! Duration: vendor/ccusage/rust/crates/ccusage-core/src/lib.rs:53 (`5.0`).
//! Start floor: vendor/ccusage/rust/crates/ccusage-core/src/date_utils.rs:58-60
//! (UTC epoch hour).

use std::collections::HashMap;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};

use chrono::{TimeZone, Utc};
use serde::Serialize;
use serde_json::Value;

use crate::adapters::{self, DisplayTz};
use crate::dateutil::Ymd;
use crate::pricing;
use crate::render::{self, Align, Style};
use crate::types::TokenBucket;

/// ccusage `DEFAULT_SESSION_DURATION_HOURS`.
pub const SESSION_HOURS: f64 = 5.0;
const MILLIS_PER_HOUR: i64 = 3_600_000;
const SESSION_MS: i64 = 5 * MILLIS_PER_HOUR;
const MILLIS_PER_MINUTE: i64 = 60_000;

#[derive(Debug, Clone)]
pub struct TimedUse {
    pub ts_ms: i64,
    pub model: String,
    pub tokens: TokenBucket,
    pub id: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct SessionBlock {
    pub start_ms: i64,
    pub end_ms: i64,
    pub actual_end_ms: Option<i64>,
    pub active: bool,
    pub tokens: TokenBucket,
    pub cost: f64,
    pub burn_per_hour: Option<f64>,
    pub remaining_minutes: Option<i64>,
}

impl SessionBlock {
    pub fn start_ymd(&self, tz: DisplayTz) -> Ymd {
        ymd_of(self.start_ms, tz)
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct BlockJson {
    pub start: String,
    pub end: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub actual_end: Option<String>,
    pub active: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remaining_minutes: Option<i64>,
    pub input: u64,
    pub output: u64,
    pub cache_read: u64,
    pub cache_write: u64,
    pub cost: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub burn_per_hour: Option<f64>,
}

/// UTC hour floor — same as ccusage `TimestampMs::floor_to_hour`.
pub fn floor_to_hour(ms: i64) -> i64 {
    ms.div_euclid(MILLIS_PER_HOUR) * MILLIS_PER_HOUR
}

/// Identify 5h windows. `now_ms` is injected so remaining/active is test-locked.
pub fn identify(mut entries: Vec<TimedUse>, now_ms: i64) -> Vec<SessionBlock> {
    if entries.is_empty() {
        return Vec::new();
    }
    entries.sort_by_key(|e| e.ts_ms);
    let mut blocks = Vec::new();
    let mut current_start: Option<i64> = None;
    let mut current = Vec::new();

    for entry in entries {
        if let Some(start) = current_start {
            let last = current.last().map(|e: &TimedUse| e.ts_ms).unwrap_or(start);
            let since_start = entry.ts_ms.saturating_sub(start);
            let since_last = entry.ts_ms.saturating_sub(last);
            if since_start > SESSION_MS || since_last > SESSION_MS {
                blocks.push(finish(start, std::mem::take(&mut current), now_ms));
                current_start = Some(floor_to_hour(entry.ts_ms));
            }
        } else {
            current_start = Some(floor_to_hour(entry.ts_ms));
        }
        current.push(entry);
    }
    if let Some(start) = current_start {
        if !current.is_empty() {
            blocks.push(finish(start, current, now_ms));
        }
    }
    blocks
}

fn finish(start: i64, entries: Vec<TimedUse>, now_ms: i64) -> SessionBlock {
    let end = start.saturating_add(SESSION_MS);
    let first = entries.first().map(|e| e.ts_ms);
    let last = entries.last().map(|e| e.ts_ms);
    let active = last.is_some_and(|t| now_ms.saturating_sub(t) < SESSION_MS && now_ms < end);
    let mut tokens = TokenBucket::default();
    let mut cost = 0.0;
    for e in &entries {
        tokens.add(e.tokens);
        if let Ok(c) = pricing::cost(
            &e.model,
            e.tokens.input,
            e.tokens.output,
            e.tokens.cache_read,
            e.tokens.cache_write,
        ) {
            cost += c;
        }
    }
    let burn_per_hour = match (first, last) {
        (Some(a), Some(b)) if b > a => {
            let minutes = (b - a) as f64 / MILLIS_PER_MINUTE as f64;
            if minutes > 0.0 {
                Some(cost / minutes * 60.0)
            } else {
                None
            }
        }
        _ => None,
    };
    let remaining_minutes = if active {
        Some((end.saturating_sub(now_ms)).div_euclid(MILLIS_PER_MINUTE))
    } else {
        None
    };
    SessionBlock {
        start_ms: start,
        end_ms: end,
        actual_end_ms: last,
        active,
        tokens,
        cost,
        burn_per_hour,
        remaining_minutes,
    }
}

pub fn filter_since(
    blocks: Vec<SessionBlock>,
    since: Option<Ymd>,
    tz: DisplayTz,
) -> Vec<SessionBlock> {
    let Some(since) = since else {
        return blocks;
    };
    blocks
        .into_iter()
        .filter(|b| b.start_ymd(tz) >= since)
        .collect()
}

pub fn load(fixture: Option<&Path>) -> anyhow::Result<Vec<TimedUse>> {
    match fixture {
        Some(path) => parse_jsonl_file(path),
        None => Ok(scan_live()),
    }
}

fn scan_live() -> Vec<TimedUse> {
    let mut files = Vec::new();
    if let Some(home) = std::env::var_os("HOME").map(PathBuf::from) {
        adapters::walk_jsonl(&home.join(".claude/projects"), &mut files);
        let xdg = std::env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .unwrap_or_else(|| home.join(".config"));
        adapters::walk_jsonl(&xdg.join("claude/projects"), &mut files);
    }
    adapters::note(&format!("  Claude 파일 {}개", files.len()));
    let mut out = Vec::new();
    for path in files {
        if let Ok(file) = File::open(&path) {
            parse_reader(BufReader::new(file), &mut out);
        }
    }
    adapters::note(&format!("  Claude {}줄", out.len()));
    dedup(out)
}

fn parse_jsonl_file(path: &Path) -> anyhow::Result<Vec<TimedUse>> {
    let file =
        File::open(path).map_err(|e| anyhow::anyhow!("read fixture {}: {e}", path.display()))?;
    let mut out = Vec::new();
    parse_reader(BufReader::new(file), &mut out);
    Ok(dedup(out))
}

fn parse_reader<R: BufRead>(reader: R, out: &mut Vec<TimedUse>) {
    for line in reader.lines().map_while(Result::ok) {
        if let Some(ev) = parse_line(&line) {
            out.push(ev);
        }
    }
}

fn parse_line(line: &str) -> Option<TimedUse> {
    if !line.contains("\"usage\"") {
        return None;
    }
    let v: Value = serde_json::from_str(line).ok()?;
    if sidechain(&v) || skip_non_assistant(&v) {
        return None;
    }
    let usage = usage_obj(&v)?;
    let model = model_of(&v)?;
    if model == "<synthetic>" {
        return None;
    }
    let ts_ms = timestamp_ms(&v)?;
    let tokens = TokenBucket::new(
        adapters::json_u64(usage, "input_tokens"),
        adapters::json_u64(usage, "output_tokens"),
        adapters::json_u64(usage, "cache_read_input_tokens"),
        cache_write(usage),
    );
    if tokens.input == 0 && tokens.output == 0 && tokens.cache_read == 0 && tokens.cache_write == 0
    {
        return None;
    }
    Some(TimedUse {
        ts_ms,
        model,
        tokens,
        id: message_key(&v),
    })
}

fn timestamp_ms(v: &Value) -> Option<i64> {
    let raw = v.get("timestamp").and_then(|t| t.as_str()).or_else(|| {
        v.pointer("/data/message/timestamp")
            .and_then(|t| t.as_str())
    })?;
    chrono::DateTime::parse_from_rfc3339(raw)
        .ok()
        .map(|dt| dt.timestamp_millis())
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
    let flat = adapters::json_u64(usage, "cache_creation_input_tokens");
    if flat > 0 {
        return flat;
    }
    let Some(cc) = usage.get("cache_creation") else {
        return 0;
    };
    adapters::json_u64(cc, "ephemeral_5m_input_tokens")
        + adapters::json_u64(cc, "ephemeral_1h_input_tokens")
}

fn dedup(raw: Vec<TimedUse>) -> Vec<TimedUse> {
    let mut keyed: HashMap<String, TimedUse> = HashMap::new();
    let mut rest = Vec::new();
    for ev in raw {
        let Some(id) = ev.id.clone() else {
            rest.push(ev);
            continue;
        };
        keyed
            .entry(id)
            .and_modify(|old| {
                old.tokens.input = old.tokens.input.max(ev.tokens.input);
                old.tokens.output = old.tokens.output.max(ev.tokens.output);
                old.tokens.cache_read = old.tokens.cache_read.max(ev.tokens.cache_read);
                old.tokens.cache_write = old.tokens.cache_write.max(ev.tokens.cache_write);
                if ev.ts_ms < old.ts_ms {
                    old.ts_ms = ev.ts_ms;
                }
            })
            .or_insert(ev);
    }
    rest.extend(keyed.into_values());
    rest
}

fn utc_ms(ms: i64) -> chrono::DateTime<Utc> {
    Utc.timestamp_millis_opt(ms)
        .single()
        .unwrap_or_else(|| Utc.timestamp_opt(0, 0).single().unwrap())
}

fn ymd_of(ms: i64, tz: DisplayTz) -> Ymd {
    let dt = utc_ms(ms);
    let n = match tz {
        DisplayTz::Local => dt.with_timezone(&chrono::Local).date_naive(),
        DisplayTz::Named(named) => dt.with_timezone(&named).date_naive(),
    };
    use chrono::Datelike;
    Ymd {
        y: n.year(),
        m: n.month(),
        d: n.day(),
    }
}

fn rfc3339_utc(ms: i64) -> String {
    utc_ms(ms).format("%Y-%m-%dT%H:%M:%SZ").to_string()
}

fn fmt_local(ms: i64, tz: DisplayTz) -> String {
    let dt = utc_ms(ms);
    match tz {
        DisplayTz::Local => dt
            .with_timezone(&chrono::Local)
            .format("%Y-%m-%d %H:%M")
            .to_string(),
        DisplayTz::Named(named) => dt
            .with_timezone(&named)
            .format("%Y-%m-%d %H:%M")
            .to_string(),
    }
}

fn fmt_remaining(minutes: i64) -> String {
    let h = minutes / 60;
    let m = minutes.rem_euclid(60);
    if h > 0 {
        format!("{h}h {m}m")
    } else {
        format!("{m}m")
    }
}

pub fn render_table(blocks: &[SessionBlock], style: Style, tz: DisplayTz) -> String {
    let mut title = vec!["Claude 5시간 창"];
    let tz_label;
    if let Some(name) = tz.label() {
        tz_label = format!("표시 {name}");
        title.push(tz_label.as_str());
    }
    let mut out = render::box_title(&title, style);
    if blocks.is_empty() {
        out.push_str("Claude 세션 없음\n");
        return out;
    }
    let headers = [
        "시작",
        "끝/남은",
        "입력",
        "출력",
        "캐시읽기",
        "정가",
        "burn",
    ];
    let aligns = [
        Align::Left,
        Align::Left,
        Align::Right,
        Align::Right,
        Align::Right,
        Align::Right,
        Align::Right,
    ];
    let rows: Vec<Vec<String>> = blocks
        .iter()
        .map(|b| {
            let end_or_left = if let Some(mins) = b.remaining_minutes {
                fmt_remaining(mins)
            } else {
                fmt_local(b.end_ms, tz)
            };
            let burn = match b.burn_per_hour {
                Some(v) => format!("{}/h", render::money(v)),
                None => "—".into(),
            };
            vec![
                fmt_local(b.start_ms, tz),
                end_or_left,
                crate::compact::compact_u64(b.tokens.input).painted(style.color),
                crate::compact::compact_u64(b.tokens.output).painted(style.color),
                crate::compact::compact_u64(b.tokens.cache_read).painted(style.color),
                render::money(b.cost),
                burn,
            ]
        })
        .collect();
    out.push_str(&render::table(&headers, &aligns, &rows, style));
    out
}

pub fn render_json(blocks: &[SessionBlock]) -> String {
    let rows: Vec<BlockJson> = blocks.iter().map(block_json).collect();
    let mut s = serde_json::to_string_pretty(&rows).unwrap_or_else(|_| "[]".into());
    s.push('\n');
    s
}

fn block_json(b: &SessionBlock) -> BlockJson {
    BlockJson {
        start: rfc3339_utc(b.start_ms),
        end: rfc3339_utc(b.end_ms),
        actual_end: b.actual_end_ms.map(rfc3339_utc),
        active: b.active,
        remaining_minutes: b.remaining_minutes,
        input: b.tokens.input,
        output: b.tokens.output,
        cache_read: b.tokens.cache_read,
        cache_write: b.tokens.cache_write,
        cost: b.cost,
        burn_per_hour: b.burn_per_hour,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    fn ev(ts: &str, model: &str, input: u64, output: u64, cache_read: u64) -> TimedUse {
        TimedUse {
            ts_ms: chrono::DateTime::parse_from_rfc3339(ts)
                .unwrap()
                .timestamp_millis(),
            model: model.into(),
            tokens: TokenBucket::new(input, output, cache_read, 0),
            id: None,
        }
    }

    fn ms(ts: &str) -> i64 {
        chrono::DateTime::parse_from_rfc3339(ts)
            .unwrap()
            .timestamp_millis()
    }

    #[test]
    fn floor_to_hour_is_utc_epoch() {
        assert_eq!(
            floor_to_hour(ms("2026-08-10T10:30:00Z")),
            ms("2026-08-10T10:00:00Z")
        );
        assert_eq!(
            floor_to_hour(ms("2026-08-10T10:00:00Z")),
            ms("2026-08-10T10:00:00Z")
        );
        assert_eq!(
            floor_to_hour(ms("2026-08-10T10:59:59.999Z")),
            ms("2026-08-10T10:00:00Z")
        );
    }

    #[test]
    fn gap_over_5h_starts_new_window() {
        let now = ms("2026-08-18T00:00:00Z");
        let blocks = identify(
            vec![
                ev(
                    "2026-08-10T10:30:00Z",
                    "claude-opus-4-6",
                    100_000,
                    1_000,
                    50_000,
                ),
                ev(
                    "2026-08-10T12:00:00Z",
                    "claude-opus-4-6",
                    200_000,
                    2_000,
                    10_000,
                ),
                ev(
                    "2026-08-11T09:15:00Z",
                    "claude-sonnet-4-6",
                    400_000,
                    4_000,
                    80_000,
                ),
                ev(
                    "2026-08-11T10:00:00Z",
                    "claude-sonnet-4-6",
                    100_000,
                    1_000,
                    20_000,
                ),
            ],
            now,
        );
        assert_eq!(blocks.len(), 2);
        assert_eq!(blocks[0].start_ms, ms("2026-08-10T10:00:00Z"));
        assert_eq!(blocks[0].end_ms, ms("2026-08-10T15:00:00Z"));
        assert_eq!(blocks[0].tokens.input, 300_000);
        assert_eq!(blocks[0].tokens.output, 3_000);
        assert_eq!(blocks[0].tokens.cache_read, 60_000);
        assert!((blocks[0].cost - 4.815).abs() < 1e-9);
        assert_eq!(blocks[1].start_ms, ms("2026-08-11T09:00:00Z"));
        assert_eq!(blocks[1].end_ms, ms("2026-08-11T14:00:00Z"));
        assert_eq!(blocks[1].tokens.input, 500_000);
        assert!(!blocks[0].active);
        assert!(!blocks[1].active);
    }

    #[test]
    fn within_5h_stays_one_window() {
        let now = ms("2026-08-18T00:00:00Z");
        let blocks = identify(
            vec![
                ev("2026-08-10T10:30:00Z", "claude-opus-4-6", 1, 1, 0),
                ev("2026-08-10T14:59:00Z", "claude-opus-4-6", 1, 1, 0),
            ],
            now,
        );
        assert_eq!(blocks.len(), 1);
        assert_eq!(blocks[0].start_ms, ms("2026-08-10T10:00:00Z"));
    }

    #[test]
    fn since_start_over_5h_splits_even_if_last_close() {
        let now = ms("2026-08-18T00:00:00Z");
        let blocks = identify(
            vec![
                ev("2026-08-10T10:30:00Z", "claude-opus-4-6", 1, 0, 0),
                ev("2026-08-10T14:30:00Z", "claude-opus-4-6", 1, 0, 0),
                ev("2026-08-10T15:00:00.001Z", "claude-opus-4-6", 1, 0, 0),
            ],
            now,
        );
        assert_eq!(blocks.len(), 2);
        assert_eq!(blocks[0].start_ms, ms("2026-08-10T10:00:00Z"));
        assert_eq!(blocks[1].start_ms, ms("2026-08-10T15:00:00Z"));
        assert_eq!(blocks[1].tokens.input, 1);
    }

    #[test]
    fn exactly_5h_from_start_stays_same_window() {
        let now = ms("2026-08-18T00:00:00Z");
        let blocks = identify(
            vec![
                ev("2026-08-10T10:00:00Z", "claude-opus-4-6", 1, 0, 0),
                ev("2026-08-10T15:00:00Z", "claude-opus-4-6", 2, 0, 0),
            ],
            now,
        );
        assert_eq!(blocks.len(), 1);
        assert_eq!(blocks[0].tokens.input, 3);
    }

    #[test]
    fn burn_is_cost_per_hour() {
        let now = ms("2026-08-18T00:00:00Z");
        let blocks = identify(
            vec![
                ev(
                    "2026-08-10T10:30:00Z",
                    "claude-opus-4-6",
                    100_000,
                    1_000,
                    50_000,
                ),
                ev(
                    "2026-08-10T12:00:00Z",
                    "claude-opus-4-6",
                    200_000,
                    2_000,
                    10_000,
                ),
            ],
            now,
        );
        let burn = blocks[0].burn_per_hour.expect("burn");
        // 90m, cost 4.815 → 4.815 / 90 * 60 = 3.21
        assert!((burn - 3.21).abs() < 1e-9);
    }

    #[test]
    fn active_remaining_locked() {
        let now = ms("2026-08-10T13:00:00Z");
        let blocks = identify(
            vec![
                ev("2026-08-10T10:30:00Z", "claude-opus-4-6", 100_000, 1_000, 0),
                ev("2026-08-10T12:00:00Z", "claude-opus-4-6", 200_000, 2_000, 0),
            ],
            now,
        );
        assert_eq!(blocks.len(), 1);
        assert!(blocks[0].active);
        assert_eq!(blocks[0].remaining_minutes, Some(120));
    }

    #[test]
    fn jsonl_skips_sidechain_and_codex_shape() {
        let src = r#"{"timestamp":"2026-08-10T10:30:00.000Z","message":{"role":"assistant","id":"a","model":"claude-opus-4-6","usage":{"input_tokens":10,"output_tokens":1,"cache_read_input_tokens":0}},"requestId":"r1"}
{"timestamp":"2026-08-10T11:00:00.000Z","type":"user","isSidechain":true,"message":{"id":"skip","model":"claude-opus-4-6","usage":{"input_tokens":999999,"output_tokens":999,"cache_read_input_tokens":999}},"requestId":"skip"}
{"timestamp":"2026-08-10T11:30:00.000Z","type":"event_msg","payload":{"type":"token_count","info":{"last_token_usage":{"input_tokens":99999,"output_tokens":9}}}}
"#;
        let mut out = Vec::new();
        parse_reader(Cursor::new(src), &mut out);
        assert_eq!(out.len(), 1);
        assert_eq!(out[0].tokens.input, 10);
    }
}
