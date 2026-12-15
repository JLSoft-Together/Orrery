use std::sync::OnceLock;

use crate::js::{collapse_space, cut_utf16, js_trim};
use crate::js_re::Re;

pub const COMMIT_SUBJECT_MAX: usize = 72;

fn leading() -> &'static Re {
    static R: OnceLock<Re> = OnceLock::new();
    R.get_or_init(|| Re::new(r"^(?:#{1,6}\s+|>\s*|[-*+]\s+|\d+[.)]\s+|\[[ xX]\]\s+)+", ""))
}

fn rule_line() -> &'static Re {
    static R: OnceLock<Re> = OnceLock::new();
    R.get_or_init(|| Re::new(r"^[-=_*]{3,}$", ""))
}

fn fence() -> &'static Re {
    static R: OnceLock<Re> = OnceLock::new();
    R.get_or_init(|| Re::new(r"^\s*(```|~~~)", ""))
}

fn strip_leading(line: &str) -> String {
    match leading().exec(line) {
        Some(m) => {
            let head = m.first().cloned().flatten().unwrap_or_default();
            line[head.len()..].to_string()
        }
        None => line.to_string(),
    }
}

fn strip_links(s: &str) -> String {
    let chars: Vec<char> = s.chars().collect();
    let mut out = String::with_capacity(s.len());
    let mut i = 0;
    while i < chars.len() {
        if chars[i] == '[' {
            if let Some(close) = chars[i + 1..].iter().position(|c| *c == ']').map(|p| p + i + 1) {
                if close > i + 1 && chars.get(close + 1) == Some(&'(') {
                    if let Some(end) = chars[close + 2..].iter().position(|c| *c == ')').map(|p| p + close + 2) {
                        out.extend(&chars[i + 1..close]);
                        i = end + 1;
                        continue;
                    }
                }
            }
        }
        out.push(chars[i]);
        i += 1;
    }
    out
}

fn clean(line: &str) -> String {
    let s = strip_leading(line);
    let s = strip_links(&s);
    let s: String = s.chars().filter(|c| !matches!(c, '*' | '_' | '`')).collect();
    js_trim(&collapse_space(&s)).to_string()
}

fn trim_tail(s: &str) -> &str {
    s.trim_end_matches(|c: char| matches!(c, '.' | ':' | ';' | ',') || crate::js::js_space(c))
}

fn cut(line: &str) -> String {
    if line.encode_utf16().count() <= COMMIT_SUBJECT_MAX {
        return line.to_string();
    }
    let head = cut_utf16(line, COMMIT_SUBJECT_MAX);
    let space = head.rfind(' ').map(|i| head[..i].encode_utf16().count());
    let out = match space {
        Some(n) if n >= COMMIT_SUBJECT_MAX / 2 => cut_utf16(head, n),
        _ => head,
    };
    trim_tail(out).to_string()
}

pub fn suggest_commit_message(reply: Option<&str>) -> String {
    let Some(reply) = reply.filter(|r| !r.is_empty()) else { return String::new() };
    let mut in_fence = false;
    for raw in reply.split('\n') {
        let raw = raw.strip_suffix('\r').unwrap_or(raw);
        if fence().is_match(raw) {
            in_fence = !in_fence;
            continue;
        }
        if in_fence {
            continue;
        }
        let line = clean(raw);
        if line.is_empty() || rule_line().is_match(&line) {
            continue;
        }
        return cut(trim_tail(&line));
    }
    String::new()
}
