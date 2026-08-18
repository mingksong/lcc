use std::collections::HashMap;
use std::path::Path;

use serde::Deserialize;
use thiserror::Error;

use crate::pricing::{self, PricingError};
use crate::types::{Source, TokenBucket};

const BUNDLED_CONFIG: &str = include_str!("../example.lcc.toml");

#[derive(Debug, Error)]
pub enum ConfigError {
    #[error("config: {0}")]
    Parse(String),
    #[error("no config at {} — run `lcc init`", path.display())]
    Missing { path: std::path::PathBuf },
    #[error("cannot find config path (set HOME or XDG_CONFIG_HOME, or pass --config)")]
    NoHome,
    #[error("read {}: {source}", path.display())]
    Io {
        path: std::path::PathBuf,
        #[source]
        source: std::io::Error,
    },
    #[error("write {}: {source}", path.display())]
    Write {
        path: std::path::PathBuf,
        #[source]
        source: std::io::Error,
    },
}

#[derive(Debug, Clone, Deserialize)]
pub struct Plan {
    #[serde(default)]
    pub usd_per_month: f64,
    #[serde(default = "default_accounts")]
    pub accounts: u32,
    #[serde(default)]
    pub include_in_total: bool,
}

impl Default for Plan {
    fn default() -> Self {
        Self {
            usd_per_month: 0.0,
            accounts: 1,
            include_in_total: false,
        }
    }
}

fn default_accounts() -> u32 {
    1
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct Subscriptions {
    #[serde(default)]
    pub claude_code: Plan,
    #[serde(default)]
    pub codex: Plan,
    #[serde(default)]
    pub cursor: Plan,
    #[serde(default)]
    pub opencode: Plan,
    #[serde(default)]
    pub grok: Plan,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct Display {
    pub timezone: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Config {
    pub subscriptions: Subscriptions,
    #[serde(default)]
    pub display: Display,
}

impl Config {
    pub fn parse(toml_src: &str) -> Result<Self, ConfigError> {
        toml::from_str(toml_src).map_err(|e| ConfigError::Parse(e.to_string()))
    }

    pub fn bundled() -> Self {
        Self::parse(BUNDLED_CONFIG).expect("bundled example.lcc.toml")
    }

    pub fn load(path: Option<&Path>) -> Result<Self, ConfigError> {
        let path = match path {
            Some(path) => path.to_path_buf(),
            None => default_config_path().ok_or(ConfigError::NoHome)?,
        };
        if !path.exists() {
            return Err(ConfigError::Missing { path });
        }
        let src = std::fs::read_to_string(&path).map_err(|source| ConfigError::Io {
            path: path.clone(),
            source,
        })?;
        Self::parse(&src)
    }

    pub fn default_exists() -> bool {
        default_config_path().is_some_and(|p| p.exists())
    }

    pub fn render_toml(&self) -> String {
        render_toml(self)
    }

    pub fn write(&self, path: &Path) -> Result<(), ConfigError> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|source| ConfigError::Write {
                path: path.to_path_buf(),
                source,
            })?;
        }
        std::fs::write(path, self.render_toml()).map_err(|source| ConfigError::Write {
            path: path.to_path_buf(),
            source,
        })
    }

    pub fn plan(&self, source: Source) -> &Plan {
        match source {
            Source::ClaudeCode => &self.subscriptions.claude_code,
            Source::Codex => &self.subscriptions.codex,
            Source::Cursor => &self.subscriptions.cursor,
            Source::Opencode => &self.subscriptions.opencode,
            Source::Grok => &self.subscriptions.grok,
        }
    }
}

pub fn default_config_path() -> Option<std::path::PathBuf> {
    if let Ok(xdg) = std::env::var("XDG_CONFIG_HOME") {
        if !xdg.is_empty() {
            return Some(std::path::PathBuf::from(xdg).join("lcc/lcc.toml"));
        }
    }
    let home = std::env::var_os("HOME")?;
    Some(std::path::PathBuf::from(home).join(".config/lcc/lcc.toml"))
}

fn fmt_usd(usd: f64) -> String {
    if usd.fract() == 0.0 && usd.abs() < 1e12 {
        format!("{}", usd as i64)
    } else {
        format!("{usd}")
    }
}

