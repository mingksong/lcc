//! Live local readers. Claude JSONL, Codex JSONL, OpenCode SQLite, Grok JSONL,
//! Cursor usage CSV. No network.

mod cache;
mod claude;
mod codex;
pub mod cursor;
mod grok;
mod ledger;
mod opencode;
pub mod probe;

use std::cell::Cell;
use std::collections::{BTreeMap, HashSet};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Instant;

use chrono::Datelike;

use serde::{Deserialize, Serialize};

/// stderr 진행. `--json`이면 기본 끔, `--progress`면 다시 켬.
static SHOW_PROGRESS: AtomicBool = AtomicBool::new(true);

pub fn set_progress(on: bool) {
    SHOW_PROGRESS.store(on, Ordering::Relaxed);
}

use crate::dateutil::Ymd;
use crate::subscription::{Fixture, FixtureDay, FixtureEntries, FixtureLine};
use crate::types::{Source, TokenBucket};

/// Calendar used for JSONL date bucketing and `--last` "today".
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DisplayTz {
    Local,
    Named(chrono_tz::Tz),
}

thread_local! {
    static DISPLAY_TZ: Cell<DisplayTz> = const { Cell::new(DisplayTz::Local) };
}

pub fn set_display_tz(tz: DisplayTz) {
    DISPLAY_TZ.with(|c| c.set(tz));
}

pub fn display_tz() -> DisplayTz {
    DISPLAY_TZ.with(|c| c.get())
}

impl DisplayTz {
    pub fn parse(name: &str) -> Result<Self, String> {
        let name = name.trim();
        name.parse::<chrono_tz::Tz>()
            .map(Self::Named)
            .map_err(|_| name.to_string())
    }

    /// IANA name when pinned. `None` = machine local (default title stays put).
    pub fn label(self) -> Option<&'static str> {
        match self {
            Self::Local => None,
            Self::Named(tz) => Some(tz.name()),
        }
    }

    pub fn json_name(self) -> &'static str {
        self.label().unwrap_or("local")
    }

    pub fn cache_tag(self) -> String {
        match self {
            Self::Local => "local".into(),
            Self::Named(tz) => tz.name().replace('/', "-"),
        }
    }

    pub fn today(self) -> Ymd {
        let n = match self {
            Self::Local => chrono::Local::now().date_naive(),
            Self::Named(tz) => chrono::Utc::now().with_timezone(&tz).date_naive(),
        };
        Ymd {
            y: n.year(),
            m: n.month(),
            d: n.day(),
        }
    }
}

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
    rest.extend(
        keyed
            .into_iter()
            .map(|((date, source, model, id), tokens)| RawUse {
                date,
                source,
                model,
                tokens,
                id: Some(id),
            }),
    );
    rest
}

/// Workspace rides on `id` as `\u{1e}ws:<slug>` so other adapters stay unchanged.
const WS_MARK: &str = "\u{1e}ws:";

pub(crate) fn workspace_of(id: &Option<String>) -> Option<&str> {
    id.as_deref()
        .and_then(|s| s.split_once(WS_MARK).map(|(_, w)| w))
        .map(str::trim)
        .filter(|w| !w.is_empty())
}

pub(crate) fn stamp_workspace(id: Option<String>, ws: Option<&str>) -> Option<String> {
    let Some(ws) = ws.map(str::trim).filter(|s| !s.is_empty()) else {
        return id;
    };
    if workspace_of(&id).is_some() {
        return id;
    }
    match id {
        Some(base) => Some(format!("{base}{WS_MARK}{ws}")),
        None => Some(format!("{WS_MARK}{ws}")),
    }
}

pub(crate) fn set_workspace(id: Option<String>, ws: Option<&str>) -> Option<String> {
    let base = match id {
        Some(s) => match s.split_once(WS_MARK) {
            Some((head, _)) if !head.is_empty() => Some(head.to_string()),
            Some((_, _)) => None,
            None => Some(s),
        },
        None => None,
    };
    stamp_workspace(base, ws)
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

    note("Cursor CSV 읽는 중…");
    let before = ev.len();
    ev.extend(cursor::scan(&stats));
    note(&format!("  Cursor {}줄", ev.len() - before));

    for p in probe::probe_all() {
        if p.kind == probe::ProbeKind::Missing {
            stats.record(cache::Fate::Skipped);
        }
    }

    let live = ev;
    let (reconciled, ledger_days) = ledger::reconcile(live.clone());
    if reconciled.is_empty() {
        anyhow::bail!("로컬 기록이 없다. --fixture fixtures/month.json 으로 샘플을 볼 수 있다.");
    }
    let live_pairs: HashSet<(String, Source)> =
        live.iter().map(|e| (e.date.clone(), e.source)).collect();
    let mut ev = live;
    ev.extend(
        reconciled
            .into_iter()
            .filter(|e| !live_pairs.contains(&(e.date.clone(), e.source))),
    );
    note("집계 중…");
    let fx = to_fixture(ev);
    note(&format!(
        "{} · 장부 {}일",
        stats.format_line(start.elapsed()),
        ledger_days
    ));
    Ok(fx)
}

