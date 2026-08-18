//! First-run subscription wizard. Writes `~/.config/lcc/lcc.toml`.

use std::io::{self, BufRead, IsTerminal, Write};
use std::path::{Path, PathBuf};

use anyhow::{bail, Context, Result};

use crate::subscription::{Config, Display, Plan, Subscriptions};
use crate::types::Source;

#[derive(Debug, Clone, Default)]
pub struct InitArgs {
    pub force: bool,
    pub print_only: bool,
    pub dest: Option<PathBuf>,
    pub claude_code: Option<String>,
    pub codex: Option<String>,
    pub cursor: Option<String>,
    pub opencode: Option<String>,
    pub grok: Option<String>,
}

impl InitArgs {
    fn flags_set(&self) -> bool {
        self.claude_code.is_some()
            || self.codex.is_some()
            || self.cursor.is_some()
            || self.opencode.is_some()
            || self.grok.is_some()
    }

    fn spec_for(&self, source: Source) -> Option<&str> {
        match source {
            Source::ClaudeCode => self.claude_code.as_deref(),
            Source::Codex => self.codex.as_deref(),
            Source::Cursor => self.cursor.as_deref(),
            Source::Opencode => self.opencode.as_deref(),
            Source::Grok => self.grok.as_deref(),
        }
    }
}

struct Choice {
    label: &'static str,
    usd: Option<f64>,
}

fn catalog(source: Source) -> &'static [Choice] {
    match source {
        Source::ClaudeCode => &[
            Choice {
                label: "안 씀",
                usd: Some(0.0),
            },
            Choice {
                label: "Pro",
                usd: Some(20.0),
            },
            Choice {
                label: "Max 5x",
                usd: Some(100.0),
            },
            Choice {
                label: "Max 20x",
                usd: Some(200.0),
            },
            Choice {
                label: "금액 직접",
                usd: None,
            },
        ],
        Source::Codex => &[
            Choice {
                label: "안 씀",
                usd: Some(0.0),
            },
            Choice {
                label: "Plus",
                usd: Some(20.0),
            },
            Choice {
                label: "Pro",
                usd: Some(200.0),
            },
            Choice {
                label: "금액 직접",
                usd: None,
            },
        ],
        Source::Cursor => &[
            Choice {
                label: "안 씀",
                usd: Some(0.0),
            },
            Choice {
                label: "Pro",
                usd: Some(20.0),
            },
            Choice {
                label: "Pro+",
                usd: Some(60.0),
            },
            Choice {
                label: "Ultra",
                usd: Some(200.0),
            },
            Choice {
                label: "금액 직접",
                usd: None,
            },
        ],
        Source::Opencode => &[
            Choice {
                label: "안 씀",
                usd: Some(0.0),
            },
            Choice {
                label: "Go",
                usd: Some(10.0),
            },
            Choice {
                label: "금액 직접",
                usd: None,
            },
        ],
        Source::Grok => &[
            Choice {
                label: "안 씀",
                usd: Some(0.0),
            },
            Choice {
                label: "SuperGrok",
                usd: Some(30.0),
            },
            Choice {
                label: "Superheavy",
                usd: Some(300.0),
            },
            Choice {
                label: "금액 직접",
                usd: None,
            },
        ],
    }
}

/// `200`, `$20`, `200x2`, `none`.
pub fn parse_plan_spec(raw: &str) -> Result<(f64, u32)> {
    let s = raw.trim().trim_start_matches('$');
    if s.is_empty() {
        bail!("empty plan spec");
    }
    if s.eq_ignore_ascii_case("none")
        || s.eq_ignore_ascii_case("off")
        || s.eq_ignore_ascii_case("skip")
    {
        return Ok((0.0, 1));
    }
    let (usd_s, acc_s) = match s.split_once(['x', 'X', '*']) {
        Some((usd, acc)) => (usd, Some(acc)),
        None => (s, None),
    };
    let usd: f64 = usd_s
        .trim()
        .parse()
        .with_context(|| format!("bad USD in `{raw}`"))?;
    if !usd.is_finite() || usd < 0.0 {
        bail!("USD must be ≥ 0, got {raw}");
    }
    let accounts = match acc_s {
        None => 1,
        Some(a) => {
            let n: u32 = a
                .trim()
                .parse()
                .with_context(|| format!("bad seat count in `{raw}`"))?;
            if n < 1 {
                bail!("seat count must be ≥ 1, got {raw}");
            }
            n
        }
    };
    Ok((usd, accounts))
}

