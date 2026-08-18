//! Live local readers. Claude JSONL, Codex JSONL, OpenCode SQLite.
//! No network. Cursor is still empty here.

mod cache;
mod claude;
mod codex;
mod grok;
mod opencode;
pub mod probe;

use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Instant;

use serde::{Deserialize, Serialize};

/// stderr 진행. `--json`이면 기본 끔, `--progress`면 다시 켬.
static SHOW_PROGRESS: AtomicBool = AtomicBool::new(true);

pub fn set_progress(on: bool) {
    SHOW_PROGRESS.store(on, Ordering::Relaxed);
}

use crate::subscription::{Fixture, FixtureDay, FixtureEntries, FixtureLine};
use crate::types::{Source, TokenBucket};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RawUse {
    pub date: String,
    pub source: Source,
    pub model: String,
    pub tokens: TokenBucket,
    pub id: Option<String>,
}

pub(crate) fn dedup_by_id(raw: Vec<RawUse>) -> Vec<RawUse> {
    use std::collections::HashMap;
    let mut keyed: HashMap<(String, Source, String, String), TokenBucket> = HashMap::new();
    let mut rest = Vec::new();
    for ev in raw {
        let Some(id) = ev.id.clone() else {
            rest.push(ev);
            continue;
        };
        let slot = keyed
            .entry((ev.date.clone(), ev.source, ev.model.clone(), id))
            .or_default();
        slot.input = slot.input.max(ev.tokens.input);
        slot.output = slot.output.max(ev.tokens.output);
        slot.cache_read = slot.cache_read.max(ev.tokens.cache_read);
        slot.cache_write = slot.cache_write.max(ev.tokens.cache_write);
    }
    rest.extend(keyed.into_iter().map(|((date, source, model, id), tokens)| {
        RawUse {
            date,
            source,
            model,
            tokens,
            id: Some(id),
        }
    }));
    rest
}

pub(crate) fn note(msg: &str) {
    if !SHOW_PROGRESS.load(Ordering::Relaxed) {
        return;
    }
    use std::io::Write;
    let mut err = std::io::stderr();
    let _ = writeln!(err, "lcc: {msg}");
    let _ = err.flush();
}

pub fn load_live() -> anyhow::Result<Fixture> {
    let start = Instant::now();
    let stats = cache::ScanStats::default();

    note("Claude 세션 읽는 중…");
    let mut ev = claude::scan(&stats);
    note(&format!("  Claude {}줄", ev.len()));

    note("Codex 세션 읽는 중… (파일 많으면 1분 넘게 걸릴 수 있음)");
    let before = ev.len();
    ev.extend(codex::scan(&stats));
    note(&format!("  Codex {}줄", ev.len() - before));

    note("OpenCode DB 읽는 중…");
    let before = ev.len();
    ev.extend(opencode::scan(&stats));
    note(&format!("  OpenCode {}줄", ev.len() - before));

    note("Grok 세션 읽는 중… (~/.grok/sessions/**/updates.jsonl)");
    let before = ev.len();
    ev.extend(grok::scan(&stats));
    note(&format!("  Grok {}줄", ev.len() - before));

    for p in probe::probe_all() {
        if p.kind == probe::ProbeKind::Missing {
            stats.record(cache::Fate::Skipped);
        }
    }

    if ev.is_empty() {
        anyhow::bail!("로컬 기록이 없다. --fixture fixtures/month.json 으로 샘플을 볼 수 있다.");
    }
    note("집계 중…");
    let fx = to_fixture(ev);
    note(&stats.format_line(start.elapsed()));
    Ok(fx)
}

fn to_fixture(events: Vec<RawUse>) -> Fixture {
    let mut acc: BTreeMap<(String, Source, String), TokenBucket> = BTreeMap::new();
    for e in events {
        acc.entry((e.date, e.source, e.model))
            .or_default()
            .add(e.tokens);
    }
    let mut by_day: BTreeMap<String, Vec<(Source, String, TokenBucket)>> = BTreeMap::new();
    for ((date, source, model), tokens) in acc {
        by_day
            .entry(date)
            .or_default()
            .push((source, model, tokens));
    }
    let days = by_day
        .into_iter()
        .map(|(date, rows)| {
            let mut sources = std::collections::HashMap::new();
            let mut grouped: BTreeMap<Source, Vec<FixtureLine>> = BTreeMap::new();
            for (source, model, tokens) in rows {
                grouped.entry(source).or_default().push(FixtureLine { model, tokens });
            }
            for source in Source::LIVE {
                match grouped.remove(&source) {
                    Some(lines) => {
                        sources.insert(source.as_str().into(), Some(FixtureEntries::Many(lines)));
                    }
                    None => {
                        sources.insert(source.as_str().into(), None);
                    }
                }
            }
            FixtureDay { date, sources }
        })
        .collect();
    Fixture { days }
}

pub(crate) fn local_ymd_rfc3339(ts: &str) -> Option<String> {
    let parsed = chrono::DateTime::parse_from_rfc3339(ts).ok()?;
    Some(
        parsed
            .with_timezone(&chrono::Local)
            .format("%Y-%m-%d")
            .to_string(),
    )
}

pub(crate) fn local_ymd_millis(ms: i64) -> Option<String> {
    let dt = chrono::DateTime::from_timestamp_millis(ms)?;
    Some(
        dt.with_timezone(&chrono::Local)
            .format("%Y-%m-%d")
            .to_string(),
    )
}

pub(crate) fn walk_jsonl(root: &std::path::Path, out: &mut Vec<std::path::PathBuf>) {
    walk_jsonl_filtered(root, None, out);
}

pub(crate) fn walk_named_jsonl(
    root: &std::path::Path,
    filename: &str,
    out: &mut Vec<std::path::PathBuf>,
) {
    walk_jsonl_filtered(root, Some(filename), out);
}

fn walk_jsonl_filtered(
    root: &std::path::Path,
    filename: Option<&str>,
    out: &mut Vec<std::path::PathBuf>,
) {
    let Ok(rd) = std::fs::read_dir(root) else {
        return;
    };
    for entry in rd.flatten() {
        let path = entry.path();
        if path.is_dir() {
            walk_jsonl_filtered(&path, filename, out);
        } else if path.extension().and_then(|e| e.to_str()) == Some("jsonl") {
            if let Some(want) = filename {
                if path.file_name().and_then(|n| n.to_str()) != Some(want) {
                    continue;
                }
            }
            out.push(path);
        }
    }
}

pub(crate) fn json_u64(v: &serde_json::Value, key: &str) -> u64 {
    v.get(key)
        .and_then(|n| n.as_u64().or_else(|| n.as_f64().map(|f| f.max(0.0) as u64)))
        .unwrap_or(0)
}
