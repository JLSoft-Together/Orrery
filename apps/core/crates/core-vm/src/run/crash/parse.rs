use std::sync::OnceLock;

use super::{CrashBlock, CrashCause, CrashFrame, LogLine};
use crate::js::js_trim;
use crate::js_re::Re;

pub const BEFORE_LINES: usize = 5;
const BLOCK_MAX: usize = 400;

macro_rules! re {
    ($name:ident, $src:expr, $flags:expr) => {
        fn $name() -> &'static Re {
            static R: OnceLock<Re> = OnceLock::new();
            R.get_or_init(|| Re::new($src, $flags))
        }
    };
}

re!(threadtime, r"^\d\d-\d\d\s+\d\d:\d\d:\d\d\.\d+\s+\d+\s+\d+\s+[VDIWEF]\s+(.+?)\s*: ?(.*)$", "");
re!(brief, r"^[VDIWEF]/([^\s(:]+)\s*(?:\(\s*\d+\))?:\s?(.*)$", "");
re!(jvm_frame_re, r"^\s*at\s+([\w$.<>-]+)\.([\w$<>-]+)\(([^:()]*)(?::(\d+))?\)", "");
re!(dart_paren, r"^#\d+\s+(.+?)\s+\(((?:package:|file://|dart:)[^\s)]+?)(?::(\d+))?(?::(\d+))?\)\s*$", "");
re!(dart_terse, r"^((?:package:|file://|dart:)\S+?)\s+(\d+)(?::(\d+))?\s+(.+)$", "");
re!(flutter_open, r"^══╡ EXCEPTION CAUGHT BY (.+?) ╞", "");
re!(flutter_close, r"^═{20,}\s*$", "");
re!(dart_unhandled, r"\[ERROR:flutter/[^\]]*\]\s*Unhandled Exception:\s*(.*)$", "");
re!(split_exc, r"^([\w$.][\w$. ]{0,59}?):\s?(.*)$", "");
re!(package_uri, r"^package:([^/]+)/(.+)$", "");
re!(thrown, r"^The following (.+?) (?:was thrown|object was thrown)", "");
re!(caused_by, r"^\s*Caused by:\s*(.*)$", "");
re!(reason, r"^\s*Reason:\s*(.*)$", "");
re!(fatal, r"^FATAL EXCEPTION:", "");
re!(process, r"^\s*Process: ", "");
re!(more, r"^\s*\.\.\. \d+ more", "");
re!(anr, r"^ANR in \S", "");
re!(anr_any, r"^ANR in ", "");
re!(suspension, r"^<asynchronous suspension>$", "");

struct Row {
    tag: Option<String>,
    text: String,
    at: i64,
}

fn cap(c: &[Option<String>], i: usize) -> String {
    c.get(i).cloned().flatten().unwrap_or_default()
}

fn num(c: &[Option<String>], i: usize) -> Option<i64> {
    c.get(i).cloned().flatten().and_then(|s| s.parse().ok())
}

fn row_of(l: &LogLine) -> Row {
    if let Some(tag) = l.tag.as_ref().filter(|t| !t.is_empty()) {
        return Row { tag: Some(tag.clone()), text: l.text.clone(), at: l.at };
    }
    if let Some(c) = threadtime().exec(&l.text) {
        return Row { tag: Some(js_trim(&cap(&c, 1)).to_string()), text: cap(&c, 2), at: l.at };
    }
    if let Some(c) = brief().exec(&l.text) {
        return Row { tag: Some(cap(&c, 1)), text: cap(&c, 2), at: l.at };
    }
    Row { tag: None, text: l.text.clone(), at: l.at }
}

fn jvm_frame(text: &str) -> Option<CrashFrame> {
    let m = jvm_frame_re().exec(text)?;
    let cls = cap(&m, 1);
    let parts: Vec<&str> = cls.split('.').collect();
    let pkg: Vec<&str> = parts.iter().copied().take_while(|p| !p.chars().next().is_some_and(|c| c.is_ascii_uppercase() || c == '$' || c == '_')).collect();
    Some(CrashFrame {
        raw: js_trim(text).to_string(),
        lang: "jvm".into(),
        symbol: format!("{cls}.{}", cap(&m, 2)),
        file: js_trim(&cap(&m, 3)).to_string(),
        line: num(&m, 4).unwrap_or(0),
        col: None,
        pkg_path: (pkg.len() < parts.len()).then(|| pkg.join("/")),
        dart_package: None,
    })
}

