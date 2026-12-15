use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::derive::local::{civil_from_days, Zone};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BlameCommit {
    pub author: String,
    #[serde(default)]
    pub time: i64,
    #[serde(default)]
    pub summary: String,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct BlameData {
    #[serde(default)]
    pub root: String,
    pub commits: BTreeMap<String, BlameCommit>,
    pub lines: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BlameRow {
    pub text: String,
    pub title: String,
    pub hash: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Style {
    Us,
    Gb,
    Vi,
}

fn style(locale: &str) -> Style {
    let l = locale.to_ascii_lowercase();
    if l.starts_with("vi") {
        Style::Vi
    } else if l == "en" || l.starts_with("en-us") || !l.starts_with("en") {
        Style::Us
    } else {
        Style::Gb
    }
}

struct Local {
    y: i64,
    mo: i64,
    d: i64,
    h: i64,
    mi: i64,
    s: i64,
}

fn local(ms: i64, zone: &dyn Zone) -> Local {
    let t = ms + i64::from(zone.offset_min(ms)) * 60_000;
    let (y, mo, d) = civil_from_days(t.div_euclid(86_400_000));
    let sec = t.rem_euclid(86_400_000) / 1000;
    Local { y, mo, d, h: sec / 3600, mi: sec % 3600 / 60, s: sec % 60 }
}

pub fn short_date(ms: i64, locale: &str, zone: &dyn Zone) -> String {
    let t = local(ms, zone);
    let yy = t.y.rem_euclid(100);
    match style(locale) {
        Style::Us => format!("{:02}/{:02}/{yy:02}", t.mo, t.d),
        Style::Gb | Style::Vi => format!("{:02}/{:02}/{yy:02}", t.d, t.mo),
    }
}

pub fn long_date_time(ms: i64, locale: &str, zone: &dyn Zone) -> String {
    let t = local(ms, zone);
    match style(locale) {
        Style::Us => {
            let h12 = if t.h % 12 == 0 { 12 } else { t.h % 12 };
            let ap = if t.h < 12 { "AM" } else { "PM" };
            format!("{}/{}/{}, {h12}:{:02}:{:02} {ap}", t.mo, t.d, t.y, t.mi, t.s)
        }
        Style::Gb => format!("{:02}/{:02}/{}, {:02}:{:02}:{:02}", t.d, t.mo, t.y, t.h, t.mi, t.s),
        Style::Vi => format!("{:02}:{:02}:{:02} {}/{}/{}", t.h, t.mi, t.s, t.d, t.mo, t.y),
    }
}

fn short_hash(hash: &str) -> String {
    hash.chars().take(8).collect()
}

pub fn blame_rows(res: &BlameData, locale: &str, uncommitted: &str, zone: &dyn Zone) -> Vec<BlameRow> {
    res.lines
        .iter()
        .enumerate()
        .map(|(i, hash)| {
            let c = if hash.is_empty() { None } else { res.commits.get(hash) };
            let (label, title) = match c {
                Some(c) => {
                    let day = if c.time != 0 { short_date(c.time, locale, zone) } else { String::new() };
                    let when = if c.time != 0 { format!(", {}", long_date_time(c.time, locale, zone)) } else { String::new() };
                    (format!("{}, {day}", c.author), format!("{} {}\n{}{when}", short_hash(hash), c.summary, c.author))
                }
                None => (uncommitted.to_string(), uncommitted.to_string()),
            };
            let text = if i > 0 && res.lines[i - 1] == *hash { String::new() } else { label };
            BlameRow { text, title, hash: hash.clone() }
        })
        .collect()
}
