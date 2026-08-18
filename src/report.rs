//! Human dashboard: models first, then the period, then 본전.

use std::collections::BTreeMap;

use serde::Serialize;

use crate::dateutil::{Window, Ymd};
use crate::pricing;
use crate::render::{self, Align, Style};
use crate::subscription::{self, Config, Fixture};
use crate::types::{Source, TokenBucket};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Period {
    Daily,
    Weekly,
    Monthly,
}

impl Period {
    pub fn title_ko(self) -> &'static str {
        match self {
            Period::Daily => "일간",
            Period::Weekly => "주간",
            Period::Monthly => "월간",
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Period::Daily => "daily",
            Period::Weekly => "weekly",
            Period::Monthly => "monthly",
        }
    }
}

/// Post-load window + source filter. Not a cache key.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Filter {
    /// Rolling N days ending on local today. Wins over since/until.
    pub last_days: Option<u32>,
    pub since: Option<Ymd>,
    pub until: Option<Ymd>,
    pub sources: Option<Vec<Source>>,
    /// Nest `└─ model` rows under each vendor. Default screen stays two tables.
    pub breakdown: bool,
    /// Per-repo tables. Default (`None`) keeps the vendor/model screen.
    pub group_by: GroupBy,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum GroupBy {
    #[default]
    None,
    Workspace,
}

impl Filter {
    pub fn none() -> Self {
        Self::default()
    }

    pub fn today_local() -> Ymd {
        use chrono::Datelike;
        let n = chrono::Local::now().date_naive();
        Ymd {
            y: n.year(),
            m: n.month(),
            d: n.day(),
        }
    }

    fn wanted(&self) -> Option<&[Source]> {
        self.sources.as_deref()
    }
}

/// Heuristic, not a lab result. Hit = cache_read / (input + cache_read).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CacheFlag {
    None,
    Ok,
    Low,
    High,
    WriteOnly,
}

impl CacheFlag {
    pub fn mark(self) -> &'static str {
        match self {
            CacheFlag::None => "–",
            CacheFlag::Ok => "·정상",
            CacheFlag::Low => "↓낮음",
            CacheFlag::High => "↑높음",
            CacheFlag::WriteOnly => "!쓰기만",
        }
    }
}

pub fn cache_flag(tokens: TokenBucket) -> CacheFlag {
    const MIN_PROMPT: u64 = 10_000;
    if tokens.cache_write > 0 && tokens.cache_read * 10 < tokens.cache_write {
        return CacheFlag::WriteOnly;
    }
    match tokens.cache_hit() {
        None => CacheFlag::None,
        Some(h) if tokens.total_prompt() >= MIN_PROMPT && h < 0.20 => CacheFlag::Low,
        Some(h) if h >= 0.80 => CacheFlag::High,
        Some(_) => CacheFlag::Ok,
    }
}

pub fn cache_cell(tokens: TokenBucket) -> String {
    match tokens.cache_hit() {
        None if tokens.cache_write == 0 => "–".into(),
        None => format!("– {}", CacheFlag::WriteOnly.mark()),
        Some(h) => format!("{:>2.0}% {}", h * 100.0, cache_flag(tokens).mark()),
    }
}

#[derive(Debug, Clone)]
pub struct ModelRow {
    pub model: String,
    pub source: Source,
    pub tokens: TokenBucket,
    pub api: f64,
}

#[derive(Debug, Clone)]
pub struct BucketRow {
    pub label: String,
    pub source: Option<Source>,
    pub tokens: TokenBucket,
    pub api: f64,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum BreakEven {
    Yes,
    NotYet,
    Missing,
}

impl BreakEven {
    pub fn mark(self) -> &'static str {
        match self {
            BreakEven::Yes => "↑ 본전",
            BreakEven::NotYet => "↓ 아직",
            BreakEven::Missing => "· 없음",
        }
    }
}

pub fn break_even(api: Option<f64>, monthly: f64) -> BreakEven {
    match api {
        None => BreakEven::Missing,
        Some(x) if x >= monthly => BreakEven::Yes,
        Some(_) => BreakEven::NotYet,
    }
}

const BAR_W: usize = 10;

/// Local ratio only. No vendor quota. None → no bar.
fn fill_of(api: Option<f64>, slice: f64) -> Option<f64> {
    let api = api?;
    if slice <= 0.0 || !slice.is_finite() || !api.is_finite() {
        return None;
    }
    Some((api / slice).clamp(0.0, 1.0))
}

/// ASCII only. `--no-color` does not change glyphs.
fn ascii_bar(fill: Option<f64>) -> String {
    let Some(fill) = fill else {
        return String::new();
    };
    let n = (fill * BAR_W as f64).round().clamp(0.0, BAR_W as f64) as usize;
    format!(" [{}{}]", "=".repeat(n), "-".repeat(BAR_W - n))
}

fn format_sub_line(source: Source, api: Option<f64>, monthly: f64, slice: f64) -> String {
    let be = break_even(api, monthly);
    let used = match (be, api) {
        (BreakEven::Missing, _) => "없음".to_string(),
        (_, Some(v)) => render::money(v),
        (_, None) => "없음".to_string(),
    };
    format!(
        "  {}  {:>8}  /  월 {:<8}  {}{}\n",
        render::pad_name(source.vendor(), 12),
        used,
        render::money(monthly),
        be.mark(),
        ascii_bar(fill_of(api, slice)),
    )
}

struct LineRef<'a> {
    date: &'a str,
    source: Source,
    model: &'a str,
    tokens: TokenBucket,
    workspace: Option<&'a str>,
}

fn anchor(fx: &Fixture) -> anyhow::Result<Ymd> {
    Ymd::parse(fx.last_date()?)
}

pub fn window_for(fx: &Fixture, period: Period) -> anyhow::Result<Window> {
    let a = anchor(fx)?;
    Ok(match period {
        Period::Daily => {
            // last 14 days including the latest day — not "whatever happens to be in the file"
            let mut start = a;
            for _ in 0..13 {
                start = start.prev();
            }
            Window { start, end: a }
        }
        Period::Weekly => Window {
            start: a.monday(),
            end: a.sunday(),
        },
        Period::Monthly => Window {
            start: a.first_of_month(),
            end: a.last_of_month(),
        },
    })
}

pub fn resolve_window(
    fx: &Fixture,
    period: Period,
    filter: &Filter,
    today: Ymd,
) -> anyhow::Result<Window> {
    if let Some(n) = filter.last_days {
        if n == 0 {
            anyhow::bail!("--last must be at least 1d");
        }
        let mut start = today;
        for _ in 1..n {
            start = start.prev();
        }
        return Ok(Window { start, end: today });
    }
    if filter.since.is_some() || filter.until.is_some() {
        let fallback = window_for(fx, period)?;
        let start = filter.since.unwrap_or(fallback.start);
        let end = filter.until.unwrap_or(fallback.end);
        if start > end {
            anyhow::bail!("--since {} is after --until {}", start.iso(), end.iso());
        }
        return Ok(Window { start, end });
    }
    window_for(fx, period)
}

fn source_ok(source: Source, wanted: Option<&[Source]>) -> bool {
    wanted.map(|w| w.contains(&source)).unwrap_or(true)
}

fn collect_lines<'a>(
    fx: &'a Fixture,
    win: Window,
    wanted: Option<&[Source]>,
) -> anyhow::Result<Vec<LineRef<'a>>> {
    let mut out = Vec::new();
    for day in &fx.days {
        let d = Ymd::parse(&day.date)?;
        if !win.contains(d) {
            continue;
        }
        for source in Source::LIVE {
            if !source_ok(source, wanted) {
                continue;
            }
            let Some(entries) = Fixture::entries_on(day, source) else {
                continue;
            };
            for line in entries.lines() {
                out.push(LineRef {
                    date: &day.date,
                    source,
                    model: &line.model,
                    tokens: line.tokens,
                    workspace: line.workspace.as_deref(),
                });
            }
        }
    }
    Ok(out)
}

fn attributed<'a>(lines: &'a [LineRef<'a>]) -> (Vec<&'a LineRef<'a>>, Vec<Source>) {
    let mut present: BTreeMap<Source, bool> = BTreeMap::new();
    for line in lines {
        let slot = present.entry(line.source).or_insert(false);
        if line.workspace.is_some() {
            *slot = true;
        }
    }
    let skipped: Vec<Source> = present
        .into_iter()
        .filter_map(|(source, has_ws)| (!has_ws).then_some(source))
        .collect();
    let kept = lines
        .iter()
        .filter(|line| line.workspace.is_some())
        .collect();
    (kept, skipped)
}

fn note_skipped(skipped: &[Source]) {
    for source in skipped {
        eprintln!("lcc: workspace 없음, {} 건너뜀", source.display_name());
    }
}

