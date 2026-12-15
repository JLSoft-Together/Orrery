use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::js::{collapse_space, js_num, js_space, js_trim};

pub const COMPARE_MAX_DIFF: usize = 500;
pub const COMPARE_MAX_LINES: usize = 200_000;
pub const HISTORY_PAGE: usize = 1000;

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct RunHistoryEntry {
    pub id: String,
    pub start: f64,
    pub end: Option<f64>,
    pub exit_code: Option<i64>,
    pub pinned: bool,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct RunLogLine {
    pub text: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct DiffLine {
    pub index: usize,
    pub text: String,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RunCompare {
    pub old_code: Option<i64>,
    pub new_code: Option<i64>,
    pub old_ms: Option<f64>,
    pub new_ms: Option<f64>,
    pub only_old: Vec<DiffLine>,
    pub only_new: Vec<DiffLine>,
    pub total_only_old: usize,
    pub total_only_new: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct DefaultCompare {
    pub baseline: String,
    pub latest: String,
}

fn is_word(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}

fn nd(c: &[char], i: usize, n: usize) -> bool {
    (0..n).all(|k| c.get(i + k).is_some_and(char::is_ascii_digit))
}

fn at(c: &[char], i: usize, ch: char) -> bool {
    c.get(i) == Some(&ch)
}

fn at_any(c: &[char], i: usize, set: &str) -> bool {
    c.get(i).is_some_and(|x| set.contains(*x))
}

fn digits_end(c: &[char], mut i: usize) -> usize {
    while nd(c, i, 1) {
        i += 1;
    }
    i
}

fn wb(c: &[char], i: usize) -> bool {
    let before = i > 0 && c.get(i - 1).is_some_and(|x| is_word(*x));
    let after = c.get(i).is_some_and(|x| is_word(*x));
    before != after
}

fn scan(c: &[char], m: impl Fn(&[char], usize) -> Option<(usize, String)>) -> Vec<char> {
    let mut out = Vec::with_capacity(c.len());
    let mut i = 0;
    while i < c.len() {
        match m(c, i) {
            Some((end, to)) if end > i => {
                out.extend(to.chars());
                i = end;
            }
            _ => {
                out.push(c[i]);
                i += 1;
            }
        }
    }
    out
}

fn ts_full(c: &[char], i: usize) -> Option<(usize, String)> {
    let ok = nd(c, i, 4) && at(c, i + 4, '-') && nd(c, i + 5, 2) && at(c, i + 7, '-') && nd(c, i + 8, 2) && at_any(c, i + 10, "T ") && nd(c, i + 11, 2) && at(c, i + 13, ':') && nd(c, i + 14, 2) && at(c, i + 16, ':') && nd(c, i + 17, 2);
    if !ok {
        return None;
    }
    let mut j = i + 19;
    if at_any(c, j, ".,") && nd(c, j + 1, 1) {
        j = digits_end(c, j + 1);
    }
    if at(c, j, 'Z') {
        j += 1;
    } else if at_any(c, j, "+-") && nd(c, j + 1, 2) {
        let k = j + 3;
        if at(c, k, ':') {
            if nd(c, k + 1, 2) {
                j = k + 3;
            }
        } else if nd(c, k, 2) {
            j = k + 2;
        }
    }
    Some((j, "<ts>".into()))
}

fn ts_logcat(c: &[char], i: usize) -> Option<(usize, String)> {
    let ok = wb(c, i) && nd(c, i, 2) && at(c, i + 2, '-') && nd(c, i + 3, 2) && at(c, i + 5, ' ') && nd(c, i + 6, 2) && at(c, i + 8, ':') && nd(c, i + 9, 2) && at(c, i + 11, ':') && nd(c, i + 12, 2);
    if !ok {
        return None;
    }
    let mut j = i + 14;
    if at(c, j, '.') && nd(c, j + 1, 1) {
        j = digits_end(c, j + 1);
    }
    Some((j, "<ts>".into()))
}

fn ts_clock(c: &[char], i: usize) -> Option<(usize, String)> {
    if !wb(c, i) {
        return None;
    }
    for first in [2usize, 1] {
        let ok = nd(c, i, first) && at(c, i + first, ':') && nd(c, i + first + 1, 2) && at(c, i + first + 3, ':') && nd(c, i + first + 4, 2);
        if !ok {
            continue;
        }
        let j0 = i + first + 6;
        if at_any(c, j0, ".,") && nd(c, j0 + 1, 1) {
            let end = digits_end(c, j0 + 1);
            if let Some(e) = (j0 + 2..=end).rev().find(|e| wb(c, *e)) {
                return Some((e, "<ts>".into()));
            }
        }
        if wb(c, j0) {
            return Some((j0, "<ts>".into()));
        }
    }
    None
}

fn tmp_runs(c: &[char]) -> Vec<char> {
    let allowed = |x: char| !(js_space(x) || matches!(x, '\'' | '"' | '`'));
    let sep = |x: char| x == '/' || x == '\\';
    let mut out = Vec::with_capacity(c.len());
    let mut i = 0;
    while i < c.len() {
        if !allowed(c[i]) {
            out.push(c[i]);
            i += 1;
            continue;
        }
        let mut r = i;
        while r < c.len() && allowed(c[r]) {
            r += 1;
        }
        let word = |p: usize, w: &str| w.chars().enumerate().all(|(k, ch)| c.get(p + k).is_some_and(|x| x.to_ascii_lowercase() == ch));
        let hit = (i..r).any(|p| {
            sep(c[p]) && ((word(p + 1, "temp") && p + 5 < r && sep(c[p + 5])) || (word(p + 1, "tmp") && p + 4 < r && sep(c[p + 4])))
        });
        if hit {
            out.extend("<tmp>".chars());
        } else {
            out.extend(&c[i..r]);
        }
        i = r;
    }
    out
}

fn var_folders(c: &[char], i: usize) -> Option<(usize, String)> {
    const HEAD: &str = "/var/folders/";
    if !HEAD.chars().enumerate().all(|(k, ch)| c.get(i + k) == Some(&ch)) {
        return None;
    }
    let mut j = i + HEAD.len();
    while j < c.len() && !(js_space(c[j]) || matches!(c[j], '\'' | '"' | '`')) {
        j += 1;
    }
    Some((j, "<tmp>".into()))
}

fn pid_word(c: &[char], i: usize) -> Option<(usize, String)> {
    if !wb(c, i) {
        return None;
    }
    let kw = ["pid", "PID", "process", "Process"].into_iter().find(|k| k.chars().enumerate().all(|(n, ch)| c.get(i + n) == Some(&ch)))?;
    let mut j = i + kw.len();
    while at_any(c, j, " =:") {
        j += 1;
    }
    nd(c, j, 1).then(|| (digits_end(c, j), format!("{kw} <pid>")))
}

fn bracket_pid(open: char, close: char, to: &'static str) -> impl Fn(&[char], usize) -> Option<(usize, String)> {
    move |c, i| {
        if !at(c, i, open) || !nd(c, i + 1, 2) {
            return None;
        }
        let e = digits_end(c, i + 1);
        at(c, e, close).then(|| (e + 1, to.to_string()))
    }
}

fn hex_run(c: &[char], i: usize) -> Option<(usize, String)> {
    if !wb(c, i) || !c[i].is_ascii_hexdigit() {
        return None;
    }
    let mut e = i;
    while c.get(e).is_some_and(char::is_ascii_hexdigit) {
        e += 1;
    }
    (e - i >= 8 && wb(c, e)).then(|| (e, "<hex>".into()))
}

fn duration(c: &[char], i: usize) -> Option<(usize, String)> {
    if !wb(c, i) || !nd(c, i, 1) {
        return None;
    }
    let mut j = digits_end(c, i);
    if at(c, j, '.') && nd(c, j + 1, 1) {
        j = digits_end(c, j + 1);
    }
    if c.get(j).is_some_and(|x| js_space(*x)) {
        j += 1;
    }
    if at(c, j, 'm') && at(c, j + 1, 's') && wb(c, j + 2) {
        return Some((j + 2, "<dur>".into()));
    }
    (at(c, j, 's') && wb(c, j + 1)).then(|| (j + 1, "<dur>".into()))
}

pub fn normalize_line(text: &str) -> String {
    let c: Vec<char> = text.chars().collect();
    let c = scan(&c, ts_full);
    let c = scan(&c, ts_logcat);
    let c = scan(&c, ts_clock);
    let c = tmp_runs(&c);
    let c = scan(&c, var_folders);
    let c = scan(&c, pid_word);
    let c = scan(&c, bracket_pid('(', ')', "(<pid>)"));
    let c = scan(&c, bracket_pid('[', ']', "[<pid>]"));
    let c = scan(&c, hex_run);
    let c = scan(&c, duration);
    let out: String = c.into_iter().collect();
    js_trim(&collapse_space(&out)).to_string()
}

pub fn duration_of(e: &RunHistoryEntry) -> Option<f64> {
    e.end.map(|end| (end - e.start).max(0.0))
}

fn to_fixed(x: f64, digits: u32) -> String {
    let p = 10f64.powi(digits as i32);
    let floor = (x * p).floor();
    if x.mul_add(p, -(floor + 0.5)) == 0.0 {
        let n = (floor + 1.0) as i64;
        return if digits == 0 { n.to_string() } else { format!("{}.{}", n / 10, n % 10) };
    }
    format!("{x:.*}", digits as usize)
}

pub fn format_duration(ms: Option<f64>) -> String {
    let Some(ms) = ms else { return String::new() };
    if ms < 1000.0 {
        return format!("{} ms", js_num((ms + 0.5).floor()));
    }
    let s = ms / 1000.0;
    if s < 60.0 {
        return format!("{} s", to_fixed(s, if s < 10.0 { 1 } else { 0 }));
    }
    let m = (s / 60.0).floor();
    format!("{} m {:02} s", js_num(m), (s - m * 60.0 + 0.5).floor() as i64)
}

pub fn format_bytes(n: f64) -> String {
    if n < 1024.0 {
        return format!("{} B", js_num(n));
    }
    if n < 1024.0 * 1024.0 {
        return format!("{} KB", to_fixed(n / 1024.0, if n < 10.0 * 1024.0 { 1 } else { 0 }));
    }
    format!("{} MB", to_fixed(n / 1024.0 / 1024.0, 1))
}

fn side(norm: &[String], lines: &[RunLogLine], other: &HashMap<&str, usize>) -> (Vec<DiffLine>, usize) {
    let mut used: HashMap<&str, usize> = HashMap::new();
    let mut list = Vec::new();
    let mut total = 0;
    for (i, n) in norm.iter().enumerate() {
        if n.is_empty() {
            continue;
        }
        let seen = used.entry(n.as_str()).or_insert(0);
        *seen += 1;
        if *seen <= other.get(n.as_str()).copied().unwrap_or(0) {
            continue;
        }
        total += 1;
        if list.len() < COMPARE_MAX_DIFF {
            list.push(DiffLine { index: i, text: lines[i].text.clone() });
        }
    }
    (list, total)
}

fn counts(norm: &[String]) -> HashMap<&str, usize> {
    let mut m = HashMap::new();
    for n in norm.iter().filter(|n| !n.is_empty()) {
        *m.entry(n.as_str()).or_insert(0) += 1;
    }
    m
}

pub fn compare_runs(old_run: &RunHistoryEntry, new_run: &RunHistoryEntry, old_lines: &[RunLogLine], new_lines: &[RunLogLine]) -> RunCompare {
    let old_norm: Vec<String> = old_lines.iter().map(|l| normalize_line(&l.text)).collect();
    let new_norm: Vec<String> = new_lines.iter().map(|l| normalize_line(&l.text)).collect();
    let (count_old, count_new) = (counts(&old_norm), counts(&new_norm));
    let (only_old, total_only_old) = side(&old_norm, old_lines, &count_new);
    let (only_new, total_only_new) = side(&new_norm, new_lines, &count_old);
    RunCompare {
        old_code: old_run.exit_code,
        new_code: new_run.exit_code,
        old_ms: duration_of(old_run),
        new_ms: duration_of(new_run),
        only_old,
        only_new,
        total_only_old,
        total_only_new,
    }
}

pub fn exit_tone(end: Option<f64>, exit_code: Option<i64>) -> &'static str {
    match (end, exit_code) {
        (Some(_), Some(0)) => "ok",
        (Some(_), Some(_)) => "error",
        _ => "unknown",
    }
}

pub fn default_compare(list: &[RunHistoryEntry]) -> Option<DefaultCompare> {
    let done: Vec<&RunHistoryEntry> = list.iter().filter(|e| e.end.is_some()).collect();
    if done.len() < 2 {
        return None;
    }
    let latest = done[0];
    let baseline = done.iter().find(|e| e.pinned && e.id != latest.id).copied().unwrap_or(done[1]);
    Some(DefaultCompare { baseline: baseline.id.clone(), latest: latest.id.clone() })
}
