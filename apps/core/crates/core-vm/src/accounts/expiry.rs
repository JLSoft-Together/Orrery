use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::js::js_trim;

pub const EXPIRY_WINDOW_MS: f64 = 24.0 * 3_600_000.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ExpiryUnit {
    M,
    H,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct LoginExpiry {
    pub unit: ExpiryUnit,
    pub value: u64,
}

fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let mp = (m + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

fn days_in_month(y: i64, m: i64) -> i64 {
    match m {
        2 if (y % 4 == 0 && y % 100 != 0) || y % 400 == 0 => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

struct Cursor<'a> {
    b: &'a [u8],
    i: usize,
}

impl Cursor<'_> {
    fn digits(&mut self, n: usize) -> Option<i64> {
        let end = self.i.checked_add(n)?;
        let slice = self.b.get(self.i..end)?;
        if !slice.iter().all(u8::is_ascii_digit) {
            return None;
        }
        self.i = end;
        std::str::from_utf8(slice).ok()?.parse().ok()
    }

    fn eat(&mut self, c: u8) -> bool {
        if self.b.get(self.i) == Some(&c) {
            self.i += 1;
            true
        } else {
            false
        }
    }

    fn done(&self) -> bool {
        self.i == self.b.len()
    }
}

fn parse_year(c: &mut Cursor) -> Option<i64> {
    if c.eat(b'+') {
        return c.digits(6);
    }
    if c.eat(b'-') {
        let y = c.digits(6)?;
        return (y != 0).then_some(-y);
    }
    c.digits(4)
}

pub(crate) fn date_parse(s: &str) -> Option<f64> {
    let mut c = Cursor { b: s.as_bytes(), i: 0 };
    let year = parse_year(&mut c)?;
    let (mut month, mut day) = (1, 1);
    if c.eat(b'-') {
        month = c.digits(2)?;
        if c.eat(b'-') {
            day = c.digits(2)?;
        }
    }
    if !(1..=12).contains(&month) || day < 1 || day > days_in_month(year, month) {
        return None;
    }
    let (mut h, mut mi, mut sec, mut ms) = (0, 0, 0, 0);
    let mut offset_min = 0;
    if c.eat(b'T') {
        h = c.digits(2)?;
        if !c.eat(b':') {
            return None;
        }
        mi = c.digits(2)?;
        if c.eat(b':') {
            sec = c.digits(2)?;
            if c.eat(b'.') {
                let start = c.i;
                while c.b.get(c.i).is_some_and(u8::is_ascii_digit) {
                    c.i += 1;
                }
                if c.i == start {
                    return None;
                }
                let frac = &s[start..c.i];
                ms = format!("{frac:0<3}")[..3].parse().ok()?;
            }
        }
        let zulu = c.eat(b'Z');
        if !zulu && c.b.get(c.i).is_some_and(|b| *b == b'+' || *b == b'-') {
            let sign = if c.b[c.i] == b'-' { -1 } else { 1 };
            c.i += 1;
            let oh = c.digits(2)?;
            if !c.eat(b':') {
                return None;
            }
            let om = c.digits(2)?;
            if oh > 23 || om > 59 {
                return None;
            }
            offset_min = sign * (oh * 60 + om);
        }
        if h > 24 || mi > 59 || sec > 59 || (h == 24 && (mi, sec, ms) != (0, 0, 0)) {
            return None;
        }
    }
    if !c.done() {
        return None;
    }
    let secs = days_from_civil(year, month, day) * 86_400 + h * 3600 + mi * 60 + sec - offset_min * 60;
    Some((secs * 1000 + ms) as f64)
}

pub fn parse_expires_at(raw: &Value) -> Option<f64> {
    let n = match raw {
        Value::Number(n) => n.as_f64()?,
        Value::String(s) => {
            let t = js_trim(s);
            if t.is_empty() {
                return None;
            }
            if t.bytes().all(|b| b.is_ascii_digit()) {
                t.parse::<f64>().ok()?
            } else {
                date_parse(t)?
            }
        }
        _ => return None,
    };
    (n.is_finite() && n > 0.0).then_some(n)
}

pub fn login_expiry(expires_at: Option<f64>, now: f64) -> Option<LoginExpiry> {
    let at = expires_at.filter(|x| x.is_finite())?;
    let left = at - now;
    if left <= 0.0 || left >= EXPIRY_WINDOW_MS {
        return None;
    }
    if left < 3_600_000.0 {
        Some(LoginExpiry { unit: ExpiryUnit::M, value: ((left / 60_000.0).ceil() as u64).max(1) })
    } else {
        Some(LoginExpiry { unit: ExpiryUnit::H, value: (left / 3_600_000.0).floor() as u64 })
    }
}