fn source_rows_from(lines: &[&LineRef<'_>]) -> Vec<(Source, TokenBucket, f64)> {
    let mut map: BTreeMap<Source, (TokenBucket, f64)> = BTreeMap::new();
    for line in lines {
        let e = map
            .entry(line.source)
            .or_insert((TokenBucket::default(), 0.0));
        e.0.add(line.tokens);
        e.1 += pricing::cost_lenient(
            line.model,
            line.tokens.input,
            line.tokens.output,
            line.tokens.cache_read,
            line.tokens.cache_write,
        );
    }
    Source::LIVE
        .into_iter()
        .filter_map(|s| map.remove(&s).map(|(t, api)| (s, t, api)))
        .collect()
}

fn model_rows_from(lines: &[&LineRef<'_>]) -> Vec<ModelRow> {
    let mut map: BTreeMap<(Source, String), TokenBucket> = BTreeMap::new();
    for line in lines {
        map.entry((line.source, line.model.to_string()))
            .or_default()
            .add(line.tokens);
    }
    let mut rows = Vec::new();
    for ((source, model), tokens) in map {
        let api = pricing::cost_lenient(
            &model,
            tokens.input,
            tokens.output,
            tokens.cache_read,
            tokens.cache_write,
        );
        rows.push(ModelRow {
            model,
            source,
            tokens,
            api,
        });
    }
    rows.sort_by(|a, b| {
        b.tokens
            .total_prompt()
            .cmp(&a.tokens.total_prompt())
            .then(a.model.cmp(&b.model))
    });
    rows
}

pub fn model_rows(fx: &Fixture, win: Window) -> anyhow::Result<Vec<ModelRow>> {
    model_rows_in(fx, win, None)
}

pub fn model_rows_in(
    fx: &Fixture,
    win: Window,
    wanted: Option<&[Source]>,
) -> anyhow::Result<Vec<ModelRow>> {
    let mut map: BTreeMap<(Source, String), TokenBucket> = BTreeMap::new();
    for line in collect_lines(fx, win, wanted)? {
        map.entry((line.source, line.model.to_string()))
            .or_default()
            .add(line.tokens);
    }
    let mut rows = Vec::new();
    for ((source, model), tokens) in map {
        let api = pricing::cost_lenient(
            &model,
            tokens.input,
            tokens.output,
            tokens.cache_read,
            tokens.cache_write,
        );
        rows.push(ModelRow {
            model,
            source,
            tokens,
            api,
        });
    }
    rows.sort_by(|a, b| {
        b.tokens
            .total_prompt()
            .cmp(&a.tokens.total_prompt())
            .then(a.model.cmp(&b.model))
    });
    Ok(rows)
}

fn slot_label(a: Ymd, b: Ymd) -> String {
    if a == b {
        a.md()
    } else {
        format!("{}–{}", a.md(), b.md())
    }
}

fn slots(period: Period, win: Window) -> Vec<(String, Ymd, Ymd)> {
    match period {
        Period::Daily | Period::Weekly => win.days().into_iter().map(|d| (d.iso(), d, d)).collect(),
        Period::Monthly => win
            .weeks()
            .into_iter()
            .map(|(a, b)| (slot_label(a, b), a, b))
            .collect(),
    }
}

pub fn source_rows(fx: &Fixture, win: Window) -> anyhow::Result<Vec<(Source, TokenBucket, f64)>> {
    source_rows_in(fx, win, None)
}

pub fn source_rows_in(
    fx: &Fixture,
    win: Window,
    wanted: Option<&[Source]>,
) -> anyhow::Result<Vec<(Source, TokenBucket, f64)>> {
    let mut map: BTreeMap<Source, (TokenBucket, f64)> = BTreeMap::new();
    for line in collect_lines(fx, win, wanted)? {
        let e = map
            .entry(line.source)
            .or_insert((TokenBucket::default(), 0.0));
        e.0.add(line.tokens);
        e.1 += pricing::cost_lenient(
            line.model,
            line.tokens.input,
            line.tokens.output,
            line.tokens.cache_read,
            line.tokens.cache_write,
        );
    }
    Ok(Source::LIVE
        .into_iter()
        .filter(|s| source_ok(*s, wanted))
        .filter_map(|s| map.remove(&s).map(|(t, api)| (s, t, api)))
        .collect())
}

pub fn bucket_rows(fx: &Fixture, period: Period, win: Window) -> anyhow::Result<Vec<BucketRow>> {
    bucket_rows_in(fx, period, win, None)
}

pub fn bucket_rows_in(
    fx: &Fixture,
    period: Period,
    win: Window,
    wanted: Option<&[Source]>,
) -> anyhow::Result<Vec<BucketRow>> {
    let lines = collect_lines(fx, win, wanted)?;
    let mut rows = Vec::new();
    for (label, a, b) in slots(period, win) {
        let mut per: BTreeMap<Source, (TokenBucket, f64)> = BTreeMap::new();
        for line in &lines {
            let d = Ymd::parse(line.date)?;
            if d < a || d > b {
                continue;
            }
            let e = per
                .entry(line.source)
                .or_insert((TokenBucket::default(), 0.0));
            e.0.add(line.tokens);
            e.1 += pricing::cost_lenient(
                line.model,
                line.tokens.input,
                line.tokens.output,
                line.tokens.cache_read,
                line.tokens.cache_write,
            );
        }
        if per.is_empty() {
            if period != Period::Daily {
                rows.push(BucketRow {
                    label,
                    source: None,
                    tokens: TokenBucket::default(),
                    api: 0.0,
                });
            }
            continue;
        }
        for source in Source::LIVE {
            if !source_ok(source, wanted) {
                continue;
            }
            let Some((tokens, api)) = per.remove(&source) else {
                continue;
            };
            rows.push(BucketRow {
                label: label.clone(),
                source: Some(source),
                tokens,
                api,
            });
        }
    }
    Ok(rows)
}

fn api_in_window(fx: &Fixture, source: Source, win: Window) -> anyhow::Result<Option<f64>> {
    let mut sum = 0.0;
    let mut seen = false;
    for line in collect_lines(fx, win, Some(&[source]))? {
        if line.source != source {
            continue;
        }
        seen = true;
        sum += pricing::cost_lenient(
            line.model,
            line.tokens.input,
            line.tokens.output,
            line.tokens.cache_read,
            line.tokens.cache_write,
        );
    }
    Ok(if seen { Some(sum) } else { None })
}

fn tok(n: u64, style: Style) -> String {
    crate::compact::compact_u64(n).painted(style.color)
}

fn token_cells(tokens: TokenBucket, api: f64, style: Style) -> Vec<String> {
    let mut cells = vec![tok(tokens.input, style), tok(tokens.output, style)];
    if !style.drop_optional() {
        cells.push(tok(tokens.cache_read, style));
        cells.push(tok(tokens.cache_write, style));
        cells.push(cache_cell(tokens));
    }
    cells.push(render::money(api));
    cells
}

fn token_headers(style: Style) -> &'static [&'static str] {
    if style.drop_optional() {
        &["입력", "출력", "정가"]
    } else {
        &["입력", "출력", "캐시읽기", "캐시쓰기", "히트", "정가"]
    }
}

fn token_aligns(style: Style) -> &'static [Align] {
    if style.drop_optional() {
        &[Align::Right, Align::Right, Align::Right]
    } else {
        &[
            Align::Right,
            Align::Right,
            Align::Right,
            Align::Right,
            Align::Left,
            Align::Right,
        ]
    }
}

fn dashes(n: usize) -> impl Iterator<Item = String> {
    std::iter::repeat_with(|| "–".into()).take(n)
}

fn format_vendor_table(
    vendors: &[(Source, TokenBucket, f64)],
    models: &[ModelRow],
    filter: &Filter,
    style: Style,
) -> String {
    let mut out = String::new();
    out.push_str("제조사별  (Cursor 경유분은 로컬 장부 없음)\n");
    let mut vendor_table: Vec<Vec<String>> = Vec::new();
    let mut tot = TokenBucket::default();
    let mut tot_api = 0.0;
    for (source, tokens, api) in vendors {
        tot.add(*tokens);
        tot_api += api;
        let mut row = vec![source.vendor().to_string()];
        row.extend(token_cells(*tokens, *api, style));
        vendor_table.push(row);
        if filter.breakdown {
            for model in models.iter().filter(|m| m.source == *source) {
                let mut row = vec![format!("└─ {}", render::short_model(&model.model))];
                row.extend(token_cells(model.tokens, model.api, style));
                vendor_table.push(row);
            }
        }
    }
    let n_token = token_headers(style).len();
    if vendor_table.is_empty() {
        let mut row = vec!["기록 없음".into()];
        row.extend(dashes(n_token));
        vendor_table.push(row);
    } else {
        let mut row = vec!["합계".into()];
        row.extend(token_cells(tot, tot_api, style));
        vendor_table.push(row);
    }
    let mut vendor_heads = vec!["제조사"];
    vendor_heads.extend_from_slice(token_headers(style));
    let mut vendor_aligns = vec![Align::Left];
    vendor_aligns.extend_from_slice(token_aligns(style));
    out.push_str(&render::table(
        &vendor_heads,
        &vendor_aligns,
        &vendor_table,
        style,
    ));
    out.push('\n');
    out
}

