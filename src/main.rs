use std::path::PathBuf;

use anyhow::{Context, Result};
use clap::{Parser, Subcommand};

use lcc::adapters::DisplayTz;
use lcc::dateutil::Ymd;
use lcc::report::{self, Filter, GroupBy, Period};
use lcc::subscription::{Config, Fixture};
use lcc::types::Source;

#[derive(Parser)]
#[command(
    name = "lcc",
    about = "모델별 토큰·캐시히트, 정가 환산, 구독 본전",
    version
)]
struct Cli {
    #[arg(long, global = true)]
    config: Option<PathBuf>,

    /// 넣으면 로컬 세션 대신 이 JSON을 읽는다. 없으면 ~/.claude · ~/.codex · opencode.db
    #[arg(long, global = true)]
    fixture: Option<PathBuf>,

    /// 창 시작 (포함). YYYY-MM-DD
    #[arg(long, global = true, value_name = "YYYY-MM-DD")]
    since: Option<String>,

    /// 창 끝 (포함). YYYY-MM-DD
    #[arg(long, global = true, value_name = "YYYY-MM-DD")]
    until: Option<String>,

    /// 오늘 로컬 날짜 기준 롤링. `--since/--until`보다 이김
    #[arg(long, global = true, value_name = "7d|30d")]
    last: Option<String>,

    /// 제조사 하나만. anthropic|openai|cursor|xai|opencode|grok
    #[arg(long, global = true, value_name = "NAME")]
    source: Option<String>,

    /// 제조사 목록. `--source`와 합친다
    #[arg(long, global = true, value_name = "NAME,NAME")]
    vendor: Option<String>,

    /// 표 대신 JSON 한 객체. 진행은 기본 무음
    #[arg(long, global = true)]
    json: bool,

    /// 스캔 진행을 stderr에. `--json`이어도 켬
    #[arg(long, global = true)]
    progress: bool,

    /// IANA 타임존. 자정 귀속과 제목. 없으면 `[display].timezone`, 그것도 없으면 로컬
    #[arg(long, global = true, value_name = "IANA")]
    timezone: Option<String>,

    /// 제조사 합계 아래 `└─` 모델 행. 없으면 지금 화면
    #[arg(long, global = true)]
    breakdown: bool,

    /// 캐시쓰기·캐시읽기·히트 열을 강제 드롭. 숫자는 자르지 않음
    #[arg(long, global = true)]
    compact: bool,

    /// B/T 강조 없음. `NO_COLOR`와 같음
    #[arg(long, global = true)]
    no_color: bool,

    /// Cursor usage CSV. 없으면 `CURSOR_CSV`, 그다음 tokscale 캐시
    #[arg(long, global = true, value_name = "PATH")]
    cursor_csv: Option<PathBuf>,

    /// 레포/프로젝트 슬러그별 표. `workspace` 또는 별칭 `project`
    #[arg(long, global = true, value_name = "workspace|project")]
    group_by: Option<String>,

    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Subcommand)]
enum Commands {
    /// 일간 (기본)
    Daily,
    /// 주간
    Weekly,
    /// 월간
    Monthly,
    /// 소스 경로·파일 수 (전체 파싱 없음)
    Doctor,
    /// Claude 5시간 창 스냅샷 (루프 없음)
    Blocks,
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    lcc::adapters::set_progress(cli.progress || !cli.json);
    lcc::compact::set_no_color(cli.no_color);
    lcc::adapters::cursor::set_cursor_csv(cli.cursor_csv.clone());
    if matches!(cli.command, Some(Commands::Doctor)) {
        let probes = lcc::adapters::probe::probe_all();
        print!("{}", lcc::adapters::probe::format_doctor(&probes));
        print!("  장부 {}일\n", lcc::adapters::ledger_day_count());
        return Ok(());
    }
    if matches!(cli.command, Some(Commands::Blocks)) {
        return run_blocks(&cli);
    }
    let period = match cli.command {
        None | Some(Commands::Daily) => Period::Daily,
        Some(Commands::Weekly) => Period::Weekly,
        Some(Commands::Monthly) => Period::Monthly,
        Some(Commands::Doctor) | Some(Commands::Blocks) => unreachable!(),
    };
    let filter = filter_from_cli(&cli)?;
    let cfg = Config::load(cli.config.as_deref()).context("load config")?;
    let tz = resolve_timezone(cli.timezone.as_deref(), cfg.display.timezone.as_deref());
    lcc::adapters::set_display_tz(tz);
    let header = if cli.json || cli.fixture.is_some() {
        None
    } else {
        Some(lcc::adapters::probe::format_header(
            &lcc::adapters::probe::probe_all(),
        ))
    };
    let fx = if let Some(path) = cli.fixture.as_deref() {
        Fixture::load(path).with_context(|| format!("load fixture {}", path.display()))?
    } else {
        lcc::adapters::load_live().context("read local Claude/Codex/OpenCode/Grok logs")?
    };
    let today = tz.today();
    let out = if cli.json {
        report::render_json(&cfg, &fx, period, &filter, today)?
    } else {
        let style = lcc::render::Style::detect(cli.compact);
        report::render_with(&cfg, &fx, period, header.as_deref(), &filter, today, style)?
    };
    print!("{out}");
    Ok(())
}

