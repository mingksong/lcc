//! Terminal dashboard chrome. Grammar stolen from ccusage (box + box-drawing
//! table + `$12.40`), labels are what a person would say.

pub use crate::compact::tokens;

pub fn money(v: f64) -> String {
    format!("${v:.2}")
}

pub fn short_model(id: &str) -> String {
    let lower = id.to_ascii_lowercase();
    for key in ["opus", "sonnet", "haiku", "terra", "luna", "sol"] {
        if let Some(i) = lower.find(key) {
            return id[i..].to_string();
        }
    }
    id.rsplit(['/', ':'])
        .next()
        .unwrap_or(id)
        .trim()
        .to_string()
}

pub fn disp_w(s: &str) -> usize {
    strip_ansi(s).chars().map(ch_w).sum()
}

fn strip_ansi(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut chars = s.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\u{1b}' && chars.peek() == Some(&'[') {
            chars.next();
            for x in chars.by_ref() {
                if x.is_ascii_alphabetic() {
                    break;
                }
            }
            continue;
        }
        out.push(c);
    }
    out
}

fn ch_w(c: char) -> usize {
    match c {
        '\u{1100}'..='\u{115F}'
        | '\u{2E80}'..='\u{A4CF}'
        | '\u{AC00}'..='\u{D7A3}'
        | '\u{F900}'..='\u{FAFF}'
        | '\u{FE10}'..='\u{FE19}'
        | '\u{FF01}'..='\u{FF60}'
        | '\u{FFE0}'..='\u{FFE6}' => 2,
        _ => 1,
    }
}

pub fn pad_name(s: &str, width: usize) -> String {
    pad_cell(s, width, false)
}

fn pad_cell(s: &str, width: usize, right: bool) -> String {
    let pad = width.saturating_sub(disp_w(s));
    if right {
        format!("{}{}", " ".repeat(pad), s)
    } else {
        format!("{}{}", s, " ".repeat(pad))
    }
}

pub fn box_title(lines: &[&str]) -> String {
    let width = lines.iter().map(|l| disp_w(l)).max().unwrap_or(0).max(36);
    let inner = width + 2;
    let mut out = String::new();
    out.push_str(&format!("╭{}╮\n", "─".repeat(inner + 2)));
    out.push_str(&format!("│{}│\n", " ".repeat(inner + 2)));
    for line in lines {
        let pad = width.saturating_sub(disp_w(line));
        let left = pad / 2;
        let right = pad - left;
        out.push_str(&format!(
            "│  {}{}{}  │\n",
            " ".repeat(left),
            line,
            " ".repeat(right)
        ));
    }
    out.push_str(&format!("│{}│\n", " ".repeat(inner + 2)));
    out.push_str(&format!("╰{}╯\n", "─".repeat(inner + 2)));
    out
}

#[derive(Clone, Copy)]
pub enum Align {
    Left,
    Right,
}

pub fn table(headers: &[&str], aligns: &[Align], rows: &[Vec<String>]) -> String {
    let cols = headers.len();
    let mut widths: Vec<usize> = headers.iter().map(|h| disp_w(h)).collect();
    for row in rows {
        for (i, cell) in row.iter().enumerate().take(cols) {
            widths[i] = widths[i].max(disp_w(cell));
        }
    }
    for w in &mut widths {
        *w = (*w).max(4);
    }

    let mut out = String::new();
    out.push_str(&border('┌', '┬', '┐', &widths));
    out.push_str(&line(headers.iter().map(|s| s.to_string()).collect(), aligns, &widths));
    out.push_str(&border('├', '┼', '┤', &widths));
    for (idx, row) in rows.iter().enumerate() {
        let cells: Vec<String> = (0..cols)
            .map(|i| row.get(i).cloned().unwrap_or_default())
            .collect();
        out.push_str(&line(cells, aligns, &widths));
        if idx + 1 < rows.len() {
            out.push_str(&border('├', '┼', '┤', &widths));
        }
    }
    out.push_str(&border('└', '┴', '┘', &widths));
    out
}

fn border(left: char, mid: char, right: char, widths: &[usize]) -> String {
    let mut s = String::new();
    s.push(left);
    for (i, w) in widths.iter().enumerate() {
        s.push_str(&"─".repeat(w + 2));
        s.push(if i + 1 == widths.len() { right } else { mid });
    }
    s.push('\n');
    s
}

fn line(cells: Vec<String>, aligns: &[Align], widths: &[usize]) -> String {
    let mut s = String::from("│");
    for (i, cell) in cells.iter().enumerate() {
        let w = widths[i];
        let right = matches!(aligns.get(i), Some(Align::Right));
        s.push(' ');
        s.push_str(&pad_cell(cell, w, right));
        s.push(' ');
        s.push('│');
    }
    s.push('\n');
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn money_is_dollars_and_cents() {
        assert_eq!(money(12.903226), "$12.90");
        assert_eq!(money(0.0), "$0.00");
    }

    #[test]
    fn tokens_are_compact() {
        assert_eq!(crate::compact::compact_u64(80).plain(), "80");
        assert_eq!(crate::compact::compact_u64(1_200_000).plain(), "1.2M");
    }

    #[test]
    fn disp_w_ignores_ansi() {
        let painted = crate::compact::compact_u64(109_000_335_537).painted(true);
        assert_eq!(disp_w(&painted), disp_w("109.0B"));
    }

    #[test]
    fn short_model_strips_vendor() {
        assert_eq!(short_model("claude-opus-4-6"), "opus-4-6");
        assert_eq!(short_model("gpt-5.6-terra"), "terra");
    }
}