fn format_price_and_subs(
    cfg: &Config,
    models: &[ModelRow],
    wanted: Option<&[Source]>,
    api_by_source: &BTreeMap<Source, Option<f64>>,
    win: Window,
) -> String {
    let mut out = String::new();
    let missing = models
        .iter()
        .filter(|m| pricing::cost_tagged(&m.model, 1, 0, 0, 0).1 == pricing::PriceOrigin::Missing)
        .count();
    out.push_str(&format!(
        "정가 = {} 환산",
        pricing::PriceOrigin::Table.label()
    ));
    if missing > 0 {
        out.push_str(&format!(
            " · {}모델 {}",
            missing,
            pricing::PriceOrigin::Missing.label()
        ));
    }
    out.push_str(" · 원장 없음\n\n");

    out.push_str("구독  ·  이 기간 정가 vs 월 요금\n");
    let period_days = win.days().len() as u32;
    let month_days = days_in_month_of(win);
    for source in subscription_plans(wanted) {
        let monthly = subscription::sub_of(cfg, source);
        let api = api_by_source.get(&source).copied().flatten();
        let slice = subscription::slice(monthly, period_days, month_days);
        out.push_str(&format_sub_line(source, api, monthly, slice));
    }
    out
}

pub fn render(
    cfg: &Config,
    fx: &Fixture,
    period: Period,
    extra_header: Option<&str>,
) -> anyhow::Result<String> {
    render_filtered(
        cfg,
        fx,
        period,
        extra_header,
        &Filter::none(),
        Filter::today_local(),
    )
}

pub fn render_filtered(
    cfg: &Config,
    fx: &Fixture,
    period: Period,
    extra_header: Option<&str>,
    filter: &Filter,
    today: Ymd,
) -> anyhow::Result<String> {
    render_with(
        cfg,
        fx,
        period,
        extra_header,
        filter,
        today,
        Style::wide_box(),
    )
}

pub fn render_with(
    cfg: &Config,
    fx: &Fixture,
    period: Period,
    extra_header: Option<&str>,
    filter: &Filter,
    today: Ymd,
    style: Style,
) -> anyhow::Result<String> {
    let win = resolve_window(fx, period, filter, today)?;
    let wanted = filter.wanted();
    let vendors = source_rows_in(fx, win, wanted)?;
    let models = model_rows_in(fx, win, wanted)?;
    let buckets = bucket_rows_in(fx, period, win, wanted)?;
    for (source, tokens, api) in &vendors {
        crate::adapters::note(&format!(
            "raw {} {} input={} output={} cache_read={} cache_write={} api={:.6}",
            win.label(),
            source.as_str(),
            tokens.input,
            tokens.output,
            tokens.cache_read,
            tokens.cache_write,
            api
        ));
    }
    let mut out = String::new();

    let title = match crate::adapters::display_tz().label() {
        Some(zone) => format!("사용량 · {} · {zone}", period.title_ko()),
        None => format!("사용량 · {}", period.title_ko()),
    };
    out.push_str(&render::box_title(&[&title, &win.label()], style));
    if let Some(header) = extra_header {
        out.push_str(header);
        out.push('\n');
    }
    out.push('\n');

    if filter.group_by == GroupBy::Workspace {
        let lines = collect_lines(fx, win, wanted)?;
        let (kept, skipped) = attributed(&lines);
        note_skipped(&skipped);
        let mut by_ws: BTreeMap<&str, Vec<&LineRef<'_>>> = BTreeMap::new();
        for line in &kept {
            if let Some(ws) = line.workspace {
                by_ws.entry(ws).or_default().push(*line);
            }
        }
        if by_ws.is_empty() {
            out.push_str("워크스페이스  기록 없음\n");
            out.push_str(&format_vendor_table(&[], &[], filter, style));
        } else {
            for (ws, group) in &by_ws {
                let vendors = source_rows_from(group);
                let models = model_rows_from(group);
                out.push_str(&format!("워크스페이스  {ws}\n"));
                out.push_str(&format_vendor_table(&vendors, &models, filter, style));
            }
        }
        let models = model_rows_from(&kept);
        let mut api_by_source = BTreeMap::new();
        for source in subscription_plans(wanted) {
            let sum: f64 = kept
                .iter()
                .filter(|l| l.source == source)
                .map(|l| {
                    pricing::cost_lenient(
                        l.model,
                        l.tokens.input,
                        l.tokens.output,
                        l.tokens.cache_read,
                        l.tokens.cache_write,
                    )
                })
                .sum();
            let seen = kept.iter().any(|l| l.source == source);
            api_by_source.insert(source, seen.then_some(sum));
        }
        out.push_str(&format_price_and_subs(
            cfg,
            &models,
            wanted,
            &api_by_source,
            win,
        ));
        return Ok(out);
    }

    out.push_str(&format_vendor_table(&vendors, &models, filter, style));

    let n_token = token_headers(style).len();
    out.push_str("모델별  (캐시히트 = 캐시읽기 / (입력+캐시읽기))\n");
    let mut model_table: Vec<Vec<String>> = Vec::new();
    for row in &models {
        let mut cells = vec![render::short_model(&row.model), row.source.vendor().into()];
        cells.extend(token_cells(row.tokens, row.api, style));
        model_table.push(cells);
    }
    if model_table.is_empty() {
        let mut row = vec!["기록 없음".into(), "–".into()];
        row.extend(dashes(n_token));
        model_table.push(row);
    }
    let mut model_heads = vec!["모델", "제조사"];
    model_heads.extend_from_slice(token_headers(style));
    let mut model_aligns = vec![Align::Left, Align::Left];
    model_aligns.extend_from_slice(token_aligns(style));
    out.push_str(&render::table(
        &model_heads,
        &model_aligns,
        &model_table,
        style,
    ));
    out.push('\n');

    let bucket_head = match period {
        Period::Daily => "날짜",
        Period::Weekly => "날짜",
        Period::Monthly => "주",
    };
    out.push_str(match period {
        Period::Daily => "날짜 · 제조사\n",
        Period::Weekly => "이번 주 · 제조사\n",
        Period::Monthly => "이번 달 주별 · 제조사\n",
    });
    let drop = style.drop_optional();
    let mut bucket_table = Vec::new();
    let mut prev_label = String::new();
    for row in &buckets {
        let label = if row.label == prev_label {
            String::new()
        } else {
            prev_label = row.label.clone();
            row.label.clone()
        };
        let vendor = row
            .source
            .map(|s| s.vendor().to_string())
            .unwrap_or_else(|| "–".into());
        let empty = row.source.is_none();
        if empty {
            let mut cells = vec![label, "–".into(), "–".into(), "–".into()];
            if !drop {
                cells.push("–".into());
            }
            cells.push("–".into());
            bucket_table.push(cells);
        } else {
            let mut cells = vec![
                label,
                vendor,
                tok(row.tokens.input, style),
                tok(row.tokens.output, style),
            ];
            if !drop {
                cells.push(tok(row.tokens.cache_read, style));
            }
            cells.push(render::money(row.api));
            bucket_table.push(cells);
        }
    }
    if bucket_table.is_empty() {
        let mut cells = vec!["–".into(), "기록 없음".into(), "–".into(), "–".into()];
        if !drop {
            cells.push("–".into());
        }
        cells.push("–".into());
        bucket_table.push(cells);
    }
    let mut bucket_heads = vec![bucket_head, "제조사", "입력", "출력"];
    let mut bucket_aligns = vec![Align::Left, Align::Left, Align::Right, Align::Right];
    if !drop {
        bucket_heads.push("캐시읽기");
        bucket_aligns.push(Align::Right);
    }
    bucket_heads.push("정가");
    bucket_aligns.push(Align::Right);
    out.push_str(&render::table(
        &bucket_heads,
        &bucket_aligns,
        &bucket_table,
        style,
    ));
    out.push('\n');

    let missing = models
        .iter()
        .filter(|m| pricing::cost_tagged(&m.model, 1, 0, 0, 0).1 == pricing::PriceOrigin::Missing)
        .count();
    out.push_str(&format!(
        "정가 = {} 환산",
        pricing::PriceOrigin::Table.label()
    ));
    if missing > 0 {
        out.push_str(&format!(
            " · {}모델 {}",
            missing,
            pricing::PriceOrigin::Missing.label()
        ));
    }
    out.push_str(" · 원장 없음\n\n");

    out.push_str("구독  ·  이 기간 정가 vs 월 요금\n");
    let period_days = win.days().len() as u32;
    let month_days = days_in_month_of(win);
    for source in subscription_plans(wanted) {
        let monthly = subscription::sub_of(cfg, source);
        let api = api_in_window(fx, source, win)?;
        let slice = subscription::slice(monthly, period_days, month_days);
        out.push_str(&format_sub_line(source, api, monthly, slice));
    }

    Ok(out)
}

