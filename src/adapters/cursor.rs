//! Local Cursor usage CSV. No HTTP, cookies, or cursor.com.

use std::cell::RefCell;
use std::path::{Path, PathBuf};

use super::cache::{self, CachedFile, ScanStats};
use super::{local_ymd_millis, local_ymd_rfc3339, RawUse};
use crate::types::{Source, TokenBucket};

thread_local! {
    static CLI_CSV: RefCell<Option<PathBuf>> = const { RefCell::new(None) };
}

pub fn set_cursor_csv(path: Option<PathBuf>) {
    CLI_CSV.with(|slot| *slot.borrow_mut() = path);
}

pub fn discover_paths() -> Vec<PathBuf> {
    if let Some(path) = explicit_csv() {
        return vec![path];
    }
    tokscale_cache_csvs()
}

fn explicit_csv() -> Option<PathBuf> {
    let cli = CLI_CSV.with(|slot| slot.borrow().clone());
    if let Some(path) = cli {
        if !path.as_os_str().is_empty() {
            return Some(path);
        }
    }
    let env = std::env::var_os("CURSOR_CSV").map(PathBuf::from)?;
    if env.as_os_str().is_empty() {
        None
    } else {
        Some(env)
    }
}

fn tokscale_cache_csvs() -> Vec<PathBuf> {
    let home = std::env::var_os("HOME").map(PathBuf::from);
    let xdg = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(|| home.map(|h| h.join(".config")));
    let Some(dir) = xdg.map(|x| x.join("tokscale/cursor-cache")) else {
        return Vec::new();
    };
    list_usage_csvs(&dir)
}

fn list_usage_csvs(dir: &Path) -> Vec<PathBuf> {
    let Ok(rd) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut files: Vec<PathBuf> = rd
        .flatten()
        .map(|e| e.path())
        .filter(|p| {
            let name = p.file_name().and_then(|n| n.to_str()).unwrap_or("");
            p.is_file() && name.starts_with("usage") && name.ends_with(".csv")
        })
        .collect();
    files.sort();
    files
}

pub fn scan(stats: &ScanStats) -> Vec<RawUse> {
    let paths = discover_paths();
    crate::adapters::note(&format!(
        "  파일 {}개",
        paths.iter().filter(|p| p.is_file()).count()
    ));
    let mut out = Vec::new();
    for path in paths {
        if !path.is_file() {
            stats.record(cache::Fate::Skipped);
            continue;
        }
        let rows = cache::map_file(
            &path,
            Source::Cursor,
            stats,
            |p| {
                let rows = parse_path(p);
                Some(CachedFile::from_events(rows))
            },
            |blob| blob.events,
        )
        .unwrap_or_default();
        out.extend(rows);
    }
    out
}

pub fn parse_path(path: &Path) -> Vec<RawUse> {
    let Ok(text) = std::fs::read_to_string(path) else {
        return Vec::new();
    };
    parse_csv(&text)
}

fn parse_csv(text: &str) -> Vec<RawUse> {
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let mut lines = text.lines();
    let Some(header) = lines.next() else {
        return Vec::new();
    };
    let cols = match column_map(header) {
        Some(c) => c,
        None => return Vec::new(),
    };
    let mut out = Vec::new();
    for line in lines {
        if line.trim().is_empty() {
            continue;
        }
        let Some(ev) = parse_row(&cols, line) else {
            continue;
        };
        out.push(ev);
    }
    out
}

struct Cols {
    date: usize,
    model: usize,
    input_with_write: usize,
    input_no_write: usize,
    cache_read: usize,
    output: usize,
}

fn column_map(header: &str) -> Option<Cols> {
    let fields = parse_csv_line(header);
    let find = |want: &str| {
        fields
            .iter()
            .position(|f| cell(f).eq_ignore_ascii_case(want))
    };
    Some(Cols {
        date: find("Date")?,
        model: find("Model")?,
        input_with_write: find("Input (w/ Cache Write)")?,
        input_no_write: find("Input (w/o Cache Write)")?,
        cache_read: find("Cache Read")?,
        output: find("Output Tokens")?,
    })
}

fn parse_row(cols: &Cols, line: &str) -> Option<RawUse> {
    let fields = parse_csv_line(line);
    let get = |i: usize| fields.get(i).map(|s| cell(s)).unwrap_or("");
    let date = parse_cursor_date(get(cols.date))?;
    let model = get(cols.model);
    if model.is_empty() {
        return None;
    }
    let with_write = parse_i64(get(cols.input_with_write));
    let input = parse_i64(get(cols.input_no_write)).max(0) as u64;
    let cache_read = parse_i64(get(cols.cache_read)).max(0) as u64;
    let output = parse_i64(get(cols.output)).max(0) as u64;
    let cache_write = (with_write - parse_i64(get(cols.input_no_write))).max(0) as u64;
    if input == 0 && output == 0 && cache_read == 0 && cache_write == 0 {
        return None;
    }
    Some(RawUse {
        date,
        source: Source::Cursor,
        model: model.to_string(),
        tokens: TokenBucket::new(input, output, cache_read, cache_write),
        id: None,
    })
}

fn parse_cursor_date(raw: &str) -> Option<String> {
    if let Some(ymd) = local_ymd_rfc3339(raw) {
        return Some(ymd);
    }
    if !raw.ends_with('Z') {
        if let Some(ymd) = local_ymd_rfc3339(&format!("{raw}Z")) {
            return Some(ymd);
        }
    }
    let date = chrono::NaiveDate::parse_from_str(raw, "%Y-%m-%d").ok()?;
    let noon = date.and_hms_opt(12, 0, 0)?;
    let ms = noon.and_utc().timestamp_millis();
    local_ymd_millis(ms)
}

