use serde::{Deserialize, Serialize};

use super::redact::redact_line;
use super::{CrashFrame, CrashGroup};
use crate::js::cut_utf16;

pub const PROMPT_MAX: usize = 4096;
pub const PROMPT_FRAMES: usize = 15;
const OTHER_FRAMES: usize = 5;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct OwnFrame {
    pub frame: CrashFrame,
    pub path: String,
}

fn kind_label(kind: &str) -> &'static str {
    match kind {
        "android" => "Android FATAL EXCEPTION",
        "anr" => "Android ANR",
        _ => "Flutter exception",
    }
}

pub fn crash_clock(at: i64, offset_min: i32) -> String {
    let secs = (at + i64::from(offset_min) * 60_000).div_euclid(1000).rem_euclid(86_400);
    format!("{:02}:{:02}:{:02}", secs / 3600, secs / 60 % 60, secs % 60)
}

pub fn crash_prompt(group: &CrashGroup, own: &[OwnFrame], mention: &dyn Fn(&str) -> String, offset_min: i32) -> String {
    let b = &group.block;
    let times = if group.count > 1 { format!(" ×{}", group.count) } else { String::new() };
    let mut out = vec![format!("App crash ({}) at {}{times}:", kind_label(&b.kind), crash_clock(b.at, offset_min))];
    let head = if b.message.is_empty() { b.exception.clone() } else { format!("{}: {}", b.exception, b.message) };
    out.push(redact_line(&head, 400));
    for c in b.causes.iter().take(4) {
        let t = if c.message.is_empty() { c.exception.clone() } else { format!("{}: {}", c.exception, c.message) };
        out.push(redact_line(&format!("Caused by: {t}"), 300));
    }
    if !own.is_empty() {
        out.push("Project frames:".into());
        for o in own.iter().take(PROMPT_FRAMES) {
            let col = o.frame.col.filter(|c| *c != 0).map_or_else(String::new, |c| format!(":{c}"));
            out.push(format!("- {} {}:{}{col}", redact_line(&o.frame.symbol, 160), mention(&o.path), o.frame.line));
        }
    } else if !b.frames.is_empty() {
        out.push("Top frames:".into());
        for f in b.frames.iter().take(OTHER_FRAMES) {
            out.push(format!("- {}", redact_line(&f.raw, 200)));
        }
    }
    let before: Vec<String> = b.before.iter().map(|l| redact_line(l, 200)).filter(|l| !l.is_empty()).collect();
    if !before.is_empty() {
        out.push("Log before:".into());
        out.extend(before.into_iter().map(|l| format!("  {l}")));
    }
    let text = out.join("\n");
    if text.encode_utf16().count() > PROMPT_MAX {
        format!("{}…", cut_utf16(&text, PROMPT_MAX - 1))
    } else {
        text
    }
}