#[derive(Serialize)]
struct JsonMetrics {
    input: u64,
    output: u64,
    cache_read: u64,
    cache_write: u64,
    hit: Option<f64>,
    api_usd: f64,
}

impl JsonMetrics {
    fn from_tokens(tokens: TokenBucket, api: f64) -> Self {
        Self {
            input: tokens.input,
            output: tokens.output,
            cache_read: tokens.cache_read,
            cache_write: tokens.cache_write,
            hit: tokens.cache_hit(),
            api_usd: api,
        }
    }
}

#[derive(Serialize)]
struct JsonVendor {
    vendor: String,
    #[serde(flatten)]
    metrics: JsonMetrics,
    #[serde(skip_serializing_if = "Option::is_none")]
    models: Option<Vec<JsonModel>>,
}

#[derive(Serialize)]
struct JsonModel {
    model: String,
    vendor: String,
    #[serde(flatten)]
    metrics: JsonMetrics,
}

#[derive(Serialize)]
struct JsonBucket {
    label: String,
    vendor: Option<String>,
    #[serde(flatten)]
    metrics: JsonMetrics,
}

#[derive(Serialize)]
struct JsonSub {
    vendor: String,
    api: Option<f64>,
    slice: f64,
    delta: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    fill: Option<f64>,
}

#[derive(Serialize)]
struct JsonWorkspace {
    workspace: String,
    vendors: Vec<JsonVendor>,
    models: Vec<JsonModel>,
}

#[derive(Serialize)]
struct JsonReport {
    period: &'static str,
    timezone: &'static str,
    start: String,
    end: String,
    vendors: Vec<JsonVendor>,
    models: Vec<JsonModel>,
    buckets: Vec<JsonBucket>,
    subscriptions: Vec<JsonSub>,
    #[serde(skip_serializing_if = "Option::is_none")]
    workspaces: Option<Vec<JsonWorkspace>>,
}

fn subscription_plans(wanted: Option<&[Source]>) -> Vec<Source> {
    let mut plans = Source::ADAPTERS.to_vec();
    if !plans.contains(&Source::Grok) {
        plans.push(Source::Grok);
    }
    if let Some(wanted) = wanted {
        plans.retain(|s| wanted.contains(s));
    }
    plans
}

/// Same rows as `render_filtered`, snake_case keys. One pretty object + newline.
pub fn render_json(
    cfg: &Config,
    fx: &Fixture,
    period: Period,
    filter: &Filter,
    today: Ymd,
) -> anyhow::Result<String> {
    let win = resolve_window(fx, period, filter, today)?;
    let wanted = filter.wanted();
    let grouping = filter.group_by == GroupBy::Workspace;
    let all_lines = collect_lines(fx, win, wanted)?;
    let (kept, skipped) = if grouping {
        let pair = attributed(&all_lines);
        note_skipped(&pair.1);
        pair
    } else {
        (all_lines.iter().collect(), Vec::new())
    };
    let _ = skipped;
    let vendors = if grouping {
        source_rows_from(&kept)
    } else {
        source_rows_in(fx, win, wanted)?
    };
    let models = if grouping {
        model_rows_from(&kept)
    } else {
        model_rows_in(fx, win, wanted)?
    };
    let buckets = if grouping {
        Vec::new()
    } else {
        bucket_rows_in(fx, period, win, wanted)?
    };
    let period_days = win.days().len() as u32;
    let mut subscriptions = Vec::new();
    for source in subscription_plans(wanted) {
        let monthly = subscription::sub_of(cfg, source);
        let api = if grouping {
            let seen = kept.iter().any(|l| l.source == source);
            let sum: f64 = kept
                .iter()
                .filter(|l| l.source == source)
                .map(|l| {
                    pricing::cost_lenient(
                        l.model,
                        l.tokens.input,
                        l.tokens.output,
                        l.tokens.cache_read,
                        l.tokens.cache_write,
                    )
                })
                .sum();
            seen.then_some(sum)
        } else {
            api_in_window(fx, source, win)?
        };
        let slice = subscription::slice(monthly, period_days, days_in_month_of(win));
        subscriptions.push(JsonSub {
            vendor: source.vendor().to_string(),
            api,
            slice,
            delta: subscription::delta(api, slice),
            fill: fill_of(api, slice),
        });
    }
    let json_vendors = |vendors: &[(Source, TokenBucket, f64)], models: &[ModelRow]| {
        vendors
            .iter()
            .map(|(source, tokens, api)| JsonVendor {
                vendor: source.vendor().to_string(),
                metrics: JsonMetrics::from_tokens(*tokens, *api),
                models: filter.breakdown.then(|| {
                    models
                        .iter()
                        .filter(|row| row.source == *source)
                        .map(|row| JsonModel {
                            model: row.model.clone(),
                            vendor: row.source.vendor().to_string(),
                            metrics: JsonMetrics::from_tokens(row.tokens, row.api),
                        })
                        .collect()
                }),
            })
            .collect::<Vec<_>>()
    };
    let json_models = |models: &[ModelRow]| {
        models
            .iter()
            .map(|row| JsonModel {
                model: row.model.clone(),
                vendor: row.source.vendor().to_string(),
                metrics: JsonMetrics::from_tokens(row.tokens, row.api),
            })
            .collect::<Vec<_>>()
    };
    let workspaces = if grouping {
        let mut by_ws: BTreeMap<&str, Vec<&LineRef<'_>>> = BTreeMap::new();
        for line in &kept {
            if let Some(ws) = line.workspace {
                by_ws.entry(ws).or_default().push(*line);
            }
        }
        Some(
            by_ws
                .into_iter()
                .map(|(ws, group)| {
                    let v = source_rows_from(&group);
                    let m = model_rows_from(&group);
                    JsonWorkspace {
                        workspace: ws.to_string(),
                        vendors: json_vendors(&v, &m),
                        models: json_models(&m),
                    }
                })
                .collect(),
        )
    } else {
        None
    };
    let report = JsonReport {
        period: period.as_str(),
        timezone: crate::adapters::display_tz().json_name(),
        start: win.start.iso(),
        end: win.end.iso(),
        vendors: json_vendors(&vendors, &models),
        models: json_models(&models),
        buckets: buckets
            .into_iter()
            .map(|row| JsonBucket {
                label: row.label,
                vendor: row.source.map(|s| s.vendor().to_string()),
                metrics: JsonMetrics::from_tokens(row.tokens, row.api),
            })
            .collect(),
        subscriptions,
        workspaces,
    };
    Ok(serde_json::to_string_pretty(&report)? + "\n")
}

