//! Token counts → `405.1k` / `1.2M` / `109.0B`. One decimal.
//! `k`/`M` stay plain. `B` (and `T`) get emphasis color when the tty allows it.

use std::io::IsTerminal;
use std::sync::atomic::{AtomicBool, Ordering};

static NO_COLOR_FLAG: AtomicBool = AtomicBool::new(false);

/// `--no-color` wins over tty / `FORCE_COLOR`.
pub fn set_no_color(on: bool) {
    NO_COLOR_FLAG.store(on, Ordering::Relaxed);
}

const RESET: &str = "\x1b[0m";
const B_EMPHASIS: &str = "\x1b[1;93m"; // bold bright yellow

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Scale {
    Ones,
    Kilo,
    Mega,
    Giga,
    Tera,
}

impl Scale {
    pub fn suffix(self) -> &'static str {
        match self {
            Scale::Ones => "",
            Scale::Kilo => "k",
            Scale::Mega => "M",
            Scale::Giga => "B",
            Scale::Tera => "T",
        }
    }

    pub fn emphasize(self) -> bool {
        matches!(self, Scale::Giga | Scale::Tera)
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Compact {
    pub value: f64,
    pub scale: Scale,
}

impl Compact {
    pub fn plain(self) -> String {
        match self.scale {
            Scale::Ones => format!("{:.0}", self.value),
            _ => format!("{:.1}{}", self.value, self.scale.suffix()),
        }
    }

    pub fn painted(self, color: bool) -> String {
        let text = self.plain();
        if color && self.scale.emphasize() {
            format!("{B_EMPHASIS}{text}{RESET}")
        } else {
            text
        }
    }
}

pub fn compact_u64(n: u64) -> Compact {
    let mut v = n as f64;
    let mut scale = Scale::Ones;
    if v >= 1e12 {
        v /= 1e12;
        scale = Scale::Tera;
    } else if v >= 1e9 {
        v /= 1e9;
        scale = Scale::Giga;
    } else if v >= 1e6 {
        v /= 1e6;
        scale = Scale::Mega;
    } else if v >= 1e3 {
        v /= 1e3;
        scale = Scale::Kilo;
    }

    let mut rounded = (v * 10.0).round() / 10.0;
    if rounded >= 1000.0 {
        match scale {
            Scale::Ones => {
                rounded = 1.0;
                scale = Scale::Kilo;
            }
            Scale::Kilo => {
                rounded = 1.0;
                scale = Scale::Mega;
            }
            Scale::Mega => {
                rounded = 1.0;
                scale = Scale::Giga;
            }
            Scale::Giga => {
                rounded = 1.0;
                scale = Scale::Tera;
            }
            Scale::Tera => {}
        }
    }
    Compact {
        value: rounded,
        scale,
    }
}

pub fn color_enabled() -> bool {
    if NO_COLOR_FLAG.load(Ordering::Relaxed) {
        return false;
    }
    if std::env::var_os("NO_COLOR").is_some() {
        return false;
    }
    if std::env::var_os("FORCE_COLOR").is_some() {
        return true;
    }
    std::io::stdout().is_terminal()
}

pub fn tokens(n: u64) -> String {
    compact_u64(n).painted(color_enabled())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ones_stay_raw() {
        assert_eq!(compact_u64(0).plain(), "0");
        assert_eq!(compact_u64(80).plain(), "80");
        assert_eq!(compact_u64(999).plain(), "999");
    }

    #[test]
    fn kilo_one_decimal() {
        assert_eq!(compact_u64(1_000).plain(), "1.0k");
        assert_eq!(compact_u64(405_100).plain(), "405.1k");
        assert_eq!(compact_u64(1_250).plain(), "1.3k");
    }

    #[test]
    fn mega_and_billion() {
        assert_eq!(compact_u64(1_200_000).plain(), "1.2M");
        assert_eq!(compact_u64(6_350_000).plain(), "6.4M");
        assert_eq!(compact_u64(109_000_335_537).plain(), "109.0B");
        assert_eq!(compact_u64(1_100_000_000).plain(), "1.1B");
    }

    #[test]
    fn carry_up_on_rounding() {
        assert_eq!(compact_u64(999_950).plain(), "1.0M");
        assert_eq!(compact_u64(999_950_000).plain(), "1.0B");
    }

    #[test]
    fn only_b_is_painted() {
        let k = compact_u64(405_100).painted(true);
        let b = compact_u64(109_000_335_537).painted(true);
        assert_eq!(k, "405.1k");
        assert!(b.contains("109.0B"));
        assert!(b.contains('\u{1b}'));
        assert_eq!(compact_u64(109_000_335_537).painted(false), "109.0B");
    }

    #[test]
    fn no_color_flag_disables() {
        struct Reset;
        impl Drop for Reset {
            fn drop(&mut self) {
                set_no_color(false);
            }
        }
        let _g = Reset;
        set_no_color(true);
        assert!(!color_enabled());
        set_no_color(false);
    }
}
