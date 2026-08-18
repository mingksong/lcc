//! Per-file parse cache. Key: abs path + size + mtime(sec) + parser version.
//!
//! Location (mac): `~/Library/Caches/lcc/scan/v{PARSER_VERSION}/{tz}/{source}/{hash}.json`
//! Override: `LCC_CACHE_DIR`.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

use super::RawUse;
use crate::types::Source;

/// Bump to invalidate every cached file (PLAN: version bump → full rescan).
/// v2: date strings honor `--timezone` / `[display].timezone`.
pub const PARSER_VERSION: u32 = 2;

#[derive(Debug, Default)]
pub struct ScanStats {
    pub changed: AtomicUsize,
    pub reused: AtomicUsize,
    pub skipped: AtomicUsize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fate {
    Changed,
    Reused,
    Skipped,
}

impl ScanStats {
    pub fn record(&self, fate: Fate) {
        match fate {
            Fate::Changed => self.changed.fetch_add(1, Ordering::Relaxed),
            Fate::Reused => self.reused.fetch_add(1, Ordering::Relaxed),
            Fate::Skipped => self.skipped.fetch_add(1, Ordering::Relaxed),
        };
    }

    pub fn snapshot(&self) -> (usize, usize, usize) {
        (
            self.changed.load(Ordering::Relaxed),
            self.reused.load(Ordering::Relaxed),
            self.skipped.load(Ordering::Relaxed),
        )
    }

