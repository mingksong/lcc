use std::path::PathBuf;

use anyhow::{Context, Result};
use clap::{Parser, Subcommand};

use lcc::report::{self, Period};
use lcc::subscription::{Config, Fixture};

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
    let cfg = Config::load(cli.config.as_deref()).context("load config")?;
    let header = if cli.fixture.is_none() {
        Some(lcc::adapters::probe::format_header(
            &lcc::adapters::probe::probe_all(),
        ))
    } else {
        None
    };
    let fx = if let Some(path) = cli.fixture.as_deref() {
        Fixture::load(path).with_context(|| format!("load fixture {}", path.display()))?
    } else {
        lcc::adapters::load_live().context("read local Claude/Codex/OpenCode/Grok logs")?
    };
    print!(
        "{}",
        report::render(&cfg, &fx, period, header.as_deref())?
    );
    Ok(())
}