fn days_in_month_of(win: Window) -> u32 {
    subscription::days_in_month(win.end.y, win.end.m)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::subscription::{FixtureDay, FixtureLine};
    use std::collections::HashMap;

    fn day(date: &str, source: &str, model: &str, t: TokenBucket) -> FixtureDay {
        let mut sources = HashMap::new();
        sources.insert(
            source.into(),
            Some(crate::subscription::FixtureEntries::One(FixtureLine {
                model: model.into(),
                tokens: t,
                workspace: None,
            })),
        );
        FixtureDay {
            date: date.into(),
            sources,
        }
    }

    #[test]
    fn hit_low_when_almost_no_cache() {
        let t = TokenBucket::new(100_000, 0, 1_000, 0);
        assert_eq!(cache_flag(t), CacheFlag::Low);
        assert!(cache_cell(t).contains("↓"));
    }

    #[test]
    fn hit_high_when_mostly_cache() {
        let t = TokenBucket::new(10_000, 0, 90_000, 0);
        assert_eq!(cache_flag(t), CacheFlag::High);
    }

    #[test]
    fn write_only_flag() {
        let t = TokenBucket::new(1_000, 0, 0, 50_000);
        assert_eq!(cache_flag(t), CacheFlag::WriteOnly);
    }

    #[test]
    fn breakeven_uses_full_month_price() {
        assert_eq!(break_even(Some(12.0), 10.0), BreakEven::Yes);
        assert_eq!(break_even(Some(9.0), 10.0), BreakEven::NotYet);
        assert_eq!(break_even(None, 10.0), BreakEven::Missing);
    }

    #[test]
    fn dashboard_leads_with_models_not_jargon() {
        let fx = Fixture {
            days: vec![day(
                "2026-08-18",
                "claude-code",
                "claude-opus-4-6",
                TokenBucket::new(1_000_000, 0, 4_000_000, 100_000),
            )],
        };
        let text = render(&Config::bundled(), &fx, Period::Daily, None).unwrap();
        assert!(text.contains("제조사별"));
        assert!(text.contains("Anthropic"));
        assert!(text.contains("모델별"));
        assert!(text.contains("opus-4-6"));
        assert!(text.contains("정가 = 가격표"));
        assert!(text.contains("캐시읽기"));
        assert!(text.contains("본전") || text.contains("아직"));
        assert!(!text.contains("slice$"));
        assert!(!text.contains("delta$"));
        assert!(!text.contains("n/a"));
        assert!(!text.contains("4-source"));
    }

    #[test]
    fn monthly_window_is_the_calendar_month() {
        let fx = Fixture {
            days: vec![day(
                "2026-08-18",
                "claude-code",
                "claude-opus-4-6",
                TokenBucket::new(1_000, 0, 0, 0),
            )],
        };
        let win = window_for(&fx, Period::Monthly).unwrap();
        assert_eq!(win.start.iso(), "2026-08-01");
        assert_eq!(win.end.iso(), "2026-08-31");
        let text = render(&Config::bundled(), &fx, Period::Monthly, None).unwrap();
        assert!(text.contains("1일 – 31일"));
        assert!(text.contains("이번 달 주별"));
        assert!(text.contains("08-01–08-02"));
        assert!(text.contains("08-31") || text.contains("08-31–08-31"));
    }

    fn month_fx() -> Fixture {
        Fixture::load(std::path::Path::new("fixtures/month.json")).expect("fixtures/month.json")
    }

    fn today() -> Ymd {
        Ymd::parse("2026-08-18").unwrap()
    }

    fn sum_in(fx: &Fixture, source: Source, win: Window) -> TokenBucket {
        let mut t = TokenBucket::default();
        for day in &fx.days {
            let d = Ymd::parse(&day.date).unwrap();
            if !win.contains(d) {
                continue;
            }
            if let Some(entries) = Fixture::entries_on(day, source) {
                for line in entries.lines() {
                    t.add(line.tokens);
                }
            }
        }
        t
    }

    #[test]
    fn unfiltered_monthly_fixture_keeps_default_window_and_all_vendors() {
        let fx = month_fx();
        let text = render(&Config::bundled(), &fx, Period::Monthly, None).unwrap();
        let via = render_filtered(
            &Config::bundled(),
            &fx,
            Period::Monthly,
            None,
            &Filter::none(),
            Ymd::parse("2099-01-01").unwrap(),
        )
        .unwrap();
        assert_eq!(text, via);
        assert!(text.contains("2026-08  ·  1일 – 31일"));
        assert!(text.contains("Anthropic"));
        assert!(text.contains("OpenAI"));
        assert!(text.contains("OpenCode"));
        assert!(text.contains("Cursor"));
        assert!(text.contains("xAI"));
        assert!(text.contains("08-01–08-02"));
        assert!(text.contains("08-31"));
        let sub = text.split("구독").nth(1).unwrap();
        assert!(sub.contains("Anthropic"));
        assert!(sub.contains("OpenAI"));
        assert!(sub.contains("Cursor"));
        assert!(sub.contains("OpenCode"));
        assert!(sub.contains("xAI"));
    }

    #[test]
    fn since_until_clips_days_and_totals_to_window() {
        let fx = month_fx();
        let filter = Filter {
            since: Some(Ymd::parse("2026-08-17").unwrap()),
            until: Some(Ymd::parse("2026-08-21").unwrap()),
            ..Filter::none()
        };
        let win = resolve_window(&fx, Period::Monthly, &filter, today()).unwrap();
        assert_eq!(win.start.iso(), "2026-08-17");
        assert_eq!(win.end.iso(), "2026-08-21");
        assert_eq!(win.days().len(), 5);

        let vendors = source_rows_in(&fx, win, None).unwrap();
        let full = window_for(&fx, Period::Monthly).unwrap();
        for (source, tokens, _) in &vendors {
            let clipped = sum_in(&fx, *source, win);
            let all = sum_in(&fx, *source, full);
            assert_eq!(*tokens, clipped);
            assert!(tokens.input <= all.input);
            assert!(tokens.input < all.input, "{source} should shrink");
        }

        let text = render_filtered(
            &Config::bundled(),
            &fx,
            Period::Monthly,
            None,
            &filter,
            today(),
        )
        .unwrap();
        assert!(text.contains("08-17 – 08-21"));
        assert!(!text.contains("1일 – 31일"));
        assert!(!text.contains("08-03"));
        assert!(!text.contains("08-31"));
        assert!(!text.contains("08-01–08-02"));
    }

    #[test]
    fn last_7d_includes_today_and_beats_since_until() {
        let fx = month_fx();
        let filter = Filter {
            last_days: Some(7),
            since: Some(Ymd::parse("2026-08-01").unwrap()),
            until: Some(Ymd::parse("2026-08-31").unwrap()),
            ..Filter::none()
        };
        let win = resolve_window(&fx, Period::Monthly, &filter, today()).unwrap();
        assert_eq!(win.start.iso(), "2026-08-12");
        assert_eq!(win.end.iso(), "2026-08-18");
        assert_eq!(win.days().len(), 7);
        assert!(win.contains(today()));

        let text = render_filtered(
            &Config::bundled(),
            &fx,
            Period::Monthly,
            None,
            &filter,
            today(),
        )
        .unwrap();
        assert!(text.contains("08-12 – 08-18"));
        assert!(!text.contains("1일 – 31일"));
        assert!(!text.contains("08-03"));
        assert!(!text.contains("08-31"));
        // fixture days in window: 12, 13, 14, 17, 18 — 21 is after today
        assert!(!text.contains("08-21"));
    }

    #[test]
    fn source_anthropic_hides_other_vendors_and_sub_lines() {
        let fx = month_fx();
        let filter = Filter {
            sources: Some(vec![Source::ClaudeCode]),
            ..Filter::none()
        };
        let text = render_filtered(
            &Config::bundled(),
            &fx,
            Period::Monthly,
            None,
            &filter,
            today(),
        )
        .unwrap();
        assert!(text.contains("Anthropic"));
        assert!(text.contains("opus-4-6") || text.contains("sonnet-4-6"));
        assert!(!text.contains("OpenAI"));
        assert!(!text.contains("OpenCode"));
        assert!(!text.contains("xAI"));
        assert!(!text.contains("terra"));
        assert!(!text.contains("grok-4.6"));
        // chrome still mentions Cursor; the subscription block must not
        let sub = text.split("구독").nth(1).unwrap();
        assert!(sub.contains("Anthropic"));
        assert!(!sub.contains("OpenAI"));
        assert!(!sub.contains("Cursor"));
        assert!(!sub.contains("OpenCode"));
        assert!(!sub.contains("xAI"));
        assert_eq!(sub.lines().filter(|l| l.contains("  /  월 ")).count(), 1);
        // default window unchanged
        assert!(text.contains("2026-08  ·  1일 – 31일"));
    }

    fn json_monthly(filter: Filter, today: Ymd) -> serde_json::Value {
        let text = render_json(
            &Config::bundled(),
            &month_fx(),
            Period::Monthly,
            &filter,
            today,
        )
        .unwrap();
        assert!(!text.contains("lcc:"), "stdout must not mix progress");
        assert!(!text.contains("스캔"), "stdout must not mix scan lines");
        assert!(!text.contains("제조사별"));
        serde_json::from_str(&text).expect("monthly --json parses")
    }

    fn vendors_of(v: &serde_json::Value) -> Vec<&str> {
        v["vendors"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(|r| r["vendor"].as_str())
            .collect()
    }

    #[test]
    fn monthly_json_is_one_object_with_table_fields() {
        let v = json_monthly(Filter::none(), today());
        assert!(v.is_object());
        assert_eq!(v["period"], "monthly");
        assert_eq!(v["start"], "2026-08-01");
        assert_eq!(v["end"], "2026-08-31");
        for key in ["vendors", "models", "buckets", "subscriptions"] {
            assert!(v[key].is_array(), "{key}");
        }
        let row = &v["vendors"][0];
        for key in [
            "input",
            "output",
            "cache_read",
            "cache_write",
            "hit",
            "api_usd",
        ] {
            assert!(row.get(key).is_some(), "vendor.{key}");
        }
        let sub = &v["subscriptions"][0];
        for key in ["api", "slice", "delta"] {
            assert!(sub.get(key).is_some(), "sub.{key}");
        }
        if sub["api"].is_null() {
            assert!(sub.get("fill").is_none());
        } else {
            assert!(sub.get("fill").and_then(|f| f.as_f64()).is_some());
        }

        let fx = month_fx();
        let win = window_for(&fx, Period::Monthly).unwrap();
        let built = source_rows_in(&fx, win, None).unwrap();
        assert_eq!(v["vendors"].as_array().unwrap().len(), built.len());
        assert_eq!(v["vendors"][0]["input"], built[0].1.input);
        assert_eq!(v["vendors"][0]["output"], built[0].1.output);
        assert_eq!(v["vendors"][0]["cache_read"], built[0].1.cache_read);
        assert_eq!(v["vendors"][0]["cache_write"], built[0].1.cache_write);
        assert_eq!(v["vendors"][0]["api_usd"], built[0].2);
    }

    #[test]
    fn monthly_json_source_anthropic_hides_openai_xai() {
        let filter = Filter {
            sources: Some(vec![Source::ClaudeCode]),
            ..Filter::none()
        };
        let v = json_monthly(filter, today());
        let names = vendors_of(&v);
        assert_eq!(names, vec!["Anthropic"]);
        for row in v["models"].as_array().unwrap() {
            assert_eq!(row["vendor"], "Anthropic");
        }
        for row in v["buckets"].as_array().unwrap() {
            if let Some(vendor) = row["vendor"].as_str() {
                assert_eq!(vendor, "Anthropic");
            }
        }
        let subs = v["subscriptions"].as_array().unwrap();
        assert_eq!(subs.len(), 1);
        assert_eq!(subs[0]["vendor"], "Anthropic");
        let blob = v.to_string();
        assert!(!blob.contains("OpenAI"));
        assert!(!blob.contains("xAI"));
    }

    #[test]
    fn monthly_json_last_7d_window_is_seven_days() {
        let filter = Filter {
            last_days: Some(7),
            ..Filter::none()
        };
        let v = json_monthly(filter, today());
        assert_eq!(v["start"], "2026-08-12");
        assert_eq!(v["end"], "2026-08-18");
        let start = Ymd::parse(v["start"].as_str().unwrap()).unwrap();
        let end = Ymd::parse(v["end"].as_str().unwrap()).unwrap();
        assert_eq!(Window { start, end }.days().len(), 7);
    }

    struct TzReset;
    impl Drop for TzReset {
        fn drop(&mut self) {
            crate::adapters::set_display_tz(crate::adapters::DisplayTz::Local);
        }
    }

    #[test]
    fn pinned_seoul_is_in_title_and_json_default_omits_it() {
        crate::adapters::set_display_tz(crate::adapters::DisplayTz::Local);
        let base = render(&Config::bundled(), &month_fx(), Period::Monthly, None).unwrap();
        assert!(base.contains("사용량 · 월간"));
        assert!(!base.contains("Asia/Seoul"));
        let v = json_monthly(Filter::none(), today());
        assert_eq!(v["timezone"], "local");

        crate::adapters::set_display_tz(crate::adapters::DisplayTz::parse("Asia/Seoul").unwrap());
        let _g = TzReset;
        let text = render(&Config::bundled(), &month_fx(), Period::Monthly, None).unwrap();
        assert!(text.contains("사용량 · 월간 · Asia/Seoul"));
        assert!(text.contains("2026-08  ·  1일 – 31일"));
        let v = json_monthly(Filter::none(), today());
        assert_eq!(v["timezone"], "Asia/Seoul");
        assert_eq!(v["start"], "2026-08-01");
        assert_eq!(v["end"], "2026-08-31");
    }

    #[test]
    fn default_render_matches_explicit_local() {
        crate::adapters::set_display_tz(crate::adapters::DisplayTz::Local);
        let a = render(&Config::bundled(), &month_fx(), Period::Monthly, None).unwrap();
        let b = render_filtered(
            &Config::bundled(),
            &month_fx(),
            Period::Monthly,
            None,
            &Filter::none(),
            Filter::today_local(),
        )
        .unwrap();
        assert_eq!(a, b);
        assert!(!a.contains("Asia/Seoul"));
        assert!(!a.contains("UTC"));
    }

    fn filter_breakdown() -> Filter {
        Filter {
            breakdown: true,
            ..Filter::none()
        }
    }

    #[test]
    fn default_monthly_has_no_tree_and_keeps_model_table() {
        let text = render(&Config::bundled(), &month_fx(), Period::Monthly, None).unwrap();
        assert!(!text.contains("└─ "));
        assert!(text.contains("제조사별"));
        assert!(text.contains("모델별"));
        assert!(text.contains("opus-4-6"));
        assert!(text.contains("Anthropic"));
    }

    #[test]
    fn breakdown_nests_models_under_vendor_keeps_model_table() {
        let text = render_filtered(
            &Config::bundled(),
            &month_fx(),
            Period::Monthly,
            None,
            &filter_breakdown(),
            today(),
        )
        .unwrap();
        assert!(text.contains("└─ opus-4-6"));
        assert!(text.contains("└─ sonnet-4-6"));
        assert!(text.contains("└─ terra"));
        assert!(text.contains("└─ luna"));
        assert!(text.contains("└─ sol"));
        assert!(text.contains("└─ grok-4.6"));
        assert!(text.contains("모델별"));
        let vendor_sec = text.split("모델별").next().unwrap();
        assert!(vendor_sec.contains("└─ opus-4-6"));
        let anthro_at = vendor_sec.find("Anthropic").expect("vendor Anthropic");
        let openai_at = vendor_sec.find("OpenAI").expect("vendor OpenAI");
        let opus_at = vendor_sec.find("└─ opus-4-6").expect("opus tree");
        assert!(anthro_at < opus_at && opus_at < openai_at);
        let model_sec = text.split("모델별").nth(1).unwrap();
        assert!(!model_sec.contains("└─ "));
    }

    #[test]
    fn default_json_vendors_omit_nested_models() {
        let v = json_monthly(Filter::none(), today());
        for row in v["vendors"].as_array().unwrap() {
            assert!(row.get("models").is_none(), "{row}");
        }
        assert!(v["models"].is_array());
        assert!(!v["models"].as_array().unwrap().is_empty());
    }

    #[test]
    fn breakdown_json_nests_models_under_vendors() {
        let v = json_monthly(filter_breakdown(), today());
        assert!(v["models"].is_array());
        assert!(v["models"]
            .as_array()
            .unwrap()
            .iter()
            .any(|m| m["model"] == "claude-opus-4-6"));
        let vendors = v["vendors"].as_array().unwrap();
        let anthro = vendors.iter().find(|r| r["vendor"] == "Anthropic").unwrap();
        let kids = anthro["models"].as_array().unwrap();
        assert!(kids.iter().any(|m| m["model"] == "claude-opus-4-6"));
        assert!(kids.iter().any(|m| m["model"] == "claude-sonnet-4-6"));
        for kid in kids {
            assert_eq!(kid["vendor"], "Anthropic");
            assert!(kid.get("input").is_some());
            assert!(kid.get("api_usd").is_some());
        }
        let openai = vendors.iter().find(|r| r["vendor"] == "OpenAI").unwrap();
        let names: Vec<_> = openai["models"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(|m| m["model"].as_str())
            .collect();
        assert!(names.iter().any(|n| n.contains("terra")));
        assert!(names.iter().any(|n| n.contains("luna")));
        assert!(names.iter().any(|n| n.contains("sol")));
    }

    #[test]
    fn breakdown_respects_source_filter() {
        let filter = Filter {
            breakdown: true,
            sources: Some(vec![Source::ClaudeCode]),
            ..Filter::none()
        };
        let text = render_filtered(
            &Config::bundled(),
            &month_fx(),
            Period::Monthly,
            None,
            &filter,
            today(),
        )
        .unwrap();
        assert!(text.contains("└─ opus-4-6"));
        assert!(text.contains("└─ sonnet-4-6"));
        assert!(!text.contains("└─ terra"));
        assert!(!text.contains("OpenAI"));
        let v = json_monthly(filter, today());
        assert_eq!(vendors_of(&v), vec!["Anthropic"]);
        let kids = v["vendors"][0]["models"].as_array().unwrap();
        assert!(kids.iter().all(|m| m["vendor"] == "Anthropic"));
        assert!(!v.to_string().contains("OpenAI"));
    }

    fn style_at(width: Option<usize>, compact: bool, boxed: bool) -> Style {
        Style {
            width,
            compact,
            color: false,
            boxed,
        }
    }

    fn monthly_with(style: Style) -> String {
        render_with(
            &Config::bundled(),
            &month_fx(),
            Period::Monthly,
            None,
            &Filter::none(),
            today(),
            style,
        )
        .unwrap()
    }

    fn assert_money_intact(text: &str) {
        let mut i = 0;
        let bytes = text.as_bytes();
        while i < bytes.len() {
            if bytes[i] == b'$' {
                let rest = &text[i..];
                let token: String = rest
                    .chars()
                    .take_while(|c| !c.is_whitespace() && *c != '│')
                    .collect();
                assert!(
                    token.len() >= 5
                        && token.starts_with('$')
                        && token.chars().nth(token.len() - 3) == Some('.')
                        && token.chars().rev().take(2).all(|c| c.is_ascii_digit()),
                    "truncated money: {token:?}"
                );
                assert!(!token.ends_with('.'), "truncated money: {token:?}");
                i += token.len();
            } else {
                i += 1;
            }
        }
    }

    #[test]
    fn default_wide_tty_keeps_cache_cols_and_box() {
        let text = render(&Config::bundled(), &month_fx(), Period::Monthly, None).unwrap();
        assert!(text.contains("캐시쓰기"));
        assert!(text.contains("캐시읽기"));
        assert!(text.contains("히트"));
        assert!(text.contains('┌'));
        assert!(text.contains('│'));
        assert_money_intact(&text);
    }

    fn col_headers(text: &str) -> String {
        text.lines()
            .filter(|l| {
                l.contains("정가")
                    && (l.contains("제조사") || l.contains("모델") || l.contains("주"))
            })
            .collect::<Vec<_>>()
            .join("\n")
    }

    #[test]
    fn compact_or_narrow_drops_cache_write_then_read_then_hit() {
        for style in [
            style_at(None, true, true),
            style_at(Some(99), false, true),
            style_at(Some(80), true, true),
        ] {
            let text = monthly_with(style);
            let heads = col_headers(&text);
            assert!(
                !heads.contains("캐시쓰기"),
                "still has 캐시쓰기: {style:?}\n{heads}"
            );
            assert!(
                !heads.contains("캐시읽기"),
                "still has 캐시읽기: {style:?}\n{heads}"
            );
            assert!(
                !heads.contains("히트"),
                "still has 히트: {style:?}\n{heads}"
            );
            assert!(heads.contains("입력"));
            assert!(heads.contains("출력"));
            assert!(heads.contains("정가"));
            assert_money_intact(&text);
        }
        let keep = col_headers(&monthly_with(style_at(Some(100), false, true)));
        assert!(keep.contains("캐시쓰기"));
        assert!(keep.contains("캐시읽기"));
        assert!(keep.contains("히트"));
    }

    #[test]
    fn compact_boxed_lines_fit_80() {
        let text = monthly_with(style_at(Some(80), true, true));
        let max = text.lines().map(render::disp_w).max().unwrap_or(0);
        assert!(max <= 80, "line width {max} > 80\n{text}");
        assert_money_intact(&text);
    }

    #[test]
    fn plain_has_no_table_box() {
        let text = monthly_with(style_at(None, false, false));
        for ch in ['┌', '┐', '│', '╭', '╮', '╰', '╯', '┬', '┴', '┼', '├', '┤']
        {
            assert!(!text.contains(ch), "plain still has {ch}");
        }
        assert!(text.contains("제조사별"));
        assert!(text.contains("Anthropic"));
        assert!(text.contains("캐시쓰기"));
        assert_money_intact(&text);
    }

    #[test]
    fn json_ignores_compact_and_plain() {
        let v = json_monthly(Filter::none(), today());
        assert!(v.is_object());
        assert!(v["vendors"][0].get("cache_write").is_some());
        assert!(v["vendors"][0].get("cache_read").is_some());
        assert!(v["vendors"][0].get("hit").is_some());
    }

    fn ws_line(model: &str, workspace: &str, t: TokenBucket) -> FixtureLine {
        FixtureLine {
            model: model.into(),
            tokens: t,
            workspace: Some(workspace.into()),
        }
    }

    fn two_slug_fx() -> Fixture {
        let mut sources = HashMap::new();
        sources.insert(
            "claude-code".into(),
            Some(crate::subscription::FixtureEntries::Many(vec![
                ws_line(
                    "claude-opus-4-6",
                    "repo-a",
                    TokenBucket::new(100_000, 1_000, 0, 0),
                ),
                ws_line(
                    "claude-opus-4-6",
                    "repo-b",
                    TokenBucket::new(200_000, 2_000, 0, 0),
                ),
            ])),
        );
        sources.insert(
            "codex".into(),
            Some(crate::subscription::FixtureEntries::One(FixtureLine {
                model: "gpt-5.6-terra".into(),
                tokens: TokenBucket::new(50_000, 500, 0, 0),
                workspace: None,
            })),
        );
        Fixture {
            days: vec![FixtureDay {
                date: "2026-08-18".into(),
                sources,
            }],
        }
    }

    fn filter_ws() -> Filter {
        Filter {
            group_by: GroupBy::Workspace,
            ..Filter::none()
        }
    }

    #[test]
    fn default_screen_has_one_vendor_table_no_workspace_heading() {
        let fx = two_slug_fx();
        let text = render(&Config::bundled(), &fx, Period::Monthly, None).unwrap();
        assert!(text.contains("제조사별"));
        assert!(text.contains("모델별"));
        assert!(text.contains("Anthropic"));
        assert!(text.contains("OpenAI"));
        assert!(!text.contains("워크스페이스"));
        assert_eq!(text.matches("제조사별").count(), 1);
    }

    #[test]
    fn group_by_workspace_prints_two_tables_skips_codex() {
        let fx = two_slug_fx();
        let text = render_filtered(
            &Config::bundled(),
            &fx,
            Period::Monthly,
            None,
            &filter_ws(),
            today(),
        )
        .unwrap();
        assert!(text.contains("워크스페이스  repo-a"));
        assert!(text.contains("워크스페이스  repo-b"));
        assert_eq!(text.matches("워크스페이스  ").count(), 2);
        assert!(text.contains("Anthropic"));
        let after_a = text.split("워크스페이스  repo-a").nth(1).unwrap();
        let a_sec = after_a.split("워크스페이스  repo-b").next().unwrap();
        assert!(a_sec.contains("Anthropic"));
        assert!(!a_sec.contains("OpenAI"));
        let b_sec = text.split("워크스페이스  repo-b").nth(1).unwrap();
        assert!(b_sec.contains("Anthropic"));
        assert!(!text.contains("모델별"));
    }

    #[test]
    fn group_by_json_has_two_workspaces_and_keeps_top_keys() {
        let text = render_json(
            &Config::bundled(),
            &two_slug_fx(),
            Period::Monthly,
            &filter_ws(),
            today(),
        )
        .unwrap();
        let v: serde_json::Value = serde_json::from_str(&text).unwrap();
        for key in ["vendors", "models", "buckets", "subscriptions"] {
            assert!(v[key].is_array(), "{key}");
        }
        let spaces = v["workspaces"].as_array().unwrap();
        assert_eq!(spaces.len(), 2);
        assert_eq!(spaces[0]["workspace"], "repo-a");
        assert_eq!(spaces[1]["workspace"], "repo-b");
        assert_eq!(spaces[0]["vendors"][0]["vendor"], "Anthropic");
        assert_eq!(spaces[0]["vendors"][0]["input"], 100_000);
        assert_eq!(spaces[1]["vendors"][0]["input"], 200_000);
        let top_names = vendors_of(&v);
        assert_eq!(top_names, vec!["Anthropic"]);
        for row in v["vendors"].as_array().unwrap() {
            assert_ne!(row["vendor"], "OpenAI");
        }
        for row in v["models"].as_array().unwrap() {
            assert_ne!(row["vendor"], "OpenAI");
        }
        let openai_sub = v["subscriptions"]
            .as_array()
            .unwrap()
            .iter()
            .find(|r| r["vendor"] == "OpenAI")
            .unwrap();
        assert!(openai_sub["api"].is_null());
    }

    #[test]
    fn default_json_omits_workspaces_key() {
        let v = json_monthly(Filter::none(), today());
        assert!(v.get("workspaces").is_none());
        for key in ["vendors", "models", "buckets", "subscriptions"] {
            assert!(v[key].is_array(), "{key}");
        }
    }

    fn sub_line<'a>(text: &'a str, vendor: &str) -> &'a str {
        text.split("구독")
            .nth(1)
            .unwrap()
            .lines()
            .find(|l| l.contains(vendor))
            .unwrap()
    }

    fn bar_inner(line: &str) -> &str {
        let start = line.find('[').expect("bar [");
        let end = line.find(']').expect("bar ]");
        &line[start + 1..end]
    }

    #[test]
    fn fill_is_local_ratio_only() {
        assert_eq!(fill_of(None, 400.0), None);
        assert_eq!(fill_of(Some(27.81), 0.0), None);
        assert_eq!(fill_of(Some(27.81), 400.0), Some(27.81 / 400.0));
        assert_eq!(fill_of(Some(800.0), 400.0), Some(1.0));
        assert_eq!(fill_of(Some(-4.0), 400.0), Some(0.0));
        assert_eq!(ascii_bar(None), "");
        assert_eq!(ascii_bar(Some(27.81 / 400.0)), " [=---------]");
    }

    #[test]
    fn anthropic_fixture_bar_is_about_seven_percent() {
        let text = render(&Config::bundled(), &month_fx(), Period::Monthly, None).unwrap();
        let line = sub_line(&text, "Anthropic");
        assert!(line.contains("$27.81"), "{line}");
        assert!(line.contains("$200.00"), "{line}");
        assert!(line.contains("아직"), "{line}");
        let inner = bar_inner(line);
        assert_eq!(inner.len(), 10, "{line}");
        assert!(inner.chars().all(|c| c == '=' || c == '-'), "{inner}");
        assert_eq!(inner.chars().filter(|c| *c == '=').count(), 1, "{inner}");
        assert_money_intact(line);
        assert!(!line.contains('\u{1b}'), "bar must stay ASCII: {line}");
    }

    #[test]
    fn cursor_none_has_no_bar() {
        let text = render(&Config::bundled(), &month_fx(), Period::Monthly, None).unwrap();
        let line = sub_line(&text, "Cursor");
        assert!(line.contains("없음"), "{line}");
        assert!(!line.contains('['), "{line}");
        assert!(!line.contains(']'), "{line}");
        assert!(!line.contains('='), "{line}");
    }

    #[test]
    fn json_fill_is_api_over_slice_cursor_omits() {
        let v = json_monthly(Filter::none(), today());
        let subs = v["subscriptions"].as_array().unwrap();
        let anthro = subs.iter().find(|r| r["vendor"] == "Anthropic").unwrap();
        for key in ["api", "slice", "delta"] {
            assert!(anthro.get(key).is_some(), "sub.{key}");
        }
        let api = anthro["api"].as_f64().unwrap();
        let slice = anthro["slice"].as_f64().unwrap();
        let fill = anthro["fill"].as_f64().unwrap();
        assert!((fill - api / slice).abs() < 1e-12);
        assert!((fill - 27.81 / 200.0).abs() < 0.01, "fill={fill}");
        let cursor = subs.iter().find(|r| r["vendor"] == "Cursor").unwrap();
        assert!(cursor["api"].is_null());
        assert!(cursor.get("fill").is_none());
    }

    fn week_range_count(text: &str) -> usize {
        let chars: Vec<char> = text.chars().collect();
        let mut n = 0;
        let mut i = 0;
        while i + 11 <= chars.len() {
            if chars[i].is_ascii_digit()
                && chars[i + 1].is_ascii_digit()
                && chars[i + 2] == '-'
                && chars[i + 3].is_ascii_digit()
                && chars[i + 4].is_ascii_digit()
                && chars[i + 5] == '–'
                && chars[i + 6].is_ascii_digit()
                && chars[i + 7].is_ascii_digit()
                && chars[i + 8] == '-'
                && chars[i + 9].is_ascii_digit()
                && chars[i + 10].is_ascii_digit()
            {
                n += 1;
                i += 11;
            } else {
                i += 1;
            }
        }
        n
    }

    fn json_period(period: Period, filter: Filter) -> serde_json::Value {
        let text = render_json(&Config::bundled(), &month_fx(), period, &filter, today()).unwrap();
        serde_json::from_str(&text).expect("period json")
    }

    fn bucket_labels(v: &serde_json::Value) -> Vec<String> {
        let mut out = Vec::new();
        for row in v["buckets"].as_array().unwrap() {
            let label = row["label"].as_str().unwrap().to_string();
            if out.last() != Some(&label) {
                out.push(label);
            }
        }
        out
    }

    #[test]
    fn daily_fixture_is_dates_not_month_weeks() {
        let text = render(&Config::bundled(), &month_fx(), Period::Daily, None).unwrap();
        assert!(text.contains("사용량 · 일간"));
        assert!(text.contains("날짜 · 제조사"));
        assert!(!text.contains("이번 달 주별"));
        assert!(!text.contains("08-17–08-23"));
        assert_eq!(week_range_count(&text), 0);
        let win = window_for(&month_fx(), Period::Daily).unwrap();
        assert_eq!(win.start.iso(), "2026-08-18");
        assert_eq!(win.end.iso(), "2026-08-31");
        assert_eq!(win.days().len(), 14);
    }

    #[test]
    fn weekly_fixture_is_one_week_not_month_weeks() {
        let text = render(&Config::bundled(), &month_fx(), Period::Weekly, None).unwrap();
        assert!(text.contains("사용량 · 주간"));
        assert!(text.contains("이번 주 · 제조사"));
        assert!(!text.contains("이번 달 주별"));
        assert!(week_range_count(&text) < 4, "week-range cols: {text}");
        let win = window_for(&month_fx(), Period::Weekly).unwrap();
        assert_eq!(win.start.iso(), "2026-08-31");
        assert_eq!(win.end.iso(), "2026-09-06");
        assert_eq!(win.days().len(), 7);
    }

    #[test]
    fn monthly_fixture_keeps_week_slots() {
        let text = render(&Config::bundled(), &month_fx(), Period::Monthly, None).unwrap();
        assert!(text.contains("이번 달 주별"));
        assert!(text.contains("08-17–08-23"));
        assert!(text.contains("08-01–08-02"));
        assert!(week_range_count(&text) >= 4);
        let win = window_for(&month_fx(), Period::Monthly).unwrap();
        assert_eq!(win.start.iso(), "2026-08-01");
        assert_eq!(win.end.iso(), "2026-08-31");
    }

    #[test]
    fn json_period_windows_and_bucket_kinds() {
        let daily = json_period(Period::Daily, Filter::none());
        assert_eq!(daily["period"], "daily");
        assert_eq!(daily["start"], "2026-08-18");
        assert_eq!(daily["end"], "2026-08-31");
        for label in bucket_labels(&daily) {
            assert!(!label.contains('–'), "daily week-range label {label}");
        }

        let weekly = json_period(Period::Weekly, Filter::none());
        assert_eq!(weekly["period"], "weekly");
        assert_eq!(weekly["start"], "2026-08-31");
        assert_eq!(weekly["end"], "2026-09-06");
        let wlabels = bucket_labels(&weekly);
        assert_eq!(wlabels.len(), 7);
        assert!(week_range_count(&wlabels.join("\n")) < 4);

        let monthly = json_period(Period::Monthly, Filter::none());
        assert_eq!(monthly["period"], "monthly");
        assert_eq!(monthly["start"], "2026-08-01");
        assert_eq!(monthly["end"], "2026-08-31");
        let mlabels = bucket_labels(&monthly);
        assert!(mlabels.iter().any(|l| l == "08-17–08-23"));
        assert!(week_range_count(&mlabels.join("\n")) >= 4);
    }

    #[test]
    fn last_and_since_change_window_not_bucket_kind() {
        let last7 = Filter {
            last_days: Some(7),
            ..Filter::none()
        };
        let daily = json_period(Period::Daily, last7.clone());
        assert_eq!(daily["start"], "2026-08-12");
        assert_eq!(daily["end"], "2026-08-18");
        for label in bucket_labels(&daily) {
            assert!(!label.contains('–'), "daily+last week-range {label}");
        }

        let monthly = json_period(Period::Monthly, last7);
        assert_eq!(monthly["start"], "2026-08-12");
        assert_eq!(monthly["end"], "2026-08-18");
        assert!(
            bucket_labels(&monthly).iter().any(|l| l.contains('–')),
            "monthly+last must stay week slots"
        );

        let whole = Filter {
            since: Some(Ymd::parse("2026-08-01").unwrap()),
            until: Some(Ymd::parse("2026-08-31").unwrap()),
            ..Filter::none()
        };
        let weekly = json_period(Period::Weekly, whole);
        assert_eq!(weekly["start"], "2026-08-01");
        assert_eq!(weekly["end"], "2026-08-31");
        let wlabels = bucket_labels(&weekly);
        assert!(
            wlabels.len() >= 10,
            "weekly+month window is days: {wlabels:?}"
        );
        assert!(week_range_count(&wlabels.join("\n")) < 4);
        assert!(!wlabels.iter().any(|l| l == "08-17–08-23"));
    }
}
