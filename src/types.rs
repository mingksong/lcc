use serde::{Deserialize, Serialize};

/// Token counts used by `pricing::cost`. Reasoning is not a field (A5).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct TokenBucket {
    #[serde(default)]
    pub input: u64,
    #[serde(default)]
    pub output: u64,
    #[serde(default)]
    pub cache_read: u64,
    #[serde(default)]
    pub cache_write: u64,
}

impl TokenBucket {
    pub fn new(input: u64, output: u64, cache_read: u64, cache_write: u64) -> Self {
        Self {
            input,
            output,
            cache_read,
            cache_write,
        }
    }

    pub fn add(&mut self, other: TokenBucket) {
        self.input += other.input;
        self.output += other.output;
        self.cache_read += other.cache_read;
        self.cache_write += other.cache_write;
    }

    pub fn total_prompt(self) -> u64 {
        self.input.saturating_add(self.cache_read)
    }

    /// cache_read / (input + cache_read). None if both are 0.
    pub fn cache_hit(self) -> Option<f64> {
        let den = self.total_prompt();
        if den == 0 {
            None
        } else {
            Some(self.cache_read as f64 / den as f64)
        }
    }
}

/// Usage source. Grok is subscription-only (no v1 adapter).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Source {
    ClaudeCode,
    Codex,
    Cursor,
    Opencode,
    Grok,
}

impl Source {
    pub const ADAPTERS: [Source; 4] = [
        Source::ClaudeCode,
        Source::Codex,
        Source::Cursor,
        Source::Opencode,
    ];

    /// Local readers we actually scan. Cursor is CSV-only (empty if no file).
    pub const LIVE: [Source; 5] = [
        Source::ClaudeCode,
        Source::Codex,
        Source::Cursor,
        Source::Opencode,
        Source::Grok,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            Source::ClaudeCode => "claude-code",
            Source::Codex => "codex",
            Source::Cursor => "cursor",
            Source::Opencode => "opencode",
            Source::Grok => "grok",
        }
    }

    pub fn display_name(self) -> &'static str {
        match self {
            Source::ClaudeCode => "Claude Code",
            Source::Codex => "Codex",
            Source::Cursor => "Cursor",
            Source::Opencode => "OpenCode",
            Source::Grok => "Grok",
        }
    }

    /// 구독·로그가 붙는 제조사/제품. Cursor는 CSV가 있을 때만 토큰 행이 생김.
    pub fn vendor(self) -> &'static str {
        match self {
            Source::ClaudeCode => "Anthropic",
            Source::Codex => "OpenAI",
            Source::Cursor => "Cursor",
            Source::Opencode => "OpenCode",
            Source::Grok => "xAI",
        }
    }

    pub fn parse(name: &str) -> Option<Self> {
        match name.trim().to_ascii_lowercase().as_str() {
            "anthropic" | "claude" | "claude-code" | "claude_code" => Some(Source::ClaudeCode),
            "openai" | "codex" => Some(Source::Codex),
            "cursor" => Some(Source::Cursor),
            "opencode" => Some(Source::Opencode),
            "xai" | "grok" => Some(Source::Grok),
            _ => None,
        }
    }

    /// Comma list (`anthropic,openai`). First unknown name is the error.
    pub fn parse_csv(s: &str) -> Result<Vec<Source>, String> {
        let mut out = Vec::new();
        for part in s.split(',') {
            let part = part.trim();
            if part.is_empty() {
                continue;
            }
            match Self::parse(part) {
                Some(src) => {
                    if !out.contains(&src) {
                        out.push(src);
                    }
                }
                None => return Err(part.to_string()),
            }
        }
        if out.is_empty() {
            return Err(s.trim().to_string());
        }
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vendor_aliases() {
        assert_eq!(Source::parse("anthropic"), Some(Source::ClaudeCode));
        assert_eq!(Source::parse("Claude"), Some(Source::ClaudeCode));
        assert_eq!(Source::parse("claude-code"), Some(Source::ClaudeCode));
        assert_eq!(Source::parse("openai"), Some(Source::Codex));
        assert_eq!(Source::parse("codex"), Some(Source::Codex));
        assert_eq!(Source::parse("xai"), Some(Source::Grok));
        assert_eq!(Source::parse("grok"), Some(Source::Grok));
        assert_eq!(Source::parse("opencode"), Some(Source::Opencode));
        assert_eq!(Source::parse("nope"), None);
    }

    #[test]
    fn parse_csv_unknown_returns_the_bad_token() {
        assert_eq!(Source::parse_csv("anthropic,nope").unwrap_err(), "nope");
        assert_eq!(
            Source::parse_csv("anthropic,openai").unwrap(),
            vec![Source::ClaudeCode, Source::Codex]
        );
    }
}

impl std::fmt::Display for Source {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}