fn percent_decode(s: &str) -> String {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        let hex = |x: u8| (x as char).to_digit(16);
        if b[i] == b'%' && i + 2 < b.len() && hex(b[i + 1]).is_some() && hex(b[i + 2]).is_some() {
            out.push((hex(b[i + 1]).unwrap_or(0) * 16 + hex(b[i + 2]).unwrap_or(0)) as u8);
            i += 3;
        } else {
            out.push(b[i]);
            i += 1;
        }
    }
    String::from_utf8(out).unwrap_or_else(|_| s.to_string())
}

fn dart_location(uri: &str) -> (String, Option<String>) {
    if let Some(m) = package_uri().exec(uri) {
        return (cap(&m, 2), Some(cap(&m, 1)));
    }
    if let Some(rest) = uri.strip_prefix("file://") {
        let rest = rest.strip_prefix('/').unwrap_or(rest);
        let p = percent_decode(rest);
        let drive = p.as_bytes().first().is_some_and(u8::is_ascii_alphabetic) && p.as_bytes().get(1) == Some(&b':');
        let file = if drive { p } else { format!("/{}", p.trim_start_matches('/')) };
        return (file, None);
    }
    (uri.to_string(), Some("dart".into()))
}

fn dart_frame(text: &str) -> Option<CrashFrame> {
    let t = js_trim(text);
    if let Some(m) = dart_paren().exec(t) {
        let (file, dart_package) = dart_location(&cap(&m, 2));
        return Some(CrashFrame { raw: t.to_string(), lang: "dart".into(), symbol: cap(&m, 1), file, line: num(&m, 3).unwrap_or(0), col: num(&m, 4), pkg_path: None, dart_package });
    }
    let m = dart_terse().exec(t)?;
    let (file, dart_package) = dart_location(&cap(&m, 1));
    Some(CrashFrame { raw: t.to_string(), lang: "dart".into(), symbol: js_trim(&cap(&m, 4)).to_string(), file, line: num(&m, 2).unwrap_or(0), col: num(&m, 3), pkg_path: None, dart_package })
}

fn split_exception(text: &str) -> CrashCause {
    let t = js_trim(text);
    match split_exc().exec(t) {
        Some(m) => CrashCause { exception: cap(&m, 1), message: js_trim(&cap(&m, 2)).to_string() },
        None => CrashCause { exception: t.to_string(), message: String::new() },
    }
}

fn key_of(kind: &str, exception: &str, frames: &[CrashFrame]) -> String {
    let mut parts = vec![kind.to_string(), exception.to_string()];
    parts.extend(frames.iter().take(3).map(|f| format!("{}@{}:{}", f.symbol, f.file, f.line)));
    parts.join("|")
}

fn before_of(rows: &[Row], start: usize) -> Vec<String> {
    rows[start.saturating_sub(BEFORE_LINES)..start].iter().map(|r| r.tag.as_ref().map_or_else(|| r.text.clone(), |t| format!("{t}: {}", r.text))).collect()
}

type Hit = (CrashBlock, usize);

fn android_block(rows: &[Row], i: usize) -> Hit {
    let tag = &rows[i].tag;
    let mut lines = Vec::new();
    let mut frames = Vec::new();
    let mut causes = Vec::new();
    let mut head: Option<CrashCause> = None;
    let mut j = i;
    while j < rows.len() && j - i < BLOCK_MAX {
        let r = &rows[j];
        if j > i && (&r.tag != tag || fatal().is_match(&r.text)) {
            break;
        }
        lines.push(r.text.clone());
        j += 1;
        if j - 1 == i || process().is_match(&r.text) || more().is_match(&r.text) {
            continue;
        }
        if let Some(f) = jvm_frame(&r.text) {
            frames.push(f);
        } else if let Some(c) = caused_by().exec(&r.text) {
            causes.push(split_exception(&cap(&c, 1)));
        } else if head.is_none() && !js_trim(&r.text).is_empty() {
            head = Some(split_exception(&r.text));
        }
    }
    let exception = head.as_ref().map_or_else(|| "FATAL EXCEPTION".to_string(), |h| h.exception.clone());
    let message = head.map(|h| h.message).unwrap_or_default();
    let key = key_of("android", &exception, &frames);
    (CrashBlock { kind: "android".into(), at: rows[i].at, exception, message, causes, frames, lines, before: before_of(rows, i), key }, j)
}