    pub fn format_line(&self, elapsed: Duration) -> String {
        let (changed, reused, skipped) = self.snapshot();
        format!(
            "스캔 {:.1}s · 변경 {} · 재사용 {} · 건너뜀 {}",
            elapsed.as_secs_f64(),
            changed,
            reused,
            skipped
        )
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CachedFile {
    pub parser_version: u32,
    pub path: String,
    pub size: u64,
    pub mtime_sec: i64,
    pub events: Vec<RawUse>,
    #[serde(default)]
    pub session_id: Option<String>,
    #[serde(default)]
    pub parent_id: Option<String>,
    #[serde(default)]
    pub raw_keys: Vec<(u64, u64, u64)>,
    #[serde(default)]
    pub millis: Vec<Option<i64>>,
}

impl CachedFile {
    pub fn from_events(events: Vec<RawUse>) -> Self {
        Self {
            events,
            ..Self::default()
        }
    }
}

pub fn cache_root() -> PathBuf {
    if let Some(dir) = std::env::var_os("LCC_CACHE_DIR") {
        return PathBuf::from(dir);
    }
    #[cfg(target_os = "macos")]
    {
        if let Some(home) = std::env::var_os("HOME") {
            return PathBuf::from(home).join("Library/Caches/lcc/scan");
        }
    }
    if let Some(xdg) = std::env::var_os("XDG_CACHE_HOME") {
        return PathBuf::from(xdg).join("lcc/scan");
    }
    if let Some(home) = std::env::var_os("HOME") {
        return PathBuf::from(home).join(".cache/lcc/scan");
    }
    std::env::temp_dir().join("lcc-scan")
}

fn fingerprint(path: &Path) -> Option<(String, u64, i64)> {
    let meta = fs::metadata(path).ok()?;
    let size = meta.len();
    let mtime_sec = meta
        .modified()
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map(|d| d.as_secs() as i64)?;
    let abs = fs::canonicalize(path)
        .unwrap_or_else(|_| path.to_path_buf())
        .to_string_lossy()
        .into_owned();
    Some((abs, size, mtime_sec))
}

fn fnv1a64_hex(s: &str) -> String {
    let mut h: u64 = 0xcbf29ce484222325;
    for b in s.as_bytes() {
        h ^= *b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    format!("{h:016x}")
}

fn cache_path(root: &Path, abs: &str, source: Source, version: u32) -> PathBuf {
    root.join(format!("v{version}"))
        .join(super::display_tz().cache_tag())
        .join(source.as_str())
        .join(format!("{}.json", fnv1a64_hex(abs)))
}

pub fn load_hit_in(
    root: &Path,
    path: &Path,
    source: Source,
    version: u32,
) -> Option<CachedFile> {
    let (abs, size, mtime_sec) = fingerprint(path)?;
    let raw = fs::read(cache_path(root, &abs, source, version)).ok()?;
    let cached: CachedFile = serde_json::from_slice(&raw).ok()?;
    if cached.parser_version != version {
        return None;
    }
    if cached.path != abs || cached.size != size || cached.mtime_sec != mtime_sec {
        return None;
    }
    Some(cached)
}

pub fn store_in(root: &Path, cached: &CachedFile, source: Source, version: u32) {
    let dest = cache_path(root, &cached.path, source, version);
    if let Some(dir) = dest.parent() {
        let _ = fs::create_dir_all(dir);
    }
    let tmp = dest.with_extension("json.tmp");
    if let Ok(bytes) = serde_json::to_vec(cached) {
        if fs::write(&tmp, bytes).is_ok() {
            let _ = fs::rename(&tmp, dest);
        }
    }
}

/// Empty / unreadable → `Skipped`. Matching cache → `Reused`. Else parse + store → `Changed`.
pub fn read_or_parse_in<F>(
    root: &Path,
    path: &Path,
    source: Source,
    version: u32,
    parse: F,
) -> (Option<CachedFile>, Fate)
where
    F: FnOnce(&Path) -> Option<CachedFile>,
{
    let Some((abs, size, mtime_sec)) = fingerprint(path) else {
        return (None, Fate::Skipped);
    };
    if size == 0 {
        return (None, Fate::Skipped);
    }
    if let Some(hit) = load_hit_in(root, path, source, version) {
        return (Some(hit), Fate::Reused);
    }
    match parse(path) {
        None => (None, Fate::Skipped),
        Some(mut blob) => {
            blob.parser_version = version;
            blob.path = abs;
            blob.size = size;
            blob.mtime_sec = mtime_sec;
            store_in(root, &blob, source, version);
            (Some(blob), Fate::Changed)
        }
    }
}

pub fn read_or_parse<F>(path: &Path, source: Source, parse: F) -> (Option<CachedFile>, Fate)
where
    F: FnOnce(&Path) -> Option<CachedFile>,
{
    read_or_parse_in(&cache_root(), path, source, PARSER_VERSION, parse)
}

pub fn map_file<F, T>(
    path: &Path,
    source: Source,
    stats: &ScanStats,
    parse: F,
    project: impl FnOnce(CachedFile) -> T,
) -> Option<T>
where
    F: FnOnce(&Path) -> Option<CachedFile>,
{
    let (blob, fate) = read_or_parse(path, source, parse);
    stats.record(fate);
    blob.map(project)
}

#[cfg(test)]
pub(crate) fn token_sum(rows: &[RawUse]) -> (u64, u64, u64, u64) {
    rows.iter().fold((0, 0, 0, 0), |a, r| {
        (
            a.0 + r.tokens.input,
            a.1 + r.tokens.output,
            a.2 + r.tokens.cache_read,
            a.3 + r.tokens.cache_write,
        )
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs::File;
    use std::io::{BufReader, Write};
    use std::sync::atomic::AtomicUsize;
    use std::time::SystemTime;

    const VENDOR_CLAUDE: &str = r#"{"timestamp":"2026-01-09T10:00:00.000Z","sessionId":"session-alpha","message":{"role":"assistant","id":"msg-alpha-1","model":"claude-sonnet-4-20250514","usage":{"input_tokens":100,"output_tokens":50,"cache_creation_input_tokens":25,"cache_read_input_tokens":10}},"requestId":"req-alpha-1","costUSD":0.12,"version":"1.0.0"}
{"timestamp":"2026-01-09T12:30:00.000Z","sessionId":"session-alpha","message":{"role":"assistant","id":"msg-alpha-2","model":"claude-opus-4-20250514","usage":{"input_tokens":200,"output_tokens":75,"cache_creation_input_tokens":50,"cache_read_input_tokens":20,"speed":"fast"}},"requestId":"req-alpha-2","costUSD":0.34,"version":"1.0.0"}
{"timestamp":"2026-01-10T09:15:00.000Z","sessionId":"session-alpha","message":{"role":"assistant","id":"msg-alpha-3","model":"claude-sonnet-4-20250514","usage":{"input_tokens":300,"output_tokens":125,"cache_creation_input_tokens":0,"cache_read_input_tokens":40}},"requestId":"req-alpha-3","costUSD":0.56,"version":"1.1.0"}
{"timestamp":"2026-02-03T08:00:00.000Z","sessionId":"session-beta","message":{"role":"assistant","id":"msg-beta-1","model":"claude-haiku-4-5-20251001","usage":{"input_tokens":50,"output_tokens":25,"cache_creation_input_tokens":5,"cache_read_input_tokens":15}},"requestId":"req-beta-1","costUSD":0.03,"version":"1.0.0"}
{"timestamp":"2026-02-03T11:45:00.000Z","sessionId":"session-beta","message":{"role":"assistant","id":"msg-beta-2","model":"claude-haiku-4-5-20251001","usage":{"input_tokens":80,"output_tokens":35,"cache_creation_input_tokens":10,"cache_read_input_tokens":25}},"requestId":"req-beta-2","costUSD":0.04,"version":"1.0.0"}
"#;

    fn scratch(name: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let p = std::env::temp_dir().join(format!("lcc-w2-{name}-{nanos}"));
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

    fn parse_claude_counted<'a>(
        parses: &'a AtomicUsize,
    ) -> impl Fn(&Path) -> Option<CachedFile> + 'a {
        move |path: &Path| {
            parses.fetch_add(1, Ordering::Relaxed);
            let file = File::open(path).ok()?;
            let mut out = Vec::new();
            super::super::claude::parse_reader(BufReader::new(file), &mut out);
            Some(CachedFile::from_events(out))
        }
    }

    #[test]
    fn second_scan_hits_and_keeps_token_sum() {
        let root = scratch("twice");
        let cache = root.join("cache");
        let file = write_jsonl(&root, "a.jsonl", VENDOR_CLAUDE);
        let parses = AtomicUsize::new(0);

        let (first, fate1) = read_or_parse_in(
            &cache,
            &file,
            Source::ClaudeCode,
            PARSER_VERSION,
            parse_claude_counted(&parses),
        );
        let (second, fate2) = read_or_parse_in(
            &cache,
            &file,
            Source::ClaudeCode,
            PARSER_VERSION,
            parse_claude_counted(&parses),
        );

        assert_eq!(fate1, Fate::Changed);
        assert_eq!(fate2, Fate::Reused);
        assert_eq!(parses.load(Ordering::Relaxed), 1);
        let a = first.unwrap().events;
        let b = second.unwrap().events;
        assert_eq!(token_sum(&a), (730, 310, 110, 90));
        assert_eq!(token_sum(&a), token_sum(&b));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn size_change_misses() {
        let root = scratch("size");
        let cache = root.join("cache");
        let file = write_jsonl(&root, "a.jsonl", VENDOR_CLAUDE);
        let parses = AtomicUsize::new(0);

        let _ = read_or_parse_in(
            &cache,
            &file,
            Source::ClaudeCode,
            PARSER_VERSION,
            parse_claude_counted(&parses),
        );
        let mut extra = File::options().append(true).open(&file).unwrap();
        extra.write_all(b"\n").unwrap();
        extra.flush().unwrap();
        drop(extra);

        let (_, fate) = read_or_parse_in(
            &cache,
            &file,
            Source::ClaudeCode,
            PARSER_VERSION,
            parse_claude_counted(&parses),
        );
        assert_eq!(fate, Fate::Changed);
        assert_eq!(parses.load(Ordering::Relaxed), 2);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn mtime_change_misses() {
        let root = scratch("mtime");
        let cache = root.join("cache");
        let file = write_jsonl(&root, "a.jsonl", VENDOR_CLAUDE);
        let parses = AtomicUsize::new(0);

        let _ = read_or_parse_in(
            &cache,
            &file,
            Source::ClaudeCode,
            PARSER_VERSION,
            parse_claude_counted(&parses),
        );
        let handle = File::options().write(true).open(&file).unwrap();
        let later = SystemTime::now() + Duration::from_secs(5);
        handle.set_modified(later).unwrap();
        drop(handle);

        let (_, fate) = read_or_parse_in(
            &cache,
            &file,
            Source::ClaudeCode,
            PARSER_VERSION,
            parse_claude_counted(&parses),
        );
        assert_eq!(fate, Fate::Changed);
        assert_eq!(parses.load(Ordering::Relaxed), 2);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn parser_version_bump_misses() {
        let root = scratch("ver");
        let cache = root.join("cache");
        let file = write_jsonl(&root, "a.jsonl", VENDOR_CLAUDE);
        let parses = AtomicUsize::new(0);

        let _ = read_or_parse_in(
            &cache,
            &file,
            Source::ClaudeCode,
            PARSER_VERSION,
            parse_claude_counted(&parses),
        );
        assert!(load_hit_in(&cache, &file, Source::ClaudeCode, PARSER_VERSION + 1).is_none());
        let (_, fate) = read_or_parse_in(
            &cache,
            &file,
            Source::ClaudeCode,
            PARSER_VERSION + 1,
            parse_claude_counted(&parses),
        );
        assert_eq!(fate, Fate::Changed);
        assert_eq!(parses.load(Ordering::Relaxed), 2);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn corrupt_cache_reparses_only_that_file() {
        let root = scratch("corrupt");
        let cache = root.join("cache");
        let file = write_jsonl(&root, "a.jsonl", VENDOR_CLAUDE);
        let parses = AtomicUsize::new(0);
        let (first, _) = read_or_parse_in(
            &cache,
            &file,
            Source::ClaudeCode,
            PARSER_VERSION,
            parse_claude_counted(&parses),
        );
        let blob = first.unwrap();
        let dest = cache_path(&cache, &blob.path, Source::ClaudeCode, PARSER_VERSION);
        fs::write(&dest, b"{not-json").unwrap();

        let (again, fate) = read_or_parse_in(
            &cache,
            &file,
            Source::ClaudeCode,
            PARSER_VERSION,
            parse_claude_counted(&parses),
        );
        assert_eq!(fate, Fate::Changed);
        assert_eq!(token_sum(&again.unwrap().events), (730, 310, 110, 90));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn empty_file_is_skipped() {
        let root = scratch("empty");
        let cache = root.join("cache");
        let file = write_jsonl(&root, "empty.jsonl", "");
        let parses = AtomicUsize::new(0);
        let (blob, fate) = read_or_parse_in(
            &cache,
            &file,
            Source::ClaudeCode,
            PARSER_VERSION,
            parse_claude_counted(&parses),
        );
        assert_eq!(fate, Fate::Skipped);
        assert!(blob.is_none());
        assert_eq!(parses.load(Ordering::Relaxed), 0);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn fixture_dir_two_files_second_pass_all_hits() {
        let root = scratch("dir");
        let cache = root.join("cache");
        let a = write_jsonl(&root, "a.jsonl", VENDOR_CLAUDE);
        let b = write_jsonl(&root, "b.jsonl", VENDOR_CLAUDE);
        let parses = AtomicUsize::new(0);
        let mut hits = 0;
        let mut sum1 = (0, 0, 0, 0);
        for path in [&a, &b] {
            let (blob, fate) = read_or_parse_in(
                &cache,
                path,
                Source::ClaudeCode,
                PARSER_VERSION,
                parse_claude_counted(&parses),
            );
            assert_eq!(fate, Fate::Changed);
            let ev = blob.unwrap().events;
            let s = token_sum(&ev);
            sum1.0 += s.0;
            sum1.1 += s.1;
            sum1.2 += s.2;
            sum1.3 += s.3;
        }
        let mut sum2 = (0, 0, 0, 0);
        for path in [&a, &b] {
            let (blob, fate) = read_or_parse_in(
                &cache,
                path,
                Source::ClaudeCode,
                PARSER_VERSION,
                parse_claude_counted(&parses),
            );
            if fate == Fate::Reused {
                hits += 1;
            }
            let ev = blob.unwrap().events;
            let s = token_sum(&ev);
            sum2.0 += s.0;
            sum2.1 += s.1;
            sum2.2 += s.2;
            sum2.3 += s.3;
        }
        assert!(hits > 0);
        assert_eq!(hits, 2);
        assert_eq!(parses.load(Ordering::Relaxed), 2);
        assert_eq!(sum1, sum2);
        assert_eq!(sum1, (1460, 620, 220, 180));
        let _ = fs::remove_dir_all(&root);
    }
}
