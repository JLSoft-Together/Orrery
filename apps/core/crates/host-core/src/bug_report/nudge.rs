use std::collections::BTreeSet;
use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, SystemTime};

use core_vm::toasts::{ToastAction, ToastInput, ToastKind};
use serde_json::{json, Value};

use super::{crash_candidates, dump_candidates, events_text, roots, Body, Candidate};
use crate::core::HostCore;
use crate::services::facts::flag;
use crate::services::text::text;

pub const EVENTS_NAME: &str = "crashes/events.txt";
pub const SEEN_FILE: &str = "bug-report-seen.json";
pub const KEY_NUDGE: &str = "ccm.bugReport.nudge";
pub const TOAST_ID: &str = "bug-report";
pub const ACTION_OPEN: &str = "bug-report-open";
pub const DELAY: Duration = Duration::from_secs(5);
const SEEN_KEEP: usize = 200;
const TOAST_MS: u64 = 12_000;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Item {
    pub name: String,
    pub bytes: u64,
}

#[derive(Debug, PartialEq, Eq)]
pub struct CrashDiff {
    pub fresh: Vec<String>,
    pub next: BTreeSet<String>,
    pub first: bool,
}

fn key_of(i: &Item) -> String {
    if i.name == EVENTS_NAME {
        format!("{}#{}", i.name, i.bytes)
    } else {
        i.name.clone()
    }
}

fn events_prefix() -> String {
    format!("{EVENTS_NAME}#")
}

pub fn diff_crashes(items: &[Item], seen: Option<&BTreeSet<String>>) -> CrashDiff {
    let prefix = events_prefix();
    let mut next: BTreeSet<String> = seen.map(|s| s.iter().filter(|k| !k.starts_with(&prefix)).cloned().collect()).unwrap_or_default();
    next.extend(items.iter().map(key_of));
    let Some(seen) = seen else { return CrashDiff { fresh: Vec::new(), next, first: true } };
    let seen_events = seen.iter().filter_map(|k| k.strip_prefix(&prefix)).map(|n| n.parse::<u64>().unwrap_or(0)).max().unwrap_or(0);
    let fresh = items.iter().filter(|i| if i.name == EVENTS_NAME { i.bytes > seen_events } else { !seen.contains(&i.name) }).map(|i| i.name.clone()).collect();
    CrashDiff { fresh, next, first: false }
}

pub fn read_seen(dir: &Path) -> Option<BTreeSet<String>> {
    let raw = std::fs::read_to_string(dir.join(SEEN_FILE)).ok()?;
    let list: Value = serde_json::from_str(&raw).ok()?;
    Some(list.as_array()?.iter().filter_map(Value::as_str).map(str::to_owned).collect())
}

pub fn write_seen(dir: &Path, seen: &BTreeSet<String>) -> std::io::Result<()> {
    let all: Vec<&String> = seen.iter().collect();
    let list = &all[all.len().saturating_sub(SEEN_KEEP)..];
    std::fs::write(dir.join(SEEN_FILE), json!(list).to_string())
}

fn body_bytes(c: &Candidate) -> u64 {
    match &c.body {
        Body::Text(t) => t.len() as u64,
        Body::File(_, n) => *n,
    }
}

pub fn items_of(candidates: &[Candidate]) -> Vec<Item> {
    candidates.iter().filter(|c| c.kind == "crash" || c.kind == "dump").map(|c| Item { name: c.name.clone(), bytes: body_bytes(c) }).collect()
}

pub fn toast_input(core: &HostCore) -> ToastInput {
    let t = text(&core.locale());
    ToastInput {
        id: Some(TOAST_ID.to_owned()),
        kind: ToastKind::Warning,
        text: t.bug_crash.to_owned(),
        title: Some(t.bug_title.to_owned()),
        detail: None,
        meta: None,
        art: None,
        timeout_ms: Some(TOAST_MS),
        actions: vec![ToastAction { id: ACTION_OPEN.to_owned(), label: t.bug_open.to_owned(), primary: true }],
    }
}

pub fn check_with(core: &Arc<HostCore>, candidates: &[Candidate]) -> bool {
    let items = items_of(candidates);
    let diff = diff_crashes(&items, read_seen(&core.data_dir).as_ref());
    if let Err(e) = write_seen(&core.data_dir, &diff.next) {
        eprintln!("[host] bug report seen: {e}");
    }
    if diff.fresh.is_empty() || !flag(core, KEY_NUDGE, true) {
        return false;
    }
    core.services().toasts.push(core, toast_input(core));
    true
}

pub fn check(core: &Arc<HostCore>) -> bool {
    let r = roots(core);
    let mut all = crash_candidates(&r, events_text(), SystemTime::now());
    all.extend(dump_candidates(&r));
    check_with(core, &all)
}

pub fn on_act(core: &Arc<HostCore>, toast_id: &str, action_id: &str) -> bool {
    if toast_id != TOAST_ID || action_id != ACTION_OPEN {
        return false;
    }
    core.effects().open_dialog(crate::effects::NativeDialog::Settings { page: Some("about".to_owned()) });
    true
}

pub fn start(core: &Arc<HostCore>) {
    let weak = Arc::downgrade(core);
    let spawned = std::thread::Builder::new().name("bug-nudge".into()).spawn(move || {
        std::thread::sleep(DELAY);
        if let Some(core) = weak.upgrade() {
            check(&core);
        }
    });
    if let Err(e) = spawned {
        eprintln!("[host] bug nudge: {e}");
    }
}

#[cfg(test)]
mod tests;
