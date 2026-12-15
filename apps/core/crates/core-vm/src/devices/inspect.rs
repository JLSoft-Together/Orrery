use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::js::{collapse_space, cut_utf16, js_num, js_trim};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DevUiNode {
    pub parent: f64,
    pub depth: f64,
    pub cls: String,
    #[serde(rename = "resId")]
    pub res_id: String,
    pub text: String,
    pub desc: String,
    pub pkg: String,
    pub bounds: [f64; 4],
    pub clickable: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub focusable: Option<bool>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SearchQuery {
    pub q: String,
    pub regex: bool,
    pub case_sensitive: bool,
    pub word: bool,
}

fn is_word(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}

fn is_secret_char(c: char, extra: &[char]) -> bool {
    c.is_ascii_alphanumeric() || extra.contains(&c)
}

fn run_len(t: &[char], from: usize, ok: impl Fn(char) -> bool) -> usize {
    t[from..].iter().take_while(|c| ok(**c)).count()
}

fn secret_len(t: &[char], i: usize) -> Option<usize> {
    let rest = &t[i..];
    let starts = |p: &str| rest.len() >= p.chars().count() && p.chars().zip(rest).all(|(a, b)| a == *b);
    let with_run = |prefix: usize, min: usize, extra: &[char], upper_only: bool| {
        let n = run_len(t, i + prefix, |c| if upper_only { c.is_ascii_digit() || c.is_ascii_uppercase() } else { is_secret_char(c, extra) });
        (n >= min).then_some(prefix + n)
    };
    if starts("sk-") {
        if let Some(l) = with_run(3, 8, &['_', '-'], false) {
            return Some(l);
        }
    }
    if starts("gh") && rest.get(2).is_some_and(|c| "pousr".contains(*c)) && rest.get(3) == Some(&'_') {
        if let Some(l) = with_run(4, 16, &[], false) {
            return Some(l);
        }
    }
    if starts("github_pat_") {
        if let Some(l) = with_run(11, 16, &['_'], false) {
            return Some(l);
        }
    }
    if starts("xox") && rest.get(3).is_some_and(|c| "abprs".contains(*c)) && rest.get(4) == Some(&'-') {
        if let Some(l) = with_run(5, 8, &['-'], false) {
            return Some(l);
        }
    }
    if starts("AKIA") {
        if let Some(l) = with_run(4, 12, &[], true) {
            return Some(l);
        }
    }
    if starts("eyJ") {
        let mut at = 3;
        for seg in 0..3 {
            let n = run_len(t, i + at, |c| is_secret_char(c, &['_', '-']));
            if n < 8 {
                return None;
            }
            at += n;
            if seg < 2 {
                if t.get(i + at) != Some(&'.') {
                    return None;
                }
                at += 1;
            }
        }
        return Some(at);
    }
    None
}

fn mask_secrets(t: &[char]) -> Vec<char> {
    let mut out = Vec::with_capacity(t.len());
    let mut i = 0;
    while i < t.len() {
        let boundary = i == 0 || !is_word(t[i - 1]);
        if boundary && is_word(t[i]) {
            if let Some(n) = secret_len(t, i) {
                out.extend("[redacted]".chars());
                i += n;
                continue;
            }
        }
        out.push(t[i]);
        i += 1;
    }
    out
}

const PARAMS: [&str; 13] = ["token", "access_token", "id_token", "key", "api_key", "apikey", "secret", "password", "passwd", "auth", "sig", "signature", "code"];

fn mask_params(t: &[char]) -> Vec<char> {
    let mut out = Vec::with_capacity(t.len());
    let mut i = 0;
    while i < t.len() {
        if t[i] == '?' || t[i] == '&' {
            let name_end = t[i + 1..].iter().position(|c| *c == '=').map(|p| i + 1 + p);
            if let Some(eq) = name_end {
                let name: String = t[i + 1..eq].iter().collect::<String>().to_ascii_lowercase();
                if PARAMS.contains(&name.as_str()) {
                    let v = eq + 1;
                    let n = t[v..].iter().take_while(|c| !matches!(**c, '&' | '#' | '"' | '\'') && !crate::js::js_space(**c)).count();
                    if n > 0 {
                        out.extend(t[i..=eq].iter());
                        out.extend("[redacted]".chars());
                        i = v + n;
                        continue;
                    }
                }
            }
        }
        out.push(t[i]);
        i += 1;
    }
    out
}

fn mask_opaque(t: &[char]) -> Vec<char> {
    let ok = |c: char| c.is_ascii_alphanumeric() || c == '_' || c == '-';
    let mut out = Vec::with_capacity(t.len());
    let mut i = 0;
    while i < t.len() {
        if ok(t[i]) {
            let run = run_len(t, i, ok);
            let start_edge = i == 0 || is_word(t[i - 1]) != is_word(t[i]);
            if start_edge && run >= 40 {
                let found = (40..=run).rev().find(|len| {
                    let e = i + len;
                    is_word(t[e - 1]) != t.get(e).is_some_and(|c| is_word(*c))
                });
                if let Some(len) = found {
                    out.extend("[redacted]".chars());
                    i += len;
                    continue;
                }
            }
        }
        out.push(t[i]);
        i += 1;
    }
    out
}

fn strip_ansi(t: &[char]) -> Vec<char> {
    let mut out = Vec::with_capacity(t.len());
    let mut i = 0;
    while i < t.len() {
        if t[i] == '\u{1b}' && t.get(i + 1) == Some(&'[') {
            let mut j = i + 2;
            while t.get(j).is_some_and(|c| ('0'..='?').contains(c)) {
                j += 1;
            }
            while t.get(j).is_some_and(|c| (' '..='/').contains(c)) {
                j += 1;
            }
            if t.get(j).is_some_and(|c| ('@'..='~').contains(c)) {
                i = j + 1;
                continue;
            }
        }
        out.push(t[i]);
        i += 1;
    }
    out
}

pub fn truncate(s: &str, max: usize) -> String {
    if s.encode_utf16().count() > max {
        format!("{}\u{2026}", cut_utf16(s, max.saturating_sub(1)))
    } else {
        s.to_string()
    }
}

pub fn sanitize(text: &str, max: usize) -> String {
    let chars: Vec<char> = text.chars().collect();
    let chars = strip_ansi(&chars);
    let spaced: String = chars.iter().map(|c| if matches!(*c, '\0'..='\u{8}' | '\u{b}'..='\u{1f}' | '\u{7f}') { ' ' } else { *c }).collect();
    let collapsed = collapse_space(&spaced);
    let trimmed: Vec<char> = js_trim(&collapsed).chars().collect();
    let masked = mask_opaque(&mask_params(&mask_secrets(&trimmed)));
    truncate(&masked.into_iter().collect::<String>(), max)
}

fn area(n: &DevUiNode) -> f64 {
    (n.bounds[2] - n.bounds[0]).max(0.0) * (n.bounds[3] - n.bounds[1]).max(0.0)
}

pub fn has_area(n: &DevUiNode) -> bool {
    area(n) > 0.0
}

fn contains(n: &DevUiNode, x: f64, y: f64) -> bool {
    x >= n.bounds[0] && x < n.bounds[2] && y >= n.bounds[1] && y < n.bounds[3]
}

pub fn node_at(nodes: &[DevUiNode], x: f64, y: f64) -> i64 {
    let mut best: Option<usize> = None;
    for (i, n) in nodes.iter().enumerate() {
        if !has_area(n) || !contains(n, x, y) {
            continue;
        }
        let better = match best {
            None => true,
            Some(b) => area(n) < area(&nodes[b]) || (area(n) == area(&nodes[b]) && n.depth >= nodes[b].depth),
        };
        if better {
            best = Some(i);
        }
    }
    best.map_or(-1, |b| b as i64)
}

pub fn id_name(res_id: &str) -> String {
    let word = |s: &str| !s.is_empty() && s.chars().all(|c| is_word(c) || c == '.');
    if let Some((pkg, rest)) = res_id.split_once(':') {
        if let Some(name) = rest.strip_prefix("id/") {
            if word(pkg) && word(name) {
                return if pkg == "android" { format!("android:id/{name}") } else { name.to_string() };
            }
        }
    }
    res_id.to_string()
}

pub fn short_class(cls: &str) -> &str {
    cls.rsplit_once('.').map_or(cls, |(_, s)| s)
}

pub fn bounds_text(b: &[f64; 4]) -> String {
    format!("[{},{}][{},{}]", js_num(b[0]), js_num(b[1]), js_num(b[2]), js_num(b[3]))
}

pub fn node_search(n: &DevUiNode) -> Option<SearchQuery> {
    let id = if n.res_id.is_empty() { String::new() } else { strip_android_prefix(&id_name(&n.res_id)) };
    let raw = if !id.is_empty() {
        id
    } else if !n.text.is_empty() {
        n.text.clone()
    } else {
        n.desc.clone()
    };
    let q = js_trim(&raw).to_string();
    if q.is_empty() || q.contains('\n') || q.encode_utf16().count() > 200 {
        return None;
    }
    let word = q.chars().all(is_word);
    Some(SearchQuery { q, regex: false, case_sensitive: true, word })
}

fn strip_android_prefix(name: &str) -> String {
    name.strip_prefix("android:id/").unwrap_or(name).to_string()
}

fn strip_android_id(name: &str) -> String {
    match name.strip_prefix("android:id/") {
        Some(rest) => format!("android:{rest}"),
        None => name.to_string(),
    }
}

pub fn node_prompt(n: &DevUiNode, device: &str) -> String {
    let cls = if n.cls.is_empty() { "node" } else { n.cls.as_str() };
    let mut out = vec![format!("View on {}: {cls}", sanitize(device, 80))];
    if !n.res_id.is_empty() {
        out.push(format!("id: @id/{} ({})", strip_android_id(&id_name(&n.res_id)), sanitize(&n.res_id, 200)));
    }
    let text = sanitize(&n.text, 200);
    if !text.is_empty() {
        out.push(format!("text: \"{text}\""));
    }
    let desc = sanitize(&n.desc, 200);
    if !desc.is_empty() {
        out.push(format!("content-desc: \"{desc}\""));
    }
    out.push(format!("bounds: {}", bounds_text(&n.bounds)));
    out.join("\n")
}

pub fn path_to(nodes: &[DevUiNode], i: i64) -> Vec<i64> {
    let mut out: Vec<i64> = Vec::new();
    let mut at = i;
    while at >= 0 && out.len() < 64 {
        out.insert(0, at);
        at = nodes.get(at as usize).map_or(-1, |n| n.parent as i64);
    }
    out
}
