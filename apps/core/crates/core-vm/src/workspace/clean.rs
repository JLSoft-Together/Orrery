use serde_json::Value;

use crate::entities::dir_key;
use crate::js::{collapse_space, cut_utf16, js_space, js_trim};

pub const PRESETS: [&str; 4] = ["claude", "codex", "deepseek", "shell"];
pub const TAB_NAME_MAX: usize = 60;
pub const JOB_MAX: usize = 60;
pub const ACCOUNT_MAX: usize = 64;
pub const COMMAND_MAX: usize = 300;
pub const OPENED_BY_MAX: usize = 64;
pub const PANE_OPEN_PROMPT_MAX: usize = 8000;
pub const PANE_LIVE_MAX: usize = 16;
const FORK_NAME_MAX: usize = 40;
const FORK_SUFFIX: &str = " (fork)";

pub fn is_preset(v: &str) -> bool {
    PRESETS.contains(&v)
}

pub fn is_agent_session_id(v: &str) -> bool {
    let b = v.as_bytes();
    b.len() == 36 && b.iter().enumerate().all(|(i, c)| if matches!(i, 8 | 13 | 18 | 23) { *c == b'-' } else { c.is_ascii_hexdigit() })
}

pub fn agent_id(v: Option<&str>) -> Option<String> {
    v.filter(|s| is_agent_session_id(s)).map(str::to_string)
}

pub fn is_abs(p: &str) -> bool {
    let b = p.as_bytes();
    (b.len() >= 3 && b[0].is_ascii_alphabetic() && b[1] == b':' && (b[2] == b'\\' || b[2] == b'/')) || p.starts_with('/') || p.starts_with("\\\\")
}

pub fn is_web(u: &str) -> bool {
    let l = u.get(..8).unwrap_or(u).to_ascii_lowercase();
    l.starts_with("http://") || l.starts_with("https://")
}

pub fn within(dir: &str, root: &str) -> bool {
    let d = dir_key(dir);
    let r = dir_key(root);
    d == r || d.starts_with(&format!("{r}\\"))
}

pub fn related(a: &str, b: &str) -> bool {
    within(a, b) || within(b, a)
}

pub fn same_project(a: &str, b: &str) -> bool {
    if a.is_empty() || b.is_empty() {
        a == b
    } else {
        dir_key(a) == dir_key(b)
    }
}

pub fn same_dir(a: Option<&str>, b: Option<&str>) -> bool {
    matches!((a, b), (Some(x), Some(y)) if !x.is_empty() && !y.is_empty() && dir_key(x) == dir_key(y))
}

pub fn fits_group(group: &str, dir: Option<&str>) -> bool {
    let dir = dir.filter(|d| !d.is_empty());
    if group.is_empty() {
        dir.is_none()
    } else {
        dir.is_some_and(|d| within(d, group))
    }
}

pub fn truthy(v: Option<&Value>) -> bool {
    match v {
        None | Some(Value::Null) => false,
        Some(Value::Bool(b)) => *b,
        Some(Value::Number(n)) => n.as_f64().is_some_and(|x| x != 0.0 && !x.is_nan()),
        Some(Value::String(s)) => !s.is_empty(),
        Some(_) => true,
    }
}

pub fn js_string(v: Option<&Value>) -> String {
    match v {
        None => "undefined".into(),
        Some(Value::Null) => "null".into(),
        Some(Value::String(s)) => s.clone(),
        Some(Value::Bool(b)) => b.to_string(),
        Some(Value::Number(n)) => n.as_i64().map(|i| i.to_string()).unwrap_or_else(|| n.to_string()),
        Some(Value::Array(a)) => a.iter().map(|x| if x.is_null() { String::new() } else { js_string(Some(x)) }).collect::<Vec<_>>().join(","),
        Some(Value::Object(_)) => "[object Object]".into(),
    }
}

pub fn clean_tab_name(v: Option<&Value>) -> Option<String> {
    v.and_then(Value::as_str).and_then(clean_tab_name_str)
}

pub fn clean_tab_name_str(s: &str) -> Option<String> {
    let flat: String = s.chars().map(|c| if (c as u32) < 0x20 || c as u32 == 0x7f { ' ' } else { c }).collect();
    Some(cut_utf16(js_trim(&flat), TAB_NAME_MAX).to_string()).filter(|n| !n.is_empty())
}

pub fn sanitize_account(v: Option<&Value>) -> Option<String> {
    v.and_then(Value::as_str).filter(|s| !s.is_empty() && s.encode_utf16().count() <= ACCOUNT_MAX).map(str::to_string)
}

