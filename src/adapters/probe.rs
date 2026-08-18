//! Cheap path checks. No full parse.

use std::path::PathBuf;

use crate::types::Source;

use super::{walk_jsonl, walk_named_jsonl};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProbeKind {
    Ok,
    Empty,
    Missing,
}

#[derive(Debug, Clone)]
pub struct SourceProbe {
    pub source: Source,
    pub kind: ProbeKind,
    pub files: usize,
    pub hint: String,
}

impl SourceProbe {
    pub fn line(&self) -> String {
        match self.kind {
            ProbeKind::Ok => format!("{} 읽음 {}파일", self.source.vendor(), self.files),
            ProbeKind::Empty => format!("{} 비어 있음 {}", self.source.vendor(), self.hint),
            ProbeKind::Missing => format!("{} 없음 {}", self.source.vendor(), self.hint),
        }
    }
}

pub fn probe_all() -> Vec<SourceProbe> {
    vec![
        probe_jsonl(
            Source::ClaudeCode,
            dirs_home().map(|h| h.join(".claude/projects")),
        ),
        probe_jsonl(
            Source::Codex,
            dirs_home().map(|h| {
                std::env::var_os("CODEX_HOME")
                    .map(PathBuf::from)
                    .unwrap_or_else(|| h.join(".codex"))
                    .join("sessions")
            }),
        ),
        probe_file(
            Source::Opencode,
            dirs_home().map(|h| {
                std::env::var_os("XDG_DATA_HOME")
                    .map(PathBuf::from)
                    .unwrap_or_else(|| h.join(".local/share"))
                    .join("opencode/opencode.db")
            }),
        ),
        probe_named(
            Source::Grok,
            dirs_home().map(|h| {
                std::env::var_os("GROK_HOME")
                    .map(PathBuf::from)
                    .unwrap_or_else(|| h.join(".grok"))
                    .join("sessions")
            }),
            "updates.jsonl",
        ),
        probe_cursor(),
    ]
}

fn probe_cursor() -> SourceProbe {
    let paths = super::cursor::discover_paths();
    let existing: Vec<_> = paths.iter().filter(|p| p.is_file()).cloned().collect();
    if !existing.is_empty() {
        return SourceProbe {
            source: Source::Cursor,
            kind: ProbeKind::Ok,
            files: existing.len(),
            hint: existing[0].display().to_string(),
        };
    }
    let hint = paths
        .first()
        .map(|p| p.display().to_string())
        .unwrap_or_else(|| {
            "--cursor-csv / CURSOR_CSV / ~/.config/tokscale/cursor-cache/usage*.csv".into()
        });
    SourceProbe {
        source: Source::Cursor,
        kind: ProbeKind::Missing,
        files: 0,
        hint,
    }
}

fn dirs_home() -> Option<PathBuf> {
    std::env::var_os("HOME").map(PathBuf::from)
}

fn probe_jsonl(source: Source, dir: Option<PathBuf>) -> SourceProbe {
    let Some(dir) = dir else {
        return missing(source, "~");
    };
    if !dir.is_dir() {
        return missing(source, &dir.display().to_string());
    }
    let mut files = Vec::new();
    walk_jsonl(&dir, &mut files);
    if files.is_empty() {
        SourceProbe {
            source,
            kind: ProbeKind::Empty,
            files: 0,
            hint: dir.display().to_string(),
        }
    } else {
        SourceProbe {
            source,
            kind: ProbeKind::Ok,
            files: files.len(),
            hint: dir.display().to_string(),
        }
    }
}

fn probe_named(source: Source, dir: Option<PathBuf>, name: &str) -> SourceProbe {
    let Some(dir) = dir else {
        return missing(source, "~");
    };
    if !dir.is_dir() {
        return missing(source, &dir.display().to_string());
    }
    let mut files = Vec::new();
    walk_named_jsonl(&dir, name, &mut files);
    if files.is_empty() {
        SourceProbe {
            source,
            kind: ProbeKind::Empty,
            files: 0,
            hint: dir.display().to_string(),
        }
    } else {
        SourceProbe {
            source,
            kind: ProbeKind::Ok,
            files: files.len(),
            hint: dir.display().to_string(),
        }
    }
}

fn probe_file(source: Source, path: Option<PathBuf>) -> SourceProbe {
    let Some(path) = path else {
        return missing(source, "~");
    };
    if path.is_file() {
        SourceProbe {
            source,
            kind: ProbeKind::Ok,
            files: 1,
            hint: path.display().to_string(),
        }
    } else {
        missing(source, &path.display().to_string())
    }
}

fn missing(source: Source, hint: &str) -> SourceProbe {
    SourceProbe {
        source,
        kind: ProbeKind::Missing,
        files: 0,
        hint: hint.to_string(),
    }
}

pub fn format_doctor(probes: &[SourceProbe]) -> String {
    let mut out = String::from("lcc doctor\n");
    for p in probes {
        out.push_str(&format!("  {}\n", p.line()));
    }
    out
}

pub fn format_header(probes: &[SourceProbe]) -> String {
    probes
        .iter()
        .map(|p| match p.kind {
            ProbeKind::Ok => format!("{} {}", p.source.vendor(), p.files),
            ProbeKind::Empty => format!("{} 빈칸", p.source.vendor()),
            ProbeKind::Missing => format!("{} –", p.source.vendor()),
        })
        .collect::<Vec<_>>()
        .join(" · ")
}
