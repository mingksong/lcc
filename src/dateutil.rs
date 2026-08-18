//! Calendar helpers. No extra crate — YYYY-MM-DD only.

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Ymd {
    pub y: i32,
    pub m: u32,
    pub d: u32,
}

impl Ymd {
    pub fn parse(s: &str) -> anyhow::Result<Self> {
        let mut parts = s.split('-');
        let y: i32 = parts
            .next()
            .ok_or_else(|| anyhow::anyhow!("bad date {s}"))?
            .parse()?;
        let m: u32 = parts
            .next()
            .ok_or_else(|| anyhow::anyhow!("bad date {s}"))?
            .parse()?;
        let d: u32 = parts
            .next()
            .ok_or_else(|| anyhow::anyhow!("bad date {s}"))?
            .parse()?;
        if !(1..=12).contains(&m) || !(1..=31).contains(&d) {
            anyhow::bail!("bad date {s}");
        }
        Ok(Self { y, m, d })
    }

    pub fn iso(self) -> String {
        format!("{:04}-{:02}-{:02}", self.y, self.m, self.d)
    }

    /// Compact `08-18`. Same year assumed in a short range header.
    pub fn md(self) -> String {
        format!("{:02}-{:02}", self.m, self.d)
    }

    pub fn ym(self) -> (i32, u32) {
        (self.y, self.m)
    }

    pub fn first_of_month(self) -> Self {
        Self { d: 1, ..self }
    }

    pub fn last_of_month(self) -> Self {
        Self {
            d: crate::subscription::days_in_month(self.y, self.m),
            ..self
        }
    }

    /// 0 = Monday … 6 = Sunday (Sakamoto).
    pub fn weekday(self) -> u32 {
        let mut y = self.y;
        let m = self.m;
        let d = self.d;
        static T: [i32; 12] = [0, 3, 2, 5, 0, 3, 5, 1, 4, 6, 2, 4];
        if m < 3 {
            y -= 1;
        }
        let w = (y + y / 4 - y / 100 + y / 400 + T[(m - 1) as usize] + d as i32) % 7;
        // Sakamoto: 0=Sunday. Shift to Monday=0.
        ((w + 6) % 7) as u32
    }

    pub fn monday(self) -> Self {
        let mut cur = self;
        for _ in 0..self.weekday() {
            cur = cur.prev();
        }
        cur
    }

    pub fn sunday(self) -> Self {
        let mut cur = self.monday();
        for _ in 0..6 {
            cur = cur.next();
        }
        cur
    }

    pub fn next(self) -> Self {
        let dim = crate::subscription::days_in_month(self.y, self.m);
        if self.d < dim {
            return Self {
                d: self.d + 1,
                ..self
            };
        }
        if self.m < 12 {
            return Self {
                y: self.y,
                m: self.m + 1,
                d: 1,
            };
        }
        Self {
            y: self.y + 1,
            m: 1,
            d: 1,
        }
    }

    pub fn prev(self) -> Self {
        if self.d > 1 {
            return Self {
                d: self.d - 1,
                ..self
            };
        }
        if self.m > 1 {
            let m = self.m - 1;
            return Self {
                y: self.y,
                m,
                d: crate::subscription::days_in_month(self.y, m),
            };
        }
        Self {
            y: self.y - 1,
            m: 12,
            d: 31,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Window {
    pub start: Ymd,
    pub end: Ymd,
}

impl Window {
    pub fn contains(self, d: Ymd) -> bool {
        d >= self.start && d <= self.end
    }

    pub fn clip(self, a: Ymd, b: Ymd) -> (Ymd, Ymd) {
        let s = if a < self.start { self.start } else { a };
        let e = if b > self.end { self.end } else { b };
        (s, e)
    }

    pub fn label(self) -> String {
        let dim = crate::subscription::days_in_month(self.start.y, self.start.m);
        if self.start.d == 1
            && self.end.y == self.start.y
            && self.end.m == self.start.m
            && self.end.d == dim
        {
            return format!(
                "{:04}-{:02}  ·  1일 – {}일",
                self.start.y, self.start.m, dim
            );
        }
        if self.start.y == self.end.y {
            format!("{} – {}", self.start.md(), self.end.md())
        } else {
            format!("{} – {}", self.start.iso(), self.end.iso())
        }
    }

    pub fn days(self) -> Vec<Ymd> {
        let mut out = Vec::new();
        let mut cur = self.start;
        while cur <= self.end {
            out.push(cur);
            if cur == self.end {
                break;
            }
            cur = cur.next();
        }
        out
    }

    /// Monday-start weeks that overlap this window, clipped to the window.
    pub fn weeks(self) -> Vec<(Ymd, Ymd)> {
        let mut out = Vec::new();
        let mut mon = self.start.monday();
        while mon <= self.end {
            let sun = mon.sunday();
            let (a, b) = self.clip(mon, sun);
            if a <= b {
                out.push((a, b));
            }
            mon = sun.next();
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn known_weekday() {
        // 2026-08-18 is Tuesday.
        let d = Ymd::parse("2026-08-18").unwrap();
        assert_eq!(d.weekday(), 1);
        assert_eq!(d.monday().iso(), "2026-08-17");
        assert_eq!(d.sunday().iso(), "2026-08-23");
    }
}
