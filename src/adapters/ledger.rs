//! Persistent daily token ledger. Survives deleted source files.
//!
//! Location: `{lcc cache home}/ledger/v{LEDGER_VERSION}/{tz}.json`
//! `LCC_CACHE_DIR` → `{LCC_CACHE_DIR}/ledger/…`. Default home is
//! `~/Library/Caches/lcc` (mac) / `~/.cache/lcc` (else) — sibling of `scan/`.

use std::collections::{BTreeMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use super::cache::PARSER_VERSION;
use super::{display_tz, RawUse};
use crate::types::{Source, TokenBucket};

pub const LEDGER_VERSION: u32 = 1;

type Key = (String, Source, String);

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct LedgerFile {
    pub ledger_version: u32,
    pub parser_version: u32,
    pub tz: String,
    /// date → source → model → tokens
    #[serde(default)]
    pub days: BTreeMap<String, BTreeMap<String, BTreeMap<String, TokenBucket>>>,
}

impl LedgerFile {
    fn fresh(parser_version: u32, tz: &str) -> Self {
        Self {
            ledger_version: LEDGER_VERSION,
            parser_version,
            tz: tz.to_string(),
            days: BTreeMap::new(),
        }
    }

    fn compatible(&self, parser_version: u32, tz: &str) -> bool {
        self.ledger_version == LEDGER_VERSION
            && self.parser_version == parser_version
            && self.tz == tz
    }

    pub fn day_count(&self) -> usize {
        self.days.len()
    }

    fn to_map(&self) -> BTreeMap<Key, TokenBucket> {
        let mut out = BTreeMap::new();
        for (date, sources) in &self.days {
            for (src_name, models) in sources {
                let Some(source) = Source::parse(src_name) else {
                    continue;
                };
                for (model, tokens) in models {
                    out.insert((date.clone(), source, model.clone()), *tokens);
                }
            }
        }
        out
    }

    fn replace_from_map(&mut self, map: &BTreeMap<Key, TokenBucket>) {
        self.days.clear();
        for ((date, source, model), tokens) in map {
            self.days
                .entry(date.clone())
                .or_default()
                .entry(source.as_str().to_string())
                .or_default()
                .insert(model.clone(), *tokens);
        }
    }
}

pub fn ledger_dir() -> PathBuf {
    lcc_home().join("ledger")
}

fn lcc_home() -> PathBuf {
    if let Some(dir) = std::env::var_os("LCC_CACHE_DIR") {
        return PathBuf::from(dir);
    }
    #[cfg(target_os = "macos")]
    {
        if let Some(home) = std::env::var_os("HOME") {
            return PathBuf::from(home).join("Library/Caches/lcc");
        }
    }
    if let Some(xdg) = std::env::var_os("XDG_CACHE_HOME") {
        return PathBuf::from(xdg).join("lcc");
    }
    if let Some(home) = std::env::var_os("HOME") {
        return PathBuf::from(home).join(".cache/lcc");
    }
    std::env::temp_dir().join("lcc")
}

fn ledger_path(dir: &Path, tz: &str) -> PathBuf {
    dir.join(format!("v{LEDGER_VERSION}"))
        .join(format!("{tz}.json"))
}

pub fn load_in(dir: &Path, parser_version: u32, tz: &str) -> LedgerFile {
    let raw = match fs::read(ledger_path(dir, tz)) {
        Ok(b) => b,
        Err(_) => return LedgerFile::fresh(parser_version, tz),
    };
    match serde_json::from_slice::<LedgerFile>(&raw) {
        Ok(file) if file.compatible(parser_version, tz) => file,
        _ => LedgerFile::fresh(parser_version, tz),
    }
}

pub fn store_in(dir: &Path, file: &LedgerFile) {
    let dest = ledger_path(dir, &file.tz);
    if let Some(parent) = dest.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let tmp = dest.with_extension("json.tmp");
    if let Ok(bytes) = serde_json::to_vec(file) {
        if fs::write(&tmp, bytes).is_ok() {
            let _ = fs::rename(&tmp, dest);
        }
    }
}

fn aggregate(events: &[RawUse]) -> BTreeMap<Key, TokenBucket> {
    let mut acc: BTreeMap<Key, TokenBucket> = BTreeMap::new();
    for e in events {
        acc.entry((e.date.clone(), e.source, e.model.clone()))
            .or_default()
            .add(e.tokens);
    }
    acc
}

/// Live (date, source) replaces that pair entirely. Dates/sources only in the
/// ledger stay. Same key is never added.
fn merge_write(
    ledger: &BTreeMap<Key, TokenBucket>,
    live: &BTreeMap<Key, TokenBucket>,
) -> BTreeMap<Key, TokenBucket> {
    let live_pairs: HashSet<(&str, Source)> =
        live.keys().map(|(d, s, _)| (d.as_str(), *s)).collect();
    let mut out = BTreeMap::new();
    for (k, v) in ledger {
        if !live_pairs.contains(&(k.0.as_str(), k.1)) {
            out.insert(k.clone(), *v);
        }
    }
    for (k, v) in live {
        out.insert(k.clone(), *v);
    }
    out
}

fn merge_read(
    ledger: &BTreeMap<Key, TokenBucket>,
    live: &BTreeMap<Key, TokenBucket>,
) -> BTreeMap<Key, TokenBucket> {
    merge_write(ledger, live)
}

fn to_raw(map: BTreeMap<Key, TokenBucket>) -> Vec<RawUse> {
    map.into_iter()
        .map(|((date, source, model), tokens)| RawUse {
            date,
            source,
            model,
            tokens,
            id: None,
        })
        .collect()
}

/// Persist live days, then return live ∪ ledger-only (live wins per date+source).
pub fn reconcile_in(
    live: Vec<RawUse>,
    dir: &Path,
    parser_version: u32,
    tz: &str,
) -> (Vec<RawUse>, usize) {
    let live_map = aggregate(&live);
    let stored = load_in(dir, parser_version, tz);
    let merged = merge_write(&stored.to_map(), &live_map);
    let mut next = LedgerFile::fresh(parser_version, tz);
    next.replace_from_map(&merged);
    store_in(dir, &next);
    let days = next.day_count();
    (to_raw(merge_read(&next.to_map(), &live_map)), days)
}

pub fn reconcile(live: Vec<RawUse>) -> (Vec<RawUse>, usize) {
    reconcile_in(
        live,
        &ledger_dir(),
        PARSER_VERSION,
        &display_tz().cache_tag(),
    )
}

/// Unique dates in the on-disk ledger for the current tz/parser. 0 if missing.
pub fn stored_day_count() -> usize {
    load_in(&ledger_dir(), PARSER_VERSION, &display_tz().cache_tag()).day_count()
}

#[cfg(test)]
pub(crate) fn input_on(rows: &[RawUse], date: &str) -> u64 {
    rows.iter()
        .filter(|r| r.date == date)
        .map(|r| r.tokens.input)
        .sum()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs::File;
    use std::io::{BufReader, Write};
    use std::time::{SystemTime, UNIX_EPOCH};

    use crate::adapters::{set_display_tz, DisplayTz};

    const DAY_A: &str = r#"{"timestamp":"2026-01-09T10:00:00.000Z","sessionId":"session-a","message":{"role":"assistant","id":"msg-a-1","model":"claude-sonnet-4-20250514","usage":{"input_tokens":100,"output_tokens":50,"cache_creation_input_tokens":25,"cache_read_input_tokens":10}},"requestId":"req-a-1","costUSD":0.12,"version":"1.0.0"}
{"timestamp":"2026-01-09T12:30:00.000Z","sessionId":"session-a","message":{"role":"assistant","id":"msg-a-2","model":"claude-opus-4-20250514","usage":{"input_tokens":200,"output_tokens":75,"cache_creation_input_tokens":50,"cache_read_input_tokens":20}},"requestId":"req-a-2","costUSD":0.34,"version":"1.0.0"}
"#;

    const DAY_B: &str = r#"{"timestamp":"2026-01-10T09:15:00.000Z","sessionId":"session-b","message":{"role":"assistant","id":"msg-b-1","model":"claude-sonnet-4-20250514","usage":{"input_tokens":300,"output_tokens":125,"cache_creation_input_tokens":0,"cache_read_input_tokens":40}},"requestId":"req-b-1","costUSD":0.56,"version":"1.1.0"}
"#;

    const DAY_B_EDITED: &str = r#"{"timestamp":"2026-01-10T09:15:00.000Z","sessionId":"session-b","message":{"role":"assistant","id":"msg-b-1","model":"claude-sonnet-4-20250514","usage":{"input_tokens":50,"output_tokens":10,"cache_creation_input_tokens":0,"cache_read_input_tokens":1}},"requestId":"req-b-1","costUSD":0.01,"version":"1.1.0"}
"#;

    struct TzReset;
    impl Drop for TzReset {
        fn drop(&mut self) {
            set_display_tz(DisplayTz::Local);
        }
    }

    fn pin_utc() -> TzReset {
        set_display_tz(DisplayTz::parse("UTC").unwrap());
        TzReset
    }

    fn scratch(name: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let p = std::env::temp_dir().join(format!("lcc-w4-{name}-{nanos}"));
        fs::create_dir_all(&p).unwrap();
        p
    }

    fn write_jsonl(dir: &Path, name: &str, body: &str) -> PathBuf {
        let path = dir.join(name);
        let mut f = File::create(&path).unwrap();
        f.write_all(body.as_bytes()).unwrap();
        f.flush().unwrap();
        path
    }

    fn scan_dir(dir: &Path) -> Vec<RawUse> {
        let mut files = Vec::new();
        crate::adapters::walk_jsonl(dir, &mut files);
        files.sort();
        let mut out = Vec::new();
        for path in files {
            let file = File::open(&path).unwrap();
            crate::adapters::claude::parse_reader(BufReader::new(file), &mut out);
        }
        crate::adapters::dedup_by_id(out)
    }

    fn run(dir: &Path, ledger: &Path, version: u32) -> (Vec<RawUse>, usize) {
        reconcile_in(scan_dir(dir), ledger, version, "UTC")
    }

    #[test]
    fn deleted_day_input_stays_and_remaining_day_live_wins() {
        let _tz = pin_utc();
        let root = scratch("delete");
        let files = root.join("files");
        let ledger = root.join("ledger");
        fs::create_dir_all(&files).unwrap();
        write_jsonl(&files, "day-a.jsonl", DAY_A);
        write_jsonl(&files, "day-b.jsonl", DAY_B);

        let (first, days1) = run(&files, &ledger, PARSER_VERSION);
        assert_eq!(input_on(&first, "2026-01-09"), 300);
        assert_eq!(input_on(&first, "2026-01-10"), 300);
        assert_eq!(days1, 2);

        fs::remove_file(files.join("day-a.jsonl")).unwrap();
        let (after_del, days2) = run(&files, &ledger, PARSER_VERSION);
        assert_eq!(input_on(&after_del, "2026-01-09"), 300, "deleted day stays");
        assert_eq!(input_on(&after_del, "2026-01-10"), 300);
        assert_eq!(days2, 2);
        assert_eq!(
            input_on(&after_del, "2026-01-09") + input_on(&after_del, "2026-01-10"),
            600,
            "no double count"
        );

        write_jsonl(&files, "day-b.jsonl", DAY_B_EDITED);
        let (after_edit, _) = run(&files, &ledger, PARSER_VERSION);
        assert_eq!(input_on(&after_edit, "2026-01-10"), 50, "live wins");
        assert_eq!(input_on(&after_edit, "2026-01-09"), 300);
        assert_ne!(input_on(&after_edit, "2026-01-10"), 300);

        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn live_plus_ledger_same_day_does_not_add() {
        let _tz = pin_utc();
        let root = scratch("nodedup");
        let files = root.join("files");
        let ledger = root.join("ledger");
        fs::create_dir_all(&files).unwrap();
        write_jsonl(&files, "day-a.jsonl", DAY_A);
        write_jsonl(&files, "day-b.jsonl", DAY_B);
        let (a, _) = run(&files, &ledger, PARSER_VERSION);
        let (b, _) = run(&files, &ledger, PARSER_VERSION);
        assert_eq!(input_on(&a, "2026-01-09"), input_on(&b, "2026-01-09"));
        assert_eq!(input_on(&a, "2026-01-09"), 300);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn parser_version_bump_drops_old_ledger() {
        let _tz = pin_utc();
        let root = scratch("ver");
        let files = root.join("files");
        let ledger = root.join("ledger");
        fs::create_dir_all(&files).unwrap();
        write_jsonl(&files, "day-a.jsonl", DAY_A);
        write_jsonl(&files, "day-b.jsonl", DAY_B);
        let _ = run(&files, &ledger, PARSER_VERSION);
        fs::remove_file(files.join("day-a.jsonl")).unwrap();
        let (after, days) = run(&files, &ledger, PARSER_VERSION + 1);
        assert_eq!(input_on(&after, "2026-01-09"), 0);
        assert_eq!(input_on(&after, "2026-01-10"), 300);
        assert_eq!(days, 1);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn empty_live_keeps_ledger() {
        let _tz = pin_utc();
        let root = scratch("empty");
        let files = root.join("files");
        let ledger = root.join("ledger");
        fs::create_dir_all(&files).unwrap();
        write_jsonl(&files, "day-a.jsonl", DAY_A);
        let _ = run(&files, &ledger, PARSER_VERSION);
        fs::remove_file(files.join("day-a.jsonl")).unwrap();
        let (after, days) = run(&files, &ledger, PARSER_VERSION);
        assert_eq!(input_on(&after, "2026-01-09"), 300);
        assert_eq!(days, 1);
        let _ = fs::remove_dir_all(&root);
    }
}
