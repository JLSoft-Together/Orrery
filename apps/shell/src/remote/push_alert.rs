use std::collections::HashMap;
use std::sync::atomic::Ordering;
use std::time::{Duration, Instant};

use serde_json::{json, Value};

use super::super::ctx::Ctx;
use super::super::pane_link::pane_of;
use super::super::push_content::{clean, cut, mask_text, TEXT_MAX};
use super::extra::now_ms;
use super::{Extra, Job};
use crate::state::lock;

pub const ALERT_GAP: Duration = Duration::from_secs(60);
pub const CLASH_SAME: Duration = Duration::from_secs(600);
pub const NAME_MAX: usize = 40;
pub const FILE_MAX: usize = 80;
pub const LINE_MAX: usize = 80;
pub const DEVICES_MAX: usize = 3;
pub const CRASH_LINES: usize = 2;
pub const MORE_MAX: usize = 99;
const SEEN_MAX: usize = 256;
const TERMINAL_MAX: usize = 200;
const RAW_MAX: usize = 2000;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Alert {
    Clash { file: String, from: String, to: String, more: usize },
    Crash { app: String, count: u64, devices: Vec<String>, lines: Vec<String>, more: usize },
}

impl Alert {
    pub fn kind(&self) -> &'static str {
        match self {
            Alert::Clash { .. } => "clash",
            Alert::Crash { .. } => "crash",
        }
    }

    fn with_more(self, n: usize) -> Alert {
        match self {
            Alert::Clash { file, from, to, more } => Alert::Clash { file, from, to, more: (more + n).min(MORE_MAX) },
            Alert::Crash { app, count, devices, lines, more } => Alert::Crash { app, count, devices, lines, more: (more + n).min(MORE_MAX) },
        }
    }
}

pub fn is_alert(kind: &str) -> bool {
    matches!(kind, "clash" | "crash")
}

fn raw_text(v: &Value) -> &str {
    v.as_str().filter(|s| s.len() <= RAW_MAX).unwrap_or("")
}

pub fn last_part(path: &str) -> &str {
    path.trim_end_matches(['/', '\\']).rsplit(['/', '\\']).next().unwrap_or("")
}

fn name_of(v: &Value, max: usize) -> String {
    clean(last_part(raw_text(v)), &mask_text, max)
}

pub fn looks_serial(label: &str) -> bool {
    let t = label.trim();
    if t.is_empty() || t.contains(' ') {
        return false;
    }
    let lower = t.to_ascii_lowercase();
    if lower.starts_with("emulator-") || t.contains(':') {
        return true;
    }
    t.len() >= 8 && t.bytes().all(|b| b.is_ascii_alphanumeric()) && t.bytes().any(|b| b.is_ascii_digit())
}

pub fn parse_clash(arg: &Value) -> Result<(Alert, String, String), &'static str> {
    let file = name_of(&arg["file"], FILE_MAX);
    let projects: Vec<String> = arg["projects"].as_array().into_iter().flatten().take(2).map(|p| name_of(p, NAME_MAX)).collect();
    let (Some(from), Some(to)) = (projects.first().cloned(), projects.get(1).cloned()) else { return Err("invalid") };
    if file.is_empty() || from.is_empty() || to.is_empty() || from.eq_ignore_ascii_case(&to) {
        return Err("invalid");
    }
    let terminal = arg["terminalId"].as_str().filter(|t| !t.is_empty() && t.len() <= TERMINAL_MAX).unwrap_or("").to_owned();
    let mut pair = [from.to_lowercase(), to.to_lowercase()];
    pair.sort();
    let key = format!("{}|{}|{}", file.to_lowercase(), pair[0], pair[1]);
    Ok((Alert::Clash { file, from, to, more: 0 }, key, terminal))
}

pub fn parse_crash(arg: &Value) -> Result<Alert, &'static str> {
    let app = clean(raw_text(&arg["app"]), &mask_text, NAME_MAX);
    let app = if app.is_empty() { "App".to_owned() } else { app };
    let count = arg["count"].as_u64().unwrap_or(1).max(1);
    let devices: Vec<String> = arg["devices"].as_array().into_iter().flatten().map(|d| clean(raw_text(d), &mask_text, NAME_MAX)).filter(|d| !d.is_empty() && !looks_serial(d)).take(DEVICES_MAX).collect();
    let lines: Vec<String> = arg["lines"].as_array().into_iter().flatten().map(|l| clean(raw_text(l), &mask_text, LINE_MAX)).filter(|l| !l.is_empty()).take(CRASH_LINES).collect();
    if lines.is_empty() {
        return Err("invalid");
    }
    let more = (arg["more"].as_u64().unwrap_or(0) as usize).min(MORE_MAX);
    Ok(Alert::Crash { app, count, devices, lines, more })
}