fn run_blocks(cli: &Cli) -> Result<()> {
    let cfg = Config::load(cli.config.as_deref()).context("load config")?;
    let tz = resolve_timezone(cli.timezone.as_deref(), cfg.display.timezone.as_deref());
    lcc::adapters::set_display_tz(tz);
    let events = lcc::blocks::load(cli.fixture.as_deref())?;
    let now = chrono::Utc::now().timestamp_millis();
    let blocks = lcc::blocks::identify(events, now);
    let since = match cli.since.as_deref() {
        Some(s) => Some(Ymd::parse(s).with_context(|| format!("--since {s}"))?),
        None => None,
    };
    let blocks = lcc::blocks::filter_since(blocks, since, tz);
    if cli.json {
        print!("{}", lcc::blocks::render_json(&blocks));
    } else {
        let style = lcc::render::Style::detect(cli.compact);
        print!("{}", lcc::blocks::render_table(&blocks, style, tz));
    }
    Ok(())
}

fn resolve_timezone(cli: Option<&str>, cfg: Option<&str>) -> DisplayTz {
    let Some(raw) = cli.or(cfg) else {
        return DisplayTz::Local;
    };
    match DisplayTz::parse(raw) {
        Ok(tz) => tz,
        Err(name) => {
            eprintln!("lcc: unknown timezone `{name}`. use an IANA name like Asia/Seoul or UTC");
            std::process::exit(2);
        }
    }
}

fn parse_last(s: &str) -> Result<u32> {
    let s = s.trim();
    let n = s
        .strip_suffix('d')
        .or_else(|| s.strip_suffix('D'))
        .and_then(|d| d.parse::<u32>().ok())
        .filter(|&n| n >= 1);
    match n {
        Some(n) => Ok(n),
        None => anyhow::bail!("--last wants 7d or 30d, got {s}"),
    }
}

fn merge_sources(source: Option<&str>, vendor: Option<&str>) -> Result<Option<Vec<Source>>> {
    let mut acc = Vec::new();
    for raw in [source, vendor].into_iter().flatten() {
        match Source::parse_csv(raw) {
            Ok(list) => {
                for s in list {
                    if !acc.contains(&s) {
                        acc.push(s);
                    }
                }
            }
            Err(bad) => {
                eprintln!(
                    "lcc: unknown source `{bad}`. use anthropic, openai, cursor, xai, opencode, grok"
                );
                std::process::exit(2);
            }
        }
    }
    Ok((!acc.is_empty()).then_some(acc))
}

fn filter_from_cli(cli: &Cli) -> Result<Filter> {
    let mut filter = Filter::none();
    if let Some(last) = cli.last.as_deref() {
        filter.last_days = Some(parse_last(last)?);
    }
    if let Some(s) = cli.since.as_deref() {
        filter.since = Some(Ymd::parse(s).with_context(|| format!("--since {s}"))?);
    }
    if let Some(s) = cli.until.as_deref() {
        filter.until = Some(Ymd::parse(s).with_context(|| format!("--until {s}"))?);
    }
    filter.sources = merge_sources(cli.source.as_deref(), cli.vendor.as_deref())?;
    filter.breakdown = cli.breakdown;
    filter.group_by = parse_group_by(cli.group_by.as_deref());
    Ok(filter)
}

fn parse_group_by(raw: Option<&str>) -> GroupBy {
    match raw.map(str::trim).filter(|s| !s.is_empty()) {
        None => GroupBy::None,
        Some(s) if s.eq_ignore_ascii_case("workspace") || s.eq_ignore_ascii_case("project") => {
            GroupBy::Workspace
        }
        Some(s) => {
            eprintln!("lcc: unknown --group-by `{s}`. use workspace or project");
            std::process::exit(2);
        }
    }
}