fn anr_block(rows: &[Row], i: usize) -> Hit {
    let tag = &rows[i].tag;
    let mut lines = vec![rows[i].text.clone()];
    let mut why = String::new();
    let mut j = i + 1;
    while j < rows.len() && j - i < 40 && &rows[j].tag == tag && !anr_any().is_match(&rows[j].text) {
        lines.push(rows[j].text.clone());
        if let Some(m) = reason().exec(&rows[j].text) {
            if why.is_empty() {
                why = js_trim(&cap(&m, 1)).to_string();
            }
        }
        j += 1;
    }
    let rest = rows[i].text.strip_prefix("ANR in").unwrap_or(&rows[i].text).trim_start_matches(crate::js::js_space);
    let first = rest.split(crate::js::js_space).next().unwrap_or("");
    let exception = format!("ANR in {first}");
    let key = key_of("anr", &exception, &[]);
    (CrashBlock { kind: "anr".into(), at: rows[i].at, exception, message: why, causes: Vec::new(), frames: Vec::new(), lines, before: before_of(rows, i), key }, j)
}

fn flutter_text(r: &Row) -> String {
    match r.tag.as_deref() {
        None | Some("flutter") => r.text.clone(),
        Some(t) => format!("{t}: {}", r.text),
    }
}

fn flutter_caught(rows: &[Row], i: usize, library: &str) -> Hit {
    let mut lines = vec![flutter_text(&rows[i])];
    let mut frames = Vec::new();
    let mut exception = String::new();
    let mut message = String::new();
    let mut j = i + 1;
    while j < rows.len() && j - i < BLOCK_MAX {
        let text = flutter_text(&rows[j]);
        if flutter_open().is_match(&text) {
            break;
        }
        lines.push(text.clone());
        if flutter_close().is_match(&text) {
            j += 1;
            break;
        }
        j += 1;
        if let Some(f) = dart_frame(&text) {
            frames.push(f);
            continue;
        }
        let th = thrown().exec(&text);
        if let (Some(m), true) = (&th, exception.is_empty()) {
            let e = cap(m, 1);
            exception = if e == "assertion" { "Assertion".into() } else { e };
        } else if !exception.is_empty() && message.is_empty() && !js_trim(&text).is_empty() {
            message = js_trim(&text).to_string();
        }
    }
    if exception.is_empty() {
        exception = format!("Exception caught by {}", library.to_lowercase());
    }
    let key = key_of("flutter", &exception, &frames);
    (CrashBlock { kind: "flutter".into(), at: rows[i].at, exception, message, causes: Vec::new(), frames, lines, before: before_of(rows, i), key }, j)
}

fn flutter_unhandled(rows: &[Row], i: usize, rest: &str) -> Hit {
    let mut lines = vec![flutter_text(&rows[i])];
    let mut frames = Vec::new();
    let head = split_exception(rest);
    let mut j = i + 1;
    while j < rows.len() && j - i < BLOCK_MAX {
        let text = flutter_text(&rows[j]);
        if let Some(f) = dart_frame(&text) {
            frames.push(f);
        } else if !suspension().is_match(js_trim(&text)) && !(frames.is_empty() && j - i <= 3) {
            break;
        }
        lines.push(text);
        j += 1;
    }
    let key = key_of("flutter", &head.exception, &frames);
    (CrashBlock { kind: "flutter".into(), at: rows[i].at, exception: head.exception, message: head.message, causes: Vec::new(), frames, lines, before: before_of(rows, i), key }, j)
}

pub fn crash_blocks(lines: &[LogLine]) -> Vec<CrashBlock> {
    let rows: Vec<Row> = lines.iter().map(row_of).collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i < rows.len() {
        let r = &rows[i];
        let hit = if fatal().is_match(&r.text) && (r.tag.as_deref() == Some("AndroidRuntime") || r.tag.is_none()) {
            Some(android_block(&rows, i))
        } else if anr().is_match(&r.text) {
            Some(anr_block(&rows, i))
        } else {
            let text = flutter_text(r);
            if let Some(o) = flutter_open().exec(&text) {
                Some(flutter_caught(&rows, i, &cap(&o, 1)))
            } else {
                dart_unhandled().exec(&text).map(|u| flutter_unhandled(&rows, i, &cap(&u, 1)))
            }
        };
        match hit {
            Some((block, end)) => {
                out.push(block);
                i = end.max(i + 1);
            }
            None => i += 1,
        }
    }
    out
}