pub fn clean_pane_prompt(v: &str) -> Option<String> {
    let text = v.replace("\r\n", "\n").replace('\r', "\n");
    let kept: String = text.chars().filter(|c| !matches!(*c as u32, 0..=8 | 0x0b..=0x1f | 0x7f..=0x9f)).collect();
    let t = js_trim(&kept);
    (!t.is_empty()).then(|| cut_utf16(t, PANE_OPEN_PROMPT_MAX).to_string())
}

fn word(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_' || c == '.' || c == '-'
}

fn seg(s: &str) -> Option<(&str, &str)> {
    let end = s.find(|c: char| !word(c)).unwrap_or(s.len());
    (end > 0).then(|| (&s[..end], &s[end..]))
}

fn digits(s: &str) -> Option<(&str, &str)> {
    let end = s.find(|c: char| !c.is_ascii_digit()).unwrap_or(s.len());
    (end > 0).then(|| (&s[..end], &s[end..]))
}

fn strip_ci<'a>(s: &'a str, prefix: &str) -> Option<&'a str> {
    s.get(..prefix.len()).filter(|h| h.eq_ignore_ascii_case(prefix)).map(|_| &s[prefix.len()..])
}

fn github_link(text: &str) -> Option<String> {
    let rest = strip_ci(text, "https://").or_else(|| strip_ci(text, "http://"))?;
    let rest = strip_ci(rest, "www.").unwrap_or(rest);
    let rest = strip_ci(rest, "github.com/")?;
    let (owner, rest) = seg(rest)?;
    let rest = rest.strip_prefix('/')?;
    let (repo, rest) = seg(rest)?;
    let rest = rest.strip_prefix('/')?;
    let rest = strip_ci(rest, "pull/").or_else(|| strip_ci(rest, "issues/"))?;
    let (num, rest) = digits(rest)?;
    (rest.is_empty() || rest.starts_with(['/', '?', '#'])).then(|| format!("{owner}/{repo}#{num}"))
}

fn short_ref(text: &str) -> Option<String> {
    let i = text.find('#')?;
    let (head, tail) = (&text[..i], &text[i + 1..]);
    let (num, rest) = digits(tail)?;
    if !rest.is_empty() {
        return None;
    }
    if !head.is_empty() {
        let (_, r) = seg(head)?;
        let r = r.strip_prefix('/')?;
        let (_, r) = seg(r)?;
        if !r.is_empty() {
            return None;
        }
    }
    Some(format!("{head}#{num}"))
}

pub fn parse_job(raw: Option<&Value>) -> Option<String> {
    let s = raw?.as_str()?;
    let text = js_trim(&collapse_space(s)).to_string();
    if text.is_empty() {
        return None;
    }
    if let Some(l) = github_link(&text) {
        return Some(l);
    }
    if let Some(s) = short_ref(&text) {
        return Some(s);
    }
    if text.encode_utf16().count() > JOB_MAX {
        return Some(cut_utf16(&text, JOB_MAX).trim_end_matches(js_space).to_string());
    }
    Some(text)
}

pub fn can_fork(preset: &str, id: Option<&str>) -> bool {
    (preset == "claude" || preset == "codex") && id.is_some_and(is_agent_session_id)
}

pub fn fork_name(title: Option<&str>) -> Option<String> {
    let keep = |c: char| c.is_alphabetic() || c.is_numeric() || matches!(c, ' ' | '.' | '_' | '-');
    let mut swapped = String::new();
    let mut gap = false;
    for c in title.unwrap_or("").chars() {
        if keep(c) {
            swapped.push(c);
            gap = false;
        } else if !gap {
            swapped.push(' ');
            gap = true;
        }
    }
    let spaced = collapse_space(&swapped);
    let lead = spaced.trim_start_matches(|c: char| !(c.is_alphabetic() || c.is_numeric()));
    let cut = cut_utf16(js_trim(lead), FORK_NAME_MAX - FORK_SUFFIX.len());
    let base = js_trim(cut);
    (!base.is_empty()).then(|| format!("{base}{FORK_SUFFIX}"))
}

pub fn dir_of_path(p: &str) -> String {
    match p.rfind(['/', '\\']) {
        Some(i) if i > 0 => p[..i].to_string(),
        _ => p.to_string(),
    }
}

pub fn cut(s: &str, max: usize) -> String {
    cut_utf16(s, max).to_string()
}
