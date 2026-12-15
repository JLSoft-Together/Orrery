use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::collate::locale_compare;
use crate::js::js_trim;

const CONSECUTIVE: f64 = 6.0;
const GAP: f64 = 1.0;
const NEG: f64 = f64::NEG_INFINITY;

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct FuzzyHit {
    pub item: String,
    pub score: f64,
    pub positions: Vec<usize>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Scored {
    pub score: f64,
    pub positions: Vec<usize>,
}

fn is_sep(c: u16) -> bool {
    matches!(c, 0x2F | 0x5C | 0x5F | 0x2D | 0x2E | 0x20)
}

fn is_upper(c: Option<u16>) -> bool {
    c.is_some_and(|c| (0x41..=0x5A).contains(&c))
}

fn is_lower(c: Option<u16>) -> bool {
    c.is_some_and(|c| (0x61..=0x7A).contains(&c))
}

fn boundary_bonus(target: &[u16], j: usize) -> f64 {
    if j == 0 {
        return 8.0;
    }
    let prev = target.get(j - 1).copied();
    if matches!(prev, Some(0x2F | 0x5C)) {
        return 9.0;
    }
    if prev.is_some_and(is_sep) {
        return 6.0;
    }
    if is_upper(target.get(j).copied()) && is_lower(prev) {
        return 5.0;
    }
    0.0
}

fn lower_units(s: &str) -> Vec<u16> {
    s.to_lowercase().replace('\\', "/").encode_utf16().collect()
}

pub fn fuzzy_score(query: &str, target: &str) -> Option<Scored> {
    let q = lower_units(query);
    let t = lower_units(target);
    let orig: Vec<u16> = target.encode_utf16().collect();
    let (m, n) = (q.len(), t.len());
    if m == 0 {
        return Some(Scored { score: 0.0, positions: Vec::new() });
    }
    if m > n {
        return None;
    }
    let (mut i, mut j) = (0, 0);
    while i < m {
        if j >= n {
            return None;
        }
        if q[i] == t[j] {
            i += 1;
        }
        j += 1;
    }
    let mut score: Vec<Vec<f64>> = Vec::with_capacity(m);
    let mut from: Vec<Vec<i32>> = Vec::with_capacity(m);
    for i in 0..m {
        let mut row = vec![NEG; n];
        let mut back = vec![-1i32; n];
        let mut best = NEG;
        let mut best_at: i32 = -1;
        for j in 0..n {
            if i > 0 && j > 0 {
                let prev = score[i - 1][j - 1];
                if j >= 2 && score[i - 1][j - 2] > best {
                    best = score[i - 1][j - 2];
                    best_at = (j - 2) as i32;
                }
                if q[i] != t[j] {
                    continue;
                }
                let run = if prev == NEG { NEG } else { prev + CONSECUTIVE };
                let jump = if best == NEG { NEG } else { best - GAP };
                if run == NEG && jump == NEG {
                    continue;
                }
                let bonus = 1.0 + boundary_bonus(&orig, j);
                if run >= jump {
                    row[j] = run + bonus;
                    back[j] = (j - 1) as i32;
                } else {
                    row[j] = jump + bonus;
                    back[j] = best_at;
                }
            } else if i == 0 && q[0] == t[j] {
                row[j] = 1.0 + boundary_bonus(&orig, j) - (j.min(20) as f64) * 0.05;
            }
        }
        score.push(row);
        from.push(back);
    }
    let last = &score[m - 1];
    let (mut end, mut top) = (-1i32, NEG);
    for (j, v) in last.iter().enumerate() {
        if *v > top {
            top = *v;
            end = j as i32;
        }
    }
    if end < 0 {
        return None;
    }
    let mut positions = vec![0usize; m];
    let mut j = end;
    for i in (0..m).rev() {
        positions[i] = j as usize;
        j = from[i][j as usize];
    }
    let base = t.iter().rposition(|c| *c == 0x2F).map_or(0, |p| p + 1);
    let in_name = positions.iter().filter(|p| **p >= base).count();
    let mut total = top + in_name as f64 * 2.0 - n as f64 * 0.02;
    if t[base.min(n)..].starts_with(&q) {
        total += 10.0;
    }
    Some(Scored { score: total, positions })
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct FilterOpts {
    pub limit: Option<usize>,
    pub recent: Vec<String>,
}

pub fn fuzzy_filter(items: &[String], query: &str, opts: &FilterOpts) -> Vec<FuzzyHit> {
    let limit = opts.limit.unwrap_or(200);
    let q = js_trim(query);
    if q.is_empty() {
        let known: std::collections::BTreeSet<&str> = items.iter().map(String::as_str).collect();
        let mut seen: std::collections::BTreeSet<&str> = std::collections::BTreeSet::new();
        let mut out = Vec::new();
        let chain = opts.recent.iter().filter(|r| known.contains(r.as_str())).chain(items.iter());
        for item in chain {
            if out.len() >= limit {
                break;
            }
            if !seen.insert(item.as_str()) {
                continue;
            }
            out.push(FuzzyHit { item: item.clone(), score: 0.0, positions: Vec::new() });
        }
        return out;
    }
    let mut rank: BTreeMap<&str, usize> = BTreeMap::new();
    for (i, r) in opts.recent.iter().enumerate() {
        rank.insert(r.as_str(), i);
    }
    let mut hits: Vec<FuzzyHit> = Vec::new();
    for item in items {
        let Some(res) = fuzzy_score(q, item) else { continue };
        let bonus = rank.get(item.as_str()).map_or(0.0, |r| 6.0 - (*r).min(5) as f64);
        hits.push(FuzzyHit { item: item.clone(), score: res.score + bonus, positions: res.positions });
    }
    hits.sort_by(|a, b| {
        b.score
            .total_cmp(&a.score)
            .then_with(|| a.item.encode_utf16().count().cmp(&b.item.encode_utf16().count()))
            .then_with(|| locale_compare(&a.item, &b.item))
    });
    hits.truncate(limit);
    hits
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct QuickOpen {
    pub query: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub line: Option<f64>,
}

fn is_line_term(c: char) -> bool {
    matches!(c, '\n' | '\r' | '\u{2028}' | '\u{2029}')
}

fn is_digits(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit())
}

pub fn parse_quick_open(input: &str) -> QuickOpen {
    let s = js_trim(input);
    let mut from = 0;
    while let Some(off) = s[from..].find(':') {
        let k = from + off;
        let prefix = &s[..k];
        if prefix.chars().any(is_line_term) {
            break;
        }
        let rest = &s[k + 1..];
        let (line, col) = match rest.split_once(':') {
            Some((a, b)) => (a, Some(b)),
            None => (rest, None),
        };
        if is_digits(line) && col.is_none_or(is_digits) {
            if prefix.is_empty() {
                break;
            }
            let n: f64 = line.parse().unwrap_or(f64::INFINITY);
            return QuickOpen { query: prefix.to_string(), line: Some(n.max(1.0)) };
        }
        from = k + 1;
    }
    QuickOpen { query: s.to_string(), line: None }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Run {
    pub text: String,
    pub hit: bool,
}

pub fn highlight_runs(text: &str, positions: &[usize]) -> Vec<Run> {
    let marks: std::collections::BTreeSet<usize> = positions.iter().copied().collect();
    let mut runs: Vec<(Vec<u16>, bool)> = Vec::new();
    for (i, unit) in text.encode_utf16().enumerate() {
        let hit = marks.contains(&i);
        match runs.last_mut() {
            Some((buf, h)) if *h == hit => buf.push(unit),
            _ => runs.push((vec![unit], hit)),
        }
    }
    runs.into_iter().map(|(buf, hit)| Run { text: String::from_utf16_lossy(&buf), hit }).collect()
}
