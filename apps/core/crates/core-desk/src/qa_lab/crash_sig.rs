use crate::run::android::jsre::Js;

pub const BLOCK_MAX: usize = 400;
pub const TOP_FRAMES: usize = 3;
pub const LINE_MAX: usize = 2000;

#[derive(Clone, Debug, PartialEq)]
pub struct Row {
    pub level: Option<char>,
    pub tag: Option<String>,
    pub text: String,
    pub at: i64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Frame {
    pub symbol: String,
    pub file: String,
    pub line: i64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Crash {
    pub kind: &'static str,
    pub exception: String,
    pub message: String,
    pub package: Option<String>,
    pub frames: Vec<Frame>,
    pub lines: Vec<String>,
    pub at: i64,
    pub key: String,
}

static THREADTIME: Js = Js::new(r"^\s*(?:\d\d-\d\d\s+\d\d:\d\d:\d\d\.\d+|\d+\.\d+)\s+\d+\s+\d+\s+([VDIWEF])\s+(.+?)\s*: ?(.*)$", "");
static BRIEF: Js = Js::new(r"^([VDIWEF])\/([^\s(:]+)\s*(?:\(\s*\d+\))?:\s?(.*)$", "");
static JVM_FRAME: Js = Js::new(r"^\s*at\s+([\w$.<>-]+)\.([\w$<>-]+)\(([^:()]*)(?::(\d+))?\)", "");
static DART_PAREN: Js = Js::new(r"^#\d+\s+(.+?)\s+\(((?:package:|file:\/\/|dart:)[^\s)]+?)(?::(\d+))?(?::(\d+))?\)\s*$", "");
static DART_TERSE: Js = Js::new(r"^((?:package:|file:\/\/|dart:)\S+?)\s+(\d+)(?::(\d+))?\s+(.+)$", "");
static DART_UNHANDLED: Js = Js::new(r"\[ERROR:flutter\/[^\]]*\]\s*Unhandled Exception:\s*(.*)$", "");
static SPLIT: Js = Js::new(r"^([\w$.][\w$. ]{0,59}?):\s?(.*)$", "");
static PROCESS: Js = Js::new(r"^\s*Process:\s*([\w.]+)", "");
static REASON: Js = Js::new(r"^\s*Reason:\s*(.*)$", "");

fn g(m: &[Option<String>], i: usize) -> Option<&str> {
    m.get(i).and_then(|x| x.as_deref())
}

fn cut(s: &str, max: usize) -> String {
    s.chars().take(max).collect()
}

pub fn row_of(raw: &str, at: i64) -> Row {
    let raw = cut(raw.trim_end_matches(['\r', '\n']), LINE_MAX);
    if let Some(m) = THREADTIME.exec(&raw) {
        return Row { level: g(&m, 1).and_then(|s| s.chars().next()), tag: g(&m, 2).map(|t| t.trim().to_string()), text: g(&m, 3).unwrap_or("").to_string(), at };
    }
    if let Some(m) = BRIEF.exec(&raw) {
        return Row { level: g(&m, 1).and_then(|s| s.chars().next()), tag: g(&m, 2).map(str::to_string), text: g(&m, 3).unwrap_or("").to_string(), at };
    }
    Row { level: None, tag: None, text: raw, at }
}

fn jvm_frame(text: &str) -> Option<Frame> {
    let m = JVM_FRAME.exec(text)?;
    Some(Frame { symbol: format!("{}.{}", g(&m, 1)?, g(&m, 2)?), file: g(&m, 3).unwrap_or("").trim().to_string(), line: g(&m, 4).and_then(|n| n.parse().ok()).unwrap_or(0) })
}

fn dart_file(uri: &str) -> String {
    if let Some(rest) = uri.strip_prefix("package:") {
        if let Some((_, path)) = rest.split_once('/') {
            return path.to_string();
        }
    }
    if let Some(rest) = uri.strip_prefix("file://") {
        let p = rest.trim_start_matches('/');
        let win = p.len() > 1 && p.as_bytes()[1] == b':';
        return if win { p.to_string() } else { format!("/{p}") };
    }
    uri.to_string()
}

fn dart_frame(text: &str) -> Option<Frame> {
    let t = text.trim();
    if let Some(m) = DART_PAREN.exec(t) {
        return Some(Frame { symbol: g(&m, 1)?.to_string(), file: dart_file(g(&m, 2)?), line: g(&m, 3).and_then(|n| n.parse().ok()).unwrap_or(0) });
    }
    let m = DART_TERSE.exec(t)?;
    Some(Frame { symbol: g(&m, 4)?.trim().to_string(), file: dart_file(g(&m, 1)?), line: g(&m, 2).and_then(|n| n.parse().ok()).unwrap_or(0) })
}

fn split_exception(text: &str) -> (String, String) {
    let t = text.trim();
    match SPLIT.exec(t) {
        Some(m) => (g(&m, 1).unwrap_or("").to_string(), g(&m, 2).unwrap_or("").trim().to_string()),
        None => (t.to_string(), String::new()),
    }
}

pub fn key_of(kind: &str, exception: &str, frames: &[Frame]) -> String {
    let mut parts = vec![kind.to_string(), exception.to_string()];
    parts.extend(frames.iter().take(TOP_FRAMES).map(|f| format!("{}@{}:{}", f.symbol, f.file, f.line)));
    parts.join("|")
}

fn android(rows: &[Row], i: usize) -> (Crash, usize) {
    let tag = rows[i].tag.clone();
    let (mut lines, mut frames, mut head, mut package) = (Vec::new(), Vec::new(), None::<(String, String)>, None);
    let mut j = i;
    while j < rows.len() && j - i < BLOCK_MAX {
        let r = &rows[j];
        if j > i && (r.tag != tag || r.text.starts_with("FATAL EXCEPTION:")) {
            break;
        }
        lines.push(r.text.clone());
        if let Some(m) = PROCESS.exec(&r.text) {
            package = g(&m, 1).map(str::to_string);
        } else if j > i && !r.text.trim_start().starts_with("... ") {
            if let Some(f) = jvm_frame(&r.text) {
                frames.push(f);
            } else if head.is_none() && !r.text.trim().is_empty() && !r.text.trim_start().starts_with("Caused by:") {
                head = Some(split_exception(&r.text));
            }
        }
        j += 1;
    }
    let (exception, message) = head.unwrap_or_else(|| ("FATAL EXCEPTION".into(), String::new()));
    let key = key_of("android", &exception, &frames);
    (Crash { kind: "android", exception, message, package, frames, lines, at: rows[i].at, key }, j)
}

fn anr(rows: &[Row], i: usize) -> (Crash, usize) {
    let tag = rows[i].tag.clone();
    let first = rows[i].text.trim_start_matches("ANR in ").split_whitespace().next().unwrap_or("").to_string();
    let (mut lines, mut reason) = (vec![rows[i].text.clone()], String::new());
    let mut j = i + 1;
    while j < rows.len() && j - i < 40 && rows[j].tag == tag && !rows[j].text.starts_with("ANR in ") {
        lines.push(rows[j].text.clone());
        if reason.is_empty() {
            if let Some(m) = REASON.exec(&rows[j].text) {
                reason = g(&m, 1).unwrap_or("").trim().to_string();
            }
        }
        j += 1;
    }
    let exception = format!("ANR in {first}");
    let key = key_of("anr", &exception, &[]);
    let package = first.split(['/', ':']).next().filter(|p| !p.is_empty()).map(str::to_string);
    (Crash { kind: "anr", exception, message: reason, package, frames: Vec::new(), lines, at: rows[i].at, key }, j)
}

fn flutter_text(r: &Row) -> String {
    match r.tag.as_deref() {
        None | Some("flutter") => r.text.clone(),
        Some(t) => format!("{t}: {}", r.text),
    }
}

fn flutter(rows: &[Row], i: usize, rest: &str) -> (Crash, usize) {
    let (exception, message) = split_exception(rest);
    let (mut lines, mut frames) = (vec![flutter_text(&rows[i])], Vec::new());
    let mut j = i + 1;
    while j < rows.len() && j - i < BLOCK_MAX {
        let text = flutter_text(&rows[j]);
        match dart_frame(&text) {
            Some(f) => frames.push(f),
            None if text.trim() == "<asynchronous suspension>" || (frames.is_empty() && j - i <= 3) => {}
            None => break,
        }
        lines.push(text);
        j += 1;
    }
    let key = key_of("flutter", &exception, &frames);
    (Crash { kind: "flutter", exception, message, package: None, frames, lines, at: rows[i].at, key }, j)
}

pub fn crashes(rows: &[Row]) -> Vec<Crash> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < rows.len() {
        let r = &rows[i];
        let hit = if r.text.starts_with("FATAL EXCEPTION:") && matches!(r.tag.as_deref(), Some("AndroidRuntime") | None) {
            Some(android(rows, i))
        } else if r.text.strip_prefix("ANR in ").and_then(|s| s.chars().next()).is_some_and(|c| !c.is_whitespace()) {
            Some(anr(rows, i))
        } else {
            DART_UNHANDLED.exec(&flutter_text(r)).map(|m| flutter(rows, i, g(&m, 1).unwrap_or("")))
        };
        match hit {
            Some((c, end)) => {
                out.push(c);
                i = end.max(i + 1);
            }
            None => i += 1,
        }
    }
    out
}

pub fn head_line(c: &Crash) -> String {
    if c.message.is_empty() {
        c.exception.clone()
    } else {
        format!("{}: {}", c.exception, c.message)
    }
}

pub fn top_lines(c: &Crash, n: usize) -> Vec<String> {
    let mut out = vec![head_line(c)];
    out.extend(c.frames.iter().take(n.saturating_sub(1)).map(|f| format!("at {} ({}:{})", f.symbol, f.file, f.line)));
    if out.len() < n {
        let more: Vec<String> = c.lines.iter().skip(1).map(|l| l.trim().to_string()).filter(|l| !l.is_empty() && !out.contains(l)).take(n - out.len()).collect();
        out.extend(more);
    }
    out.truncate(n);
    out
}

pub fn group(list: &[Crash]) -> Vec<(Crash, usize, i64)> {
    let mut out: Vec<(Crash, usize, i64)> = Vec::new();
    for c in list {
        match out.iter_mut().find(|(g, _, _)| g.key == c.key) {
            Some(slot) => {
                slot.1 += 1;
                slot.0 = c.clone();
            }
            None => out.push((c.clone(), 1, c.at)),
        }
    }
    out.sort_by_key(|a| std::cmp::Reverse(a.0.at));
    out
}

pub fn wanted_level(r: &Row) -> bool {
    matches!(r.level, Some('E' | 'F') | None)
}

pub fn is_head(r: &Row) -> bool {
    r.text.starts_with("FATAL EXCEPTION:") || r.text.starts_with("ANR in ") || DART_UNHANDLED.test(&flutter_text(r))
}

pub fn split_carry(rows: &[Row]) -> usize {
    let from = rows.len().saturating_sub(80);
    rows[from..].iter().rposition(is_head).map(|i| from + i).unwrap_or(rows.len())
}