fn render_plan_inline(plan: &Plan, grok: bool) -> String {
    let mut s = format!(
        "{{ usd_per_month = {}, accounts = {}",
        fmt_usd(plan.usd_per_month),
        plan.accounts.max(1)
    );
    if grok {
        s.push_str(&format!(
            ", include_in_total = {}",
            if plan.usd_per_month > 0.0 {
                plan.include_in_total
            } else {
                false
            }
        ));
    }
    s.push_str(" }");
    s
}

fn render_toml(cfg: &Config) -> String {
    let s = &cfg.subscriptions;
    format!(
        "# written by `lcc init`. 다시 바꾸려면 lcc init\n\
         \n\
         [subscriptions]\n\
         claude_code = {}\n\
         codex = {}\n\
         cursor = {}\n\
         opencode = {}\n\
         grok = {}\n",
        render_plan_inline(&s.claude_code, false),
        render_plan_inline(&s.codex, false),
        render_plan_inline(&s.cursor, false),
        render_plan_inline(&s.opencode, false),
        render_plan_inline(&s.grok, true),
    )
}

/// `sub(s) = usd_per_month * accounts`
pub fn sub(plan: &Plan) -> f64 {
    plan.usd_per_month * f64::from(plan.accounts)
}

pub fn sub_of(cfg: &Config, source: Source) -> f64 {
    sub(cfg.plan(source))
}

/// Calendar days in `month` (1–12). A1.
pub fn days_in_month(year: i32, month: u32) -> u32 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => {
            if is_leap(year) {
                29
            } else {
                28
            }
        }
        _ => panic!("invalid month {month}"),
    }
}

fn is_leap(year: i32) -> bool {
    year % 4 == 0 && (year % 100 != 0 || year % 400 == 0)
}

/// `slice(s, |D|) = sub(s) * |D| / days(M)`
pub fn slice(sub_usd: f64, period_days: u32, month_days: u32) -> f64 {
    sub_usd * f64::from(period_days) / f64::from(month_days)
}

pub fn slice_of(cfg: &Config, source: Source, period_days: u32, year: i32, month: u32) -> f64 {
    slice(sub_of(cfg, source), period_days, days_in_month(year, month))
}

/// `delta = api − slice`. `api = None` (no data) → `None` (A4). Never coerce to 0.
pub fn delta(api: Option<f64>, slice_usd: f64) -> Option<f64> {
    api.map(|a| a - slice_usd)
}

#[derive(Debug, Clone, Deserialize)]
pub struct FixtureLine {
    pub model: String,
    #[serde(flatten)]
    pub tokens: TokenBucket,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub workspace: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(untagged)]
pub enum FixtureEntries {
    One(FixtureLine),
    Many(Vec<FixtureLine>),
}

