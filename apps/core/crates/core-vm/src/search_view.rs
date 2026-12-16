use std::collections::BTreeSet;

use serde::Serialize;

use crate::devices::inspect::SearchQuery;
use crate::js_re::Re;
use crate::todo_view::Match;

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum SearchRow {
    File { path: String, count: usize, collapsed: bool, first: usize },
    Match { path: String, line: f64, text: String, index: usize },
}

pub fn search_rows(matches: &[Match], collapsed: &BTreeSet<String>) -> Vec<SearchRow> {
    let mut rows = Vec::new();
    let mut i = 0;
    while i < matches.len() {
        let path = &matches[i].path;
        let mut j = i;
        while j < matches.len() && matches[j].path == *path {
            j += 1;
        }
        let shut = collapsed.contains(path);
        rows.push(SearchRow::File { path: path.clone(), count: j - i, collapsed: shut, first: i });
        if !shut {
            for (k, m) in matches.iter().enumerate().take(j).skip(i) {
                rows.push(SearchRow::Match { path: path.clone(), line: m.line, text: m.text.clone(), index: k });
            }
        }
        i = j;
    }
    rows
}

pub fn file_count(matches: &[Match]) -> usize {
    (0..matches.len()).filter(|&i| i == 0 || matches[i].path != matches[i - 1].path).count()
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct HitRun {
    pub text: String,
    pub hit: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum RunKind {
    Plain,
    Del,
    Ins,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ReplaceRun {
    pub text: String,
    pub kind: RunKind,
}

struct Found {
    start: usize,
    end: usize,
    groups: Vec<Option<String>>,
}

fn is_word_char(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

fn fold(c: char) -> char {
    let mut l = c.to_lowercase();
    match (l.next(), l.next()) {
        (Some(x), None) => x,
        _ => c,
    }
}

fn bounded(t: &[char], start: usize, end: usize) -> bool {
    (start == 0 || !is_word_char(t[start - 1])) && (end >= t.len() || !is_word_char(t[end]))
}

fn find_all(text: &str, q: &SearchQuery) -> Vec<Found> {
    let t: Vec<char> = text.chars().collect();
    let mut out = Vec::new();
    if q.regex {
        let re = Re::new(&q.q, if q.case_sensitive { "u" } else { "ui" });
        for (start, groups) in re.find_all(text) {
            let len = groups.first().and_then(|g| g.as_ref()).map_or(0, |g| g.chars().count());
            if len == 0 {
                continue;
            }
            let end = start + len;
            if q.word && !bounded(&t, start, end) {
                continue;
            }
            out.push(Found { start, end, groups });
        }
        return out;
    }
    let needle: Vec<char> = q.q.chars().collect();
    if needle.is_empty() {
        return out;
    }
    let same = |a: char, b: char| if q.case_sensitive { a == b } else { a == b || fold(a) == fold(b) };
    let mut s = 0;
    while s + needle.len() <= t.len() {
        let hit = (0..needle.len()).all(|k| same(t[s + k], needle[k])) && (!q.word || bounded(&t, s, s + needle.len()));
        if hit {
            let e = s + needle.len();
            out.push(Found { start: s, end: e, groups: vec![Some(t[s..e].iter().collect())] });
            s = e;
        } else {
            s += 1;
        }
    }
    out
}

fn slice(t: &[char], a: usize, b: usize) -> String {
    t[a..b].iter().collect()
}

pub fn hit_runs(text: &str, q: &SearchQuery) -> Vec<HitRun> {
    let t: Vec<char> = text.chars().collect();
    let mut out = Vec::new();
    let mut last = 0;
    for f in find_all(text, q) {
        if f.start > last {
            out.push(HitRun { text: slice(&t, last, f.start), hit: false });
        }
        out.push(HitRun { text: slice(&t, f.start, f.end), hit: true });
        last = f.end;
        if out.len() > 40 {
            break;
        }
    }
    if last < t.len() {
        out.push(HitRun { text: slice(&t, last, t.len()), hit: false });
    }
    if out.is_empty() {
        out.push(HitRun { text: text.to_string(), hit: false });
    }
    out
}

pub fn expand_replacement(template: &str, groups: &[Option<String>], regex: bool) -> String {
    if !regex {
        return template.to_string();
    }
    let c: Vec<char> = template.chars().collect();
    let mut out = String::new();
    let mut i = 0;
    while i < c.len() {
        if c[i] == '$' && i + 1 < c.len() {
            let k = c[i + 1];
            if k == '&' {
                out.push_str(groups.first().and_then(|g| g.as_deref()).unwrap_or(""));
                i += 2;
                continue;
            }
            if let Some(n) = k.to_digit(10).filter(|n| *n >= 1) {
                let n = n as usize;
                if n < groups.len() {
                    out.push_str(groups[n].as_deref().unwrap_or(""));
                } else {
                    out.push('$');
                    out.push(k);
                }
                i += 2;
                continue;
            }
        }
        out.push(c[i]);
        i += 1;
    }
    out
}

pub fn replace_runs(text: &str, q: &SearchQuery, template: &str) -> Vec<ReplaceRun> {
    let t: Vec<char> = text.chars().collect();
    let mut out = Vec::new();
    let mut last = 0;
    for f in find_all(text, q) {
        if f.start > last {
            out.push(ReplaceRun { text: slice(&t, last, f.start), kind: RunKind::Plain });
        }
        out.push(ReplaceRun { text: slice(&t, f.start, f.end), kind: RunKind::Del });
        let next = expand_replacement(template, &f.groups, q.regex);
        if !next.is_empty() {
            out.push(ReplaceRun { text: next, kind: RunKind::Ins });
        }
        last = f.end;
        if out.len() > 60 {
            break;
        }
    }
    if last < t.len() {
        out.push(ReplaceRun { text: slice(&t, last, t.len()), kind: RunKind::Plain });
    }
    if out.is_empty() {
        out.push(ReplaceRun { text: text.to_string(), kind: RunKind::Plain });
    }
    out
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Tick {
    All,
    Some,
    None,
}

pub fn file_tick(first: usize, count: usize, skipped: &BTreeSet<usize>) -> Tick {
    let off = (first..first + count).filter(|k| skipped.contains(k)).count();
    if off == 0 {
        Tick::All
    } else if off == count {
        Tick::None
    } else {
        Tick::Some
    }
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct LineEdit {
    pub line: f64,
    pub text: String,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ReplaceTarget {
    pub path: String,
    pub lines: Vec<LineEdit>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ReplacePlan {
    pub files: Vec<ReplaceTarget>,
    pub lines: usize,
}

pub fn replace_plan(matches: &[Match], skipped: &BTreeSet<usize>) -> ReplacePlan {
    let mut files: Vec<ReplaceTarget> = Vec::new();
    let mut lines = 0;
    for (i, m) in matches.iter().enumerate() {
        if skipped.contains(&i) {
            continue;
        }
        let entry = LineEdit { line: m.line, text: m.text.clone() };
        match files.last_mut() {
            Some(l) if l.path == m.path => l.lines.push(entry),
            _ => files.push(ReplaceTarget { path: m.path.clone(), lines: vec![entry] }),
        }
        lines += 1;
    }
    ReplacePlan { files, lines }
}