pub fn ledger_day_count() -> usize {
    ledger::stored_day_count()
}

pub(crate) fn to_fixture(events: Vec<RawUse>) -> Fixture {
    let mut acc: BTreeMap<(String, Source, String, Option<String>), TokenBucket> = BTreeMap::new();
    for e in events {
        let ws = workspace_of(&e.id).map(str::to_string);
        acc.entry((e.date, e.source, e.model, ws))
            .or_default()
            .add(e.tokens);
    }
    let mut by_day: BTreeMap<String, Vec<(Source, String, Option<String>, TokenBucket)>> =
        BTreeMap::new();
    for ((date, source, model, workspace), tokens) in acc {
        by_day
            .entry(date)
            .or_default()
            .push((source, model, workspace, tokens));
    }
    let days = by_day
        .into_iter()
        .map(|(date, rows)| {
            let mut sources = std::collections::HashMap::new();
            let mut grouped: BTreeMap<Source, Vec<FixtureLine>> = BTreeMap::new();
            for (source, model, workspace, tokens) in rows {
                grouped
                    .entry(source)
                    .or_default()
                    .push(FixtureLine {
                        model,
                        tokens,
                        workspace,
                    });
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

fn ymd_in_display_tz<Tz: chrono::TimeZone>(dt: chrono::DateTime<Tz>) -> String {
    match display_tz() {
        DisplayTz::Local => dt
            .with_timezone(&chrono::Local)
            .format("%Y-%m-%d")
            .to_string(),
        DisplayTz::Named(tz) => dt.with_timezone(&tz).format("%Y-%m-%d").to_string(),
    }
}

pub(crate) fn local_ymd_rfc3339(ts: &str) -> Option<String> {
    let parsed = chrono::DateTime::parse_from_rfc3339(ts).ok()?;
    Some(ymd_in_display_tz(parsed))
}

pub(crate) fn local_ymd_millis(ms: i64) -> Option<String> {
    let dt = chrono::DateTime::from_timestamp_millis(ms)?;
    Some(ymd_in_display_tz(dt))
}

pub(crate) fn local_ymd_secs(secs: i64) -> Option<String> {
    let dt = chrono::DateTime::from_timestamp(secs, 0)?;
    Some(ymd_in_display_tz(dt))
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

#[cfg(test)]
mod tests {
    use super::*;

    struct TzReset;
    impl Drop for TzReset {
        fn drop(&mut self) {
            set_display_tz(DisplayTz::Local);
        }
    }

    fn pin(name: &str) -> TzReset {
        set_display_tz(DisplayTz::parse(name).expect(name));
        TzReset
    }

    #[test]
    fn utc_2330_is_next_day_in_seoul() {
        let _g = pin("Asia/Seoul");
        assert_eq!(
            local_ymd_rfc3339("2026-08-17T23:30:00Z").as_deref(),
            Some("2026-08-18")
        );
        assert_eq!(
            local_ymd_rfc3339("2026-08-17T14:59:59Z").as_deref(),
            Some("2026-08-17")
        );
        assert_eq!(
            local_ymd_rfc3339("2026-08-17T15:00:00Z").as_deref(),
            Some("2026-08-18")
        );
        let ms = chrono::DateTime::parse_from_rfc3339("2026-08-17T23:30:00Z")
            .unwrap()
            .timestamp_millis();
        assert_eq!(local_ymd_millis(ms).as_deref(), Some("2026-08-18"));
        assert_eq!(local_ymd_secs(ms / 1000).as_deref(), Some("2026-08-18"));
    }

    #[test]
    fn utc_2330_stays_same_day_in_utc() {
        let _g = pin("UTC");
        assert_eq!(
            local_ymd_rfc3339("2026-08-17T23:30:00Z").as_deref(),
            Some("2026-08-17")
        );
    }

    #[test]
    fn unknown_iana_is_err_not_panic() {
        assert_eq!(DisplayTz::parse("Not/AZone").unwrap_err(), "Not/AZone");
        assert!(DisplayTz::parse("").is_err());
        assert!(DisplayTz::parse("local").is_err());
    }

    #[test]
    fn default_is_local_and_omits_label() {
        set_display_tz(DisplayTz::Local);
        assert_eq!(display_tz(), DisplayTz::Local);
        assert_eq!(display_tz().label(), None);
        assert_eq!(display_tz().json_name(), "local");
        assert_eq!(display_tz().cache_tag(), "local");
    }
}