impl FixtureEntries {
    pub fn lines(&self) -> Vec<&FixtureLine> {
        match self {
            FixtureEntries::One(line) => vec![line],
            FixtureEntries::Many(lines) => lines.iter().collect(),
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct FixtureDay {
    pub date: String,
    #[serde(default)]
    pub sources: HashMap<String, Option<FixtureEntries>>,
}

#[derive(Debug, Clone)]
pub struct Fixture {
    pub days: Vec<FixtureDay>,
}

#[derive(Deserialize)]
struct MultiFile {
    days: Vec<FixtureDay>,
}

impl Fixture {
    pub fn load(path: &Path) -> anyhow::Result<Self> {
        let src = std::fs::read_to_string(path)?;
        let v: serde_json::Value = serde_json::from_str(&src)?;
        if v.get("days").is_some() {
            let multi: MultiFile = serde_json::from_value(v)?;
            return Ok(Self { days: multi.days });
        }
        let day: FixtureDay = serde_json::from_value(v)?;
        Ok(Self { days: vec![day] })
    }

    pub fn last_date(&self) -> anyhow::Result<&str> {
        self.days
            .last()
            .map(|d| d.date.as_str())
            .ok_or_else(|| anyhow::anyhow!("empty fixture"))
    }

    pub fn year_month(&self) -> anyhow::Result<(i32, u32)> {
        parse_year_month(self.last_date()?)
    }

    pub fn period_days(&self) -> u32 {
        self.days.len().max(1) as u32
    }

    pub fn entries_on<'a>(day: &'a FixtureDay, source: Source) -> Option<&'a FixtureEntries> {
        day.sources
            .get(source.as_str())
            .and_then(|v| v.as_ref())
            .or_else(|| {
                day.sources
                    .get(&source.as_str().replace('-', "_"))
                    .and_then(|v| v.as_ref())
            })
    }

    pub fn api_for_source(&self, source: Source) -> Result<Option<f64>, PricingError> {
        let mut sum = 0.0;
        let mut seen = false;
        for day in &self.days {
            if let Some(entries) = Self::entries_on(day, source) {
                seen = true;
                sum += api_for_entries(entries)?;
            }
        }
        Ok(if seen { Some(sum) } else { None })
    }
}

pub fn parse_year_month(date: &str) -> anyhow::Result<(i32, u32)> {
    let mut parts = date.split('-');
    let year: i32 = parts
        .next()
        .ok_or_else(|| anyhow::anyhow!("bad date {date}"))?
        .parse()?;
    let month: u32 = parts
        .next()
        .ok_or_else(|| anyhow::anyhow!("bad date {date}"))?
        .parse()?;
    if !(1..=12).contains(&month) {
        anyhow::bail!("bad month in {date}");
    }
    Ok((year, month))
}

pub fn api_for_entries(entries: &FixtureEntries) -> Result<f64, PricingError> {
    let mut total = 0.0;
    for line in entries.lines() {
        total += pricing::cost(
            &line.model,
            line.tokens.input,
            line.tokens.output,
            line.tokens.cache_read,
            line.tokens.cache_write,
        )?;
    }
    Ok(total)
}

#[derive(Debug, Clone)]
pub struct VsSubRow {
    pub label: String,
    pub api: Option<f64>,
    pub slice: f64,
    pub delta: Option<f64>,
}

/// Source rows + 4-source total + optional +grok total.
pub fn vs_sub_rows(cfg: &Config, fixture: &Fixture) -> anyhow::Result<Vec<VsSubRow>> {
    let (year, month) = fixture.year_month()?;
    let period = fixture.period_days();
    let mut rows = Vec::new();
    let mut api_sum = 0.0;
    let mut any_missing = false;

    for source in Source::ADAPTERS {
        let slice_usd = slice_of(cfg, source, period, year, month);
        let api = fixture.api_for_source(source)?;
        if let Some(a) = api {
            api_sum += a;
        } else {
            any_missing = true;
        }
        rows.push(VsSubRow {
            label: source.to_string(),
            api,
            slice: slice_usd,
            delta: delta(api, slice_usd),
        });
    }

    let four_slice: f64 = Source::ADAPTERS
        .iter()
        .map(|&s| slice_of(cfg, s, period, year, month))
        .sum();
    rows.push(VsSubRow {
        label: "4-source".to_string(),
        api: Some(api_sum),
        slice: four_slice,
        // A4: do not treat a missing source as $0 when folding the portfolio delta.
        delta: if any_missing {
            None
        } else {
            delta(Some(api_sum), four_slice)
        },
    });

    if cfg.subscriptions.grok.include_in_total {
        let grok_slice = slice_of(cfg, Source::Grok, period, year, month);
        let with_grok = four_slice + grok_slice;
        rows.push(VsSubRow {
            label: "+grok".to_string(),
            api: Some(api_sum),
            slice: with_grok,
            delta: if any_missing {
                None
            } else {
                delta(Some(api_sum), with_grok)
            },
        });
    }

    Ok(rows)
}

pub fn format_vs_sub_table(date: &str, rows: &[VsSubRow]) -> String {
    let mut out = String::new();
    out.push_str(&format!("vs-sub  {date}\n"));
    out.push_str(&format!(
        "{:<14} {:>12} {:>12} {:>12}\n",
        "source", "api$", "slice$", "delta$"
    ));
    for row in rows {
        out.push_str(&format!(
            "{:<14} {:>12} {:>12} {:>12}\n",
            row.label,
            fmt_opt(row.api),
            format!("{:.6}", row.slice),
            fmt_signed(row.delta),
        ));
    }
    out
}

fn fmt_opt(v: Option<f64>) -> String {
    match v {
        Some(x) => format!("{x:.6}"),
        None => "n/a".to_string(),
    }
}

fn fmt_signed(v: Option<f64>) -> String {
    match v {
        Some(x) if x > 0.0 => format!("+{x:.6}"),
        Some(x) => format!("{x:.6}"),
        None => "n/a".to_string(),
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use super::*;

    const EPS: f64 = 1e-9;

    fn assert_close(actual: f64, expected: f64) {
        assert!(
            (actual - expected).abs() < EPS,
            "expected {expected}, got {actual}"
        );
    }

    #[test]
    fn august_2026_has_31_days() {
        assert_eq!(days_in_month(2026, 8), 31);
    }

    #[test]
    fn one_day_slices_match_order_table() {
        let cfg = Config::bundled();
        let d = days_in_month(2026, 8);
        assert_close(
            slice_of(&cfg, Source::ClaudeCode, 1, 2026, 8),
            200.0 / d as f64,
        );
        assert_close(slice_of(&cfg, Source::Codex, 1, 2026, 8), 200.0 / d as f64);
        assert_close(slice_of(&cfg, Source::Cursor, 1, 2026, 8), 200.0 / d as f64);
        assert_close(
            slice_of(&cfg, Source::Opencode, 1, 2026, 8),
            10.0 / d as f64,
        );
        assert_close(slice_of(&cfg, Source::Grok, 1, 2026, 8), 300.0 / d as f64);

        let four: f64 = Source::ADAPTERS
            .iter()
            .map(|&s| slice_of(&cfg, s, 1, 2026, 8))
            .sum();
        assert_close(four, 610.0 / d as f64);
        assert_close(
            four + slice_of(&cfg, Source::Grok, 1, 2026, 8),
            910.0 / d as f64,
        );
    }

    #[test]
    fn cursor_none_api_has_no_delta() {
        let slice_usd = 200.0 / 31.0;
        assert_eq!(delta(None, slice_usd), None);
        assert!(delta(Some(0.0), slice_usd).is_some());
    }

    #[test]
    fn delta_is_api_minus_slice() {
        let d = delta(Some(15.0), 400.0 / 31.0).unwrap();
        assert_close(d, 15.0 - 400.0 / 31.0);
    }

    #[test]
    fn sub_multiplies_accounts() {
        let cfg = Config::bundled();
        assert_close(sub_of(&cfg, Source::ClaudeCode), 200.0);
        assert_close(sub_of(&cfg, Source::Opencode), 10.0);
    }

    #[test]
    fn render_toml_roundtrips() {
        let cfg = Config::bundled();
        let again = Config::parse(&cfg.render_toml()).unwrap();
        assert_close(sub_of(&again, Source::ClaudeCode), 200.0);
        assert_close(sub_of(&again, Source::Opencode), 10.0);
        assert_close(sub_of(&again, Source::Grok), 300.0);
        assert!(again.subscriptions.grok.include_in_total);
    }

    #[test]
    fn missing_plan_keys_default_to_zero() {
        let cfg = Config::parse("[subscriptions]\nclaude_code = { usd_per_month = 20 }\n").unwrap();
        assert_close(sub_of(&cfg, Source::ClaudeCode), 20.0);
        assert_close(sub_of(&cfg, Source::Codex), 0.0);
        assert_close(sub_of(&cfg, Source::Grok), 0.0);
    }

    #[test]
    fn vs_sub_cursor_missing_keeps_delta_none() {
        use crate::types::TokenBucket;
        let cfg = Config::bundled();
        let mut sources = HashMap::new();
        sources.insert(
            "claude-code".into(),
            Some(FixtureEntries::One(FixtureLine {
                model: "claude-opus-4-6".into(),
                tokens: TokenBucket::new(1_000_000, 0, 0, 0),
                workspace: None,
            })),
        );
        sources.insert("cursor".into(), None);
        let fx = Fixture {
            days: vec![FixtureDay {
                date: "2026-08-18".into(),
                sources,
            }],
        };
        let rows = vs_sub_rows(&cfg, &fx).unwrap();
        let cursor = rows.iter().find(|r| r.label == "cursor").unwrap();
        assert!(cursor.api.is_none());
        assert!(cursor.delta.is_none());
        let four = rows.iter().find(|r| r.label == "4-source").unwrap();
        assert!(four.delta.is_none());
    }
}