fn plan_from_spec(raw: &str, grok: bool) -> Result<Plan> {
    let (usd, accounts) = parse_plan_spec(raw)?;
    Ok(Plan {
        usd_per_month: usd,
        accounts,
        include_in_total: grok && usd > 0.0,
    })
}

fn from_flags(args: &InitArgs) -> Result<Config> {
    let mut subs = Subscriptions::default();
    for source in Source::LIVE {
        let plan = match args.spec_for(source) {
            Some(raw) => plan_from_spec(raw, source == Source::Grok)?,
            None => Plan::default(),
        };
        *plan_mut(&mut subs, source) = plan;
    }
    Ok(Config {
        subscriptions: subs,
        display: Display::default(),
    })
}

fn plan_mut(subs: &mut Subscriptions, source: Source) -> &mut Plan {
    match source {
        Source::ClaudeCode => &mut subs.claude_code,
        Source::Codex => &mut subs.codex,
        Source::Cursor => &mut subs.cursor,
        Source::Opencode => &mut subs.opencode,
        Source::Grok => &mut subs.grok,
    }
}

fn dest_path(args: &InitArgs) -> Result<PathBuf> {
    if let Some(p) = &args.dest {
        return Ok(p.clone());
    }
    crate::subscription::default_config_path()
        .ok_or_else(|| anyhow::anyhow!("set HOME or XDG_CONFIG_HOME, or pass --config"))
}

fn confirm_overwrite(path: &Path, force: bool, stdin_tty: bool) -> Result<bool> {
    if !path.exists() || force {
        return Ok(true);
    }
    if !stdin_tty {
        eprintln!(
            "lcc: {} already exists. pass --force to overwrite",
            path.display()
        );
        return Ok(false);
    }
    eprint!("이미 {} 이 있습니다. 덮을까요? [y/N] ", path.display());
    let _ = io::stderr().flush();
    let mut line = String::new();
    io::stdin().read_line(&mut line)?;
    let t = line.trim();
    Ok(t.eq_ignore_ascii_case("y") || t.eq_ignore_ascii_case("yes"))
}

fn ask_plan<R: BufRead>(source: Source, stdin: &mut R, stdin_tty: bool) -> Result<Plan> {
    let choices = catalog(source);
    eprintln!();
    eprintln!("{}", source.display_name());
    for (i, c) in choices.iter().enumerate() {
        match c.usd {
            Some(0.0) => eprintln!("  {}) {}", i + 1, c.label),
            Some(usd) => eprintln!("  {}) {:<12} ${usd}", i + 1, c.label),
            None => eprintln!("  {}) {}", i + 1, c.label),
        }
    }
    eprint!("번호: ");
    let _ = io::stderr().flush();
    if !stdin_tty {
        bail!("need a TTY, or pass --claude-code / --codex / --cursor / --opencode / --grok");
    }
    let n = read_choice(stdin, choices.len())?;
    let picked = &choices[n];
    let usd = match picked.usd {
        Some(v) => v,
        None => {
            eprint!("월 요금 USD: ");
            let _ = io::stderr().flush();
            let raw = read_trim(stdin)?;
            let (usd, _) = parse_plan_spec(&raw)?;
            usd
        }
    };
    if usd <= 0.0 {
        return Ok(Plan::default());
    }
    eprint!("좌석 수 [1]: ");
    let _ = io::stderr().flush();
    let acc_raw = read_trim(stdin)?;
    let accounts = if acc_raw.is_empty() {
        1
    } else {
        let n: u32 = acc_raw
            .parse()
            .with_context(|| format!("bad seat count `{acc_raw}`"))?;
        if n < 1 {
            bail!("seat count must be ≥ 1");
        }
        n
    };
    Ok(Plan {
        usd_per_month: usd,
        accounts,
        include_in_total: source == Source::Grok,
    })
}

fn read_trim<R: BufRead>(stdin: &mut R) -> Result<String> {
    let mut line = String::new();
    let n = stdin.read_line(&mut line)?;
    if n == 0 {
        bail!("unexpected EOF");
    }
    Ok(line.trim().to_string())
}