pub fn alert_text(alert: &Alert, vi: bool) -> (String, String) {
    match alert {
        Alert::Clash { file, from, to, more } => {
            let title = if vi { "Đụng file xuyên project" } else { "File touched across projects" };
            let mut body = if vi { format!("{file}: {from} và {to} cùng sửa trong 10 phút") } else { format!("{file}: {from} and {to} edited it within 10 min") };
            if *more > 0 {
                body.push_str(&if vi { format!(" (+{more} file khác)") } else { format!(" (+{more} more)") });
            }
            (title.to_owned(), cut(&body, TEXT_MAX))
        }
        Alert::Crash { app, count, devices, lines, more } => {
            let mut title = if vi { format!("{app} bị crash") } else { format!("{app} crashed") };
            if *more > 0 {
                title.push_str(&if vi { format!(" (+{more} lỗi khác)") } else { format!(" (+{more} more)") });
            }
            let on = devices.join(", ");
            let head = match (on.is_empty(), vi) {
                (true, true) => format!("{count} lần"),
                (true, false) => format!("{count}x"),
                (false, true) => format!("{count} lần trên {on}"),
                (false, false) => format!("{count}x on {on}"),
            };
            let body: Vec<String> = std::iter::once(head).chain(lines.iter().cloned()).take(1 + CRASH_LINES).collect();
            (cut(&title, TEXT_MAX), cut(&body.join("\n"), TEXT_MAX))
        }
    }
}

#[derive(Default)]
pub struct AlertGate {
    last: HashMap<&'static str, Instant>,
    held: HashMap<&'static str, usize>,
    seen: HashMap<String, Instant>,
}

impl AlertGate {
    pub fn admit(&mut self, kind: &'static str, key: &str, now: Instant) -> Option<usize> {
        if !key.is_empty() && self.seen.get(key).is_some_and(|t| now.duration_since(*t) < CLASH_SAME) {
            return None;
        }
        if self.last.get(kind).is_some_and(|t| now.duration_since(*t) < ALERT_GAP) {
            *self.held.entry(kind).or_default() += 1;
            return None;
        }
        self.last.insert(kind, now);
        if !key.is_empty() {
            if self.seen.len() >= SEEN_MAX {
                self.seen.retain(|_, t| now.duration_since(*t) < CLASH_SAME);
            }
            if self.seen.len() < SEEN_MAX {
                self.seen.insert(key.to_owned(), now);
            }
        }
        Some(self.held.remove(kind).unwrap_or(0))
    }
}

impl Ctx {
    pub fn push_alert(&self, alert: Alert, key: &str, pane: &str, now: Instant) -> Result<usize, &'static str> {
        if !self.running.load(Ordering::SeqCst) {
            return Err("off");
        }
        let kind = alert.kind();
        let targets = self.push_targets(|_| true);
        if targets.is_empty() {
            return Err("none");
        }
        let at = now_ms();
        let mut queued = 0;
        {
            let mut st = lock(&self.push);
            let Some(more) = st.alerts.admit(kind, key, now) else { return Err("limit") };
            let alert = alert.with_more(more);
            for job in targets {
                if !st.admit_kind(&job.device, "", kind, now, at) {
                    continue;
                }
                st.push(Job { kind, pane: pane.to_owned(), extra: Extra { alert: Some(alert.clone()), ..Extra::default() }, ..job });
                queued += 1;
            }
        }
        if queued > 0 {
            self.push_wake.notify_one();
        }
        match queued {
            0 => Err("limit"),
            n => Ok(n),
        }
    }

    pub fn push_clash(&self, arg: &Value, now: Instant) -> Result<usize, &'static str> {
        let (alert, key, terminal) = parse_clash(arg)?;
        let pane = self.board.summary().and_then(|s| pane_of(&s, &terminal)).unwrap_or_default();
        self.push_alert(alert, &key, &pane, now)
    }

    pub fn push_crash(&self, arg: &Value, now: Instant) -> Result<usize, &'static str> {
        self.push_alert(parse_crash(arg)?, "", "", now)
    }
}

fn reply(out: Result<usize, &'static str>) -> Value {
    match out {
        Ok(sent) => json!({ "ok": true, "sent": sent }),
        Err(error) => json!({ "ok": false, "error": error }),
    }
}

impl super::super::Remote {
    pub fn push_clash(&self, arg: &Value) -> Value {
        let Some(ctx) = lock(&self.ctx).clone() else { return json!({ "ok": false, "error": "off" }) };
        reply(ctx.push_clash(arg, Instant::now()))
    }

    pub fn push_crash(&self, arg: &Value) -> Value {
        let Some(ctx) = lock(&self.ctx).clone() else { return json!({ "ok": false, "error": "off" }) };
        reply(ctx.push_crash(arg, Instant::now()))
    }
}
