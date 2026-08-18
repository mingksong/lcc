use std::path::PathBuf;

use anyhow::{Context, Result};
use clap::{Parser, Subcommand};

use lcc::dateutil::Ymd;
use lcc::report::{self, Filter, Period};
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

    /// 제조사 하나만. anthropic|openai|xai|opencode|grok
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
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    lcc::adapters::set_progress(cli.progress || !cli.json);
    if matches!(cli.command, Some(Commands::Doctor)) {
        let probes = lcc::adapters::probe::probe_all();
        print!("{}", lcc::adapters::probe::format_doctor(&probes));
        return Ok(());
    }
    let period = match cli.command {
        None | Some(Commands::Daily) => Period::Daily,
        Some(Commands::Weekly) => Period::Weekly,
        Some(Commands::Monthly) => Period::Monthly,
        Some(Commands::Doctor) => unreachable!(),
    };
    let filter = filter_from_cli(&cli)?;
    let cfg = Config::load(cli.config.as_deref()).context("load config")?;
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
    let today = Filter::today_local();
    let out = if cli.json {
        report::render_json(&cfg, &fx, period, &filter, today)?
    } else {
        report::render_filtered(&cfg, &fx, period, header.as_deref(), &filter, today)?
    };
    print!("{out}");
    Ok(())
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
                    "lcc: unknown source `{bad}`. use anthropic, openai, xai, opencode, grok"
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
    Ok(filter)
}