fn read_choice<R: BufRead>(stdin: &mut R, n: usize) -> Result<usize> {
    loop {
        let raw = read_trim(stdin)?;
        if let Ok(i) = raw.parse::<usize>() {
            if (1..=n).contains(&i) {
                return Ok(i - 1);
            }
        }
        eprint!("1–{n} 사이 번호: ");
        let _ = io::stderr().flush();
    }
}

fn from_prompt() -> Result<Config> {
    let stdin_tty = io::stdin().is_terminal();
    let mut stdin = io::BufReader::new(io::stdin());
    eprintln!("lcc init — 쓰는 구독을 고르세요. 본전 계산에만 씁니다.");
    let mut subs = Subscriptions::default();
    for source in Source::LIVE {
        *plan_mut(&mut subs, source) = ask_plan(source, &mut stdin, stdin_tty)?;
    }
    Ok(Config {
        subscriptions: subs,
        display: Display::default(),
    })
}

pub fn run(args: InitArgs) -> Result<()> {
    let cfg = if args.flags_set() {
        from_flags(&args)?
    } else {
        from_prompt()?
    };
    if args.print_only {
        print!("{}", cfg.render_toml());
        return Ok(());
    }
    let path = dest_path(&args)?;
    if !confirm_overwrite(&path, args.force, io::stdin().is_terminal())? {
        std::process::exit(2);
    }
    cfg.write(&path)?;
    eprintln!("lcc: 저장 {}", path.display());
    Ok(())
}

pub fn maybe_first_run(explicit_config: Option<&Path>, json: bool) -> Result<Config> {
    if explicit_config.is_some() {
        return Config::load(explicit_config).context("load config");
    }
    match Config::load(None) {
        Ok(cfg) => Ok(cfg),
        Err(crate::subscription::ConfigError::Missing { .. }) => {
            let interactive = io::stdin().is_terminal() && io::stdout().is_terminal() && !json;
            if interactive {
                eprintln!("lcc: 구독 설정이 없습니다. 지금 묻습니다. (다시: lcc init)");
                run(InitArgs::default())?;
                Config::load(None).context("load config after init")
            } else {
                let hint = crate::subscription::default_config_path()
                    .map(|p| p.display().to_string())
                    .unwrap_or_else(|| "~/.config/lcc/lcc.toml".into());
                eprintln!("lcc: 구독 설정이 없습니다 ({hint}). `lcc init`을 실행하세요.");
                std::process::exit(2);
            }
        }
        Err(e) => Err(e).context("load config"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spec_parses_usd_and_seats() {
        assert_eq!(parse_plan_spec("200").unwrap(), (200.0, 1));
        assert_eq!(parse_plan_spec("$20").unwrap(), (20.0, 1));
        assert_eq!(parse_plan_spec("200x2").unwrap(), (200.0, 2));
        assert_eq!(parse_plan_spec("10*3").unwrap(), (10.0, 3));
        assert_eq!(parse_plan_spec("none").unwrap(), (0.0, 1));
        assert_eq!(parse_plan_spec("off").unwrap(), (0.0, 1));
    }

    #[test]
    fn flags_fill_only_named_sources() {
        let cfg = from_flags(&InitArgs {
            claude_code: Some("200x2".into()),
            opencode: Some("10".into()),
            ..InitArgs::default()
        })
        .unwrap();
        assert_eq!(cfg.subscriptions.claude_code.usd_per_month, 200.0);
        assert_eq!(cfg.subscriptions.claude_code.accounts, 2);
        assert_eq!(cfg.subscriptions.codex.usd_per_month, 0.0);
        assert_eq!(cfg.subscriptions.opencode.usd_per_month, 10.0);
        assert!(!cfg.subscriptions.grok.include_in_total);
    }

    #[test]
    fn grok_flag_sets_include_in_total() {
        let cfg = from_flags(&InitArgs {
            grok: Some("300".into()),
            ..InitArgs::default()
        })
        .unwrap();
        assert_eq!(cfg.subscriptions.grok.usd_per_month, 300.0);
        assert!(cfg.subscriptions.grok.include_in_total);
    }
}