fn parse_i64(s: &str) -> i64 {
    let cleaned: String = s.chars().filter(|c| *c != ',' && *c != '"').collect();
    cleaned.trim().parse().unwrap_or(0)
}

fn cell(s: &str) -> &str {
    s.trim().trim_matches('"').trim()
}

fn parse_csv_line(line: &str) -> Vec<&str> {
    let mut fields = Vec::new();
    let mut start = 0;
    let mut in_quotes = false;
    let bytes = line.as_bytes();
    for (i, &b) in bytes.iter().enumerate() {
        match b {
            b'"' => in_quotes = !in_quotes,
            b',' if !in_quotes => {
                fields.push(&line[start..i]);
                start = i + 1;
            }
            _ => {}
        }
    }
    if start <= line.len() {
        fields.push(&line[start..]);
    }
    fields
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::adapters::{set_display_tz, DisplayTz};
    use crate::dateutil::Ymd;
    use crate::report::{self, Filter, Period};
    use crate::subscription::{Config, Fixture};
    use crate::types::Source;

    const FIXTURE: &str = "fixtures/cursor-usage.csv";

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
    fn fixture_csv_token_sums_are_pinned() {
        let rows = parse_path(Path::new(FIXTURE));
        assert_eq!(rows.len(), 2);
        assert_eq!(sum(&rows), (1_500_000, 300_000, 6_000_000, 1_500_000));
        assert!(rows.iter().all(|r| r.source == Source::Cursor));
        assert!(rows.iter().all(|r| r.model == "gpt-5.6-terra"));
    }

    #[test]
    fn cost_column_is_ignored() {
        let rows = parse_path(Path::new(FIXTURE));
        assert_eq!(rows[0].tokens.input, 1_000_000);
        assert_eq!(rows[0].tokens.cache_write, 1_000_000);
    }

    #[test]
    fn missing_file_is_empty_not_fatal() {
        assert!(parse_path(Path::new("/no/such/cursor-usage.csv")).is_empty());
    }

    #[test]
    fn utc_2330_is_next_day_in_seoul() {
        let _g = pin("Asia/Seoul");
        let csv = "Date,Model,Input (w/ Cache Write),Input (w/o Cache Write),Cache Read,Output Tokens,Total Tokens,Cost\n\
2026-08-17T23:30:00.000Z,gpt-5.6-terra,10,5,1,2,18,$0\n";
        let rows = parse_csv(csv);
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].date, "2026-08-18");
        assert_eq!(rows[0].tokens.input, 5);
        assert_eq!(rows[0].tokens.cache_write, 5);
    }

    #[test]
    fn v3_quoted_kind_with_comma_still_maps() {
        let csv = "Date,Cloud Agent ID,Automation ID,Kind,Model,Max Mode,Input (w/ Cache Write),Input (w/o Cache Write),Cache Read,Output Tokens,Total Tokens,Cost\n\
\"2026-08-17T12:00:00.000Z\",\"bc-1\",\"\",\"Errored, No Charge\",\"gpt-5.6-terra\",\"Yes\",\"20\",\"8\",\"3\",\"4\",\"35\",\"-\"\n";
        let rows = parse_csv(csv);
        assert_eq!(rows.len(), 1);
        assert_eq!(sum(&rows), (8, 4, 3, 12));
    }

    #[test]
    fn unknown_header_yields_no_rows() {
        let csv = "day,name,tokens\n2026-08-17,gpt-5.6-terra,10\n";
        assert!(parse_csv(csv).is_empty());
    }

    #[test]
    fn month_fixture_has_no_cursor_vendor_row() {
        let fx = Fixture::load(Path::new("fixtures/month.json")).unwrap();
        let win = report::window_for(&fx, Period::Monthly).unwrap();
        let vendors = report::source_rows(&fx, win).unwrap();
        assert!(vendors.iter().all(|(s, _, _)| *s != Source::Cursor));
    }

    #[test]
    fn fixture_csv_makes_cursor_vendor_row_and_delta() {
        let ev = parse_path(Path::new(FIXTURE));
        let fx = crate::adapters::to_fixture(ev);
        let today = Ymd::parse("2026-08-18").unwrap();
        let text = report::render_json(
            &Config::bundled(),
            &fx,
            Period::Monthly,
            &Filter::none(),
            today,
        )
        .unwrap();
        let v: serde_json::Value = serde_json::from_str(&text).unwrap();
        let vendors = v["vendors"].as_array().unwrap();
        let cursor = vendors
            .iter()
            .find(|r| r["vendor"] == "Cursor")
            .expect("Cursor vendor row");
        assert_eq!(cursor["input"], 1_500_000);
        assert_eq!(cursor["output"], 300_000);
        assert_eq!(cursor["cache_read"], 6_000_000);
        assert_eq!(cursor["cache_write"], 1_500_000);
        let api = cursor["api_usd"].as_f64().unwrap();
        assert!((api - 25.875).abs() < 1e-9, "api={api}");
        let sub = v["subscriptions"]
            .as_array()
            .unwrap()
            .iter()
            .find(|r| r["vendor"] == "Cursor")
            .unwrap();
        assert!(sub["api"].as_f64().is_some());
        assert!(sub["delta"].as_f64().is_some());
        let delta = sub["delta"].as_f64().unwrap();
        assert!((delta - (25.875 - 200.0)).abs() < 1e-6, "delta={delta}");
    }

    #[test]
    fn list_usage_csvs_only_reads_usage_prefix() {
        let dir = std::env::temp_dir().join(format!("lcc-cursor-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("usage.csv"), "x").unwrap();
        std::fs::write(dir.join("usage.work.csv"), "x").unwrap();
        std::fs::write(dir.join("other.csv"), "x").unwrap();
        let found = list_usage_csvs(&dir);
        assert_eq!(found.len(), 2);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
