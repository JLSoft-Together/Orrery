use serde::{Deserialize, Serialize};

use super::crash::{crash_blocks, LogLine};

pub const RUN_REPLY_MS: u64 = 4_000;
pub const SESSIONS_MAX: usize = 5;
pub const ERRORS_MAX: usize = 20;
pub const MCP_LOG_LINES_MAX: usize = 200;

const RUN_LIVE_STATES: [&str; 8] = ["before-launch", "building", "installing", "launching", "starting", "running", "reloading", "stopping"];

pub fn is_run_live(state: &str) -> bool {
    RUN_LIVE_STATES.contains(&state)
}

pub fn run_phase(state: &str) -> &'static str {
    match state {
        "running" | "reloading" => "running",
        "stopping" => "stopping",
        "failed" => "crashed",
        "stopped" | "cancelled" => "stopped",
        _ => "starting",
    }
}

fn word(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}

pub fn is_error_text(text: &str) -> bool {
    let mut cur = String::new();
    let hit = |w: &str| ["error", "exception", "fatal", "failed", "failure"].contains(&w.to_ascii_lowercase().as_str());
    for c in text.chars() {
        if word(c) {
            cur.push(c);
        } else {
            if hit(&cur) {
                return true;
            }
            cur.clear();
        }
    }
    hit(&cur)
}

pub fn is_error_line(l: &LogLine) -> bool {
    matches!(l.level.as_deref(), Some("E" | "F")) || is_error_text(&l.text)
}

pub fn is_mcp_log_cursor(v: &str) -> bool {
    let parts: Vec<&str> = v.split('.').collect();
    let digits = |s: &str, max: usize| (1..=max).contains(&s.len()) && s.bytes().all(|b| b.is_ascii_digit());
    parts.len() == 3 && (1..=64).contains(&parts[0].len()) && parts[0].bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-') && digits(parts[1], 6) && digits(parts[2], 12)
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Failure {
    pub code: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BuildError {
    pub file: String,
    pub line: i64,
    pub col: i64,
    pub message: String,
    pub severity: String,
}

pub fn last_error(state: &str, failure: Option<&Failure>, errors: &[BuildError], lines: &[LogLine]) -> Option<String> {
    if let Some(f) = failure {
        return Some(match f.detail.as_deref().filter(|d| !d.is_empty()) {
            Some(d) => format!("{}: {d}", f.code),
            None => f.code.clone(),
        });
    }
    if let Some(b) = errors.iter().rev().find(|e| e.severity == "error") {
        return Some(format!("{}:{}:{} {}", b.file, b.line, b.col, b.message));
    }
    if let Some(c) = crash_blocks(lines).last() {
        return Some(if c.message.is_empty() { c.exception.clone() } else { format!("{}: {}", c.exception, c.message) });
    }
    if state != "failed" {
        return None;
    }
    lines.iter().rev().find(|l| is_error_line(l)).map(|l| l.text.clone())
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LogSelection {
    pub lines: Vec<LogLine>,
    pub cursor: u64,
    pub reset: bool,
    pub truncated: bool,
}

pub struct LogQuery<'a> {
    pub session_id: &'a str,
    pub epoch: u64,
    pub total: u64,
    pub since: Option<&'a str>,
    pub n: usize,
    pub errors_only: bool,
}

pub fn clamp_lines(requested: f64) -> usize {
    let f = if requested.is_finite() { requested.floor() } else { 0.0 };
    let f = if f == 0.0 { 1.0 } else { f };
    f.clamp(1.0, MCP_LOG_LINES_MAX as f64) as usize
}

pub fn log_select(all: &[LogLine], q: &LogQuery, matches: &dyn Fn(&str) -> bool) -> LogSelection {
    let first = q.total.saturating_sub(all.len() as u64);
    let keep = |l: &LogLine| (!q.errors_only || is_error_line(l)) && matches(&l.text);
    let Some(since) = q.since else {
        let kept: Vec<&LogLine> = all.iter().filter(|l| keep(l)).collect();
        let lines = kept[kept.len().saturating_sub(q.n)..].iter().map(|l| (*l).clone()).collect();
        return LogSelection { lines, cursor: q.total, reset: false, truncated: false };
    };
    let parts: Vec<&str> = if is_mcp_log_cursor(since) { since.split('.').collect() } else { Vec::new() };
    let from: Option<u64> = parts.get(2).and_then(|s| s.parse().ok());
    let same = parts.first() == Some(&q.session_id) && parts.get(1).and_then(|s| s.parse::<u64>().ok()) == Some(q.epoch);
    let reset = !same || !from.is_some_and(|f| f <= q.total);
    let truncated = !reset && from.is_some_and(|f| f < first);
    let start = if reset { first } else { from.unwrap_or(first).max(first) };
    let mut lines = Vec::new();
    let mut cursor = q.total;
    for (i, l) in all.iter().enumerate().skip((start - first) as usize) {
        if !keep(l) {
            continue;
        }
        if lines.len() == q.n {
            cursor = first + i as u64;
            break;
        }
        lines.push(l.clone());
    }
    LogSelection { lines, cursor, reset, truncated }
}
