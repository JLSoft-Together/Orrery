use std::collections::HashMap;

use core_vm::workspace::compact::{LocalStamp, COMPACT_SWEEP_MS};
use core_vm::workspace::store::{CompactEnv, CompactNotice, CompactTick};
use core_vm::workspace::Pane;
use serde_json::{json, Value};

use super::acts::{Acts, Fail, AGENT_PANES};
use super::compact_text::translate;
use super::io::ServiceIo;

pub const AUTO_KEY: &str = "ccm.compactAuto";
const READ_CHANNEL: &str = "ccm:read-file";

#[derive(Default)]
pub struct Sweeper {
    last: u64,
}

struct Facts {
    status: Option<String>,
    compactions: f64,
    session_cwd: Option<String>,
    base: Option<String>,
    name: String,
}

struct Clock {
    locale: String,
    now: u64,
    offset: i32,
    auto: bool,
}

impl Clock {
    fn of(io: &dyn ServiceIo) -> Clock {
        let now = io.now_ms();
        Clock { locale: io.locale(), now, offset: io.offset_min(now), auto: io.pref(AUTO_KEY).as_deref() != Some("0") }
    }

    fn stamp(&self) -> LocalStamp {
        LocalStamp::from_ms(self.now as i64, self.offset)
    }
}

fn facts(a: &Acts, p: &Pane) -> Facts {
    let s = a.session_of(p);
    let session_cwd = s.as_ref().and_then(|s| s.cwd.clone()).filter(|c| !c.is_empty());
    Facts {
        status: s.as_ref().map(|s| s.status.clone()),
        compactions: s.as_ref().map_or(0.0, |s| s.compactions as f64),
        base: session_cwd.clone().or_else(|| p.cwd.clone().filter(|c| !c.is_empty())),
        session_cwd,
        name: a.name_of(p, true),
    }
}

fn say(io: &dyn ServiceIo, locale: &str, n: &CompactNotice) {
    let params = json!({ "name": n.name, "file": n.file.clone().unwrap_or_default() });
    io.toast(&translate(locale, &n.key, Some(&params)), "");
}

fn is_agent(p: &Pane) -> bool {
    p.is_term() && AGENT_PANES.contains(&p.preset_now())
}

pub fn start(a: &mut Acts, key: &str) -> Result<(), Fail> {
    let p = a.pane(key).filter(|p| is_agent(p)).cloned().ok_or(Fail::of("gone"))?;
    if !Acts::is_idle_for_prompt(&p) {
        return Err(Fail::with("busy", vec![key.to_owned()]));
    }
    let c = Clock::of(a.io);
    let f = facts(a, &p);
    let tr = |k: &str, v: Option<&Value>| translate(&c.locale, k, v);
    let env = CompactEnv { status: f.status.as_deref(), compactions: f.compactions, session_cwd: f.session_cwd.as_deref(), name: &f.name, auto: c.auto, now: c.now as f64, stamp: c.stamp(), t: &tr };
    let Some(n) = a.m.mutate(a.io, |m| m.compact_start(key, &env)) else { return Err(Fail::of("state")) };
    a.deliver(key);
    say(a.io, &c.locale, &n);
    Ok(())
}

pub fn cancel(a: &mut Acts, key: &str) -> bool {
    let Some(p) = a.pane(key).cloned() else { return false };
    let name = a.name_of(&p, true);
    let Some(n) = a.m.mutate(a.io, |m| m.compact_cancel(key, &name)) else { return false };
    say(a.io, &a.io.locale(), &n);
    true
}

pub fn stop_auto(a: &mut Acts, key: &str) -> bool {
    let Some(p) = a.pane(key).cloned() else { return false };
    let name = a.name_of(&p, true);
    let Some(n) = a.m.mutate(a.io, |m| m.compact_stop_auto(key, &name)) else { return false };
    say(a.io, &a.io.locale(), &n);
    true
}

fn file_missing(io: &dyn ServiceIo, base: Option<&str>, file: &str) -> bool {
    let Some(project) = base else { return false };
    let view = io.desk(READ_CHANNEL, json!([file]), Some(project));
    view.is_some_and(|v| v.get("kind").and_then(Value::as_str) == Some("missing"))
}

fn step(a: &mut Acts, key: &str, c: &Clock) {
    let Some(p) = a.pane(key).cloned() else { return };
    let f = facts(a, &p);
    let tr = |k: &str, v: Option<&Value>| translate(&c.locale, k, v);
    let env = CompactEnv { status: f.status.as_deref(), compactions: f.compactions, session_cwd: f.session_cwd.as_deref(), name: &f.name, auto: c.auto, now: c.now as f64, stamp: c.stamp(), t: &tr };
    match a.m.mutate(a.io, |m| m.compact_tick(key, &env)) {
        CompactTick::Idle => {}
        CompactTick::Resumed(n) => {
            a.deliver(key);
            say(a.io, &c.locale, &n);
        }
        CompactTick::Check { file } => {
            let missing = file_missing(a.io, f.base.as_deref(), &file);
            if let Some(n) = a.m.mutate(a.io, |m| m.compact_file_checked(key, &file, missing, &env)) {
                if !missing {
                    a.deliver(key);
                }
                say(a.io, &c.locale, &n);
            }
        }
    }
}

fn sweep(a: &mut Acts, sw: &mut Sweeper, c: &Clock) {
    if c.now.saturating_sub(sw.last) < COMPACT_SWEEP_MS {
        return;
    }
    sw.last = c.now;
    let names: HashMap<String, String> = a.m.model().panes.iter().filter(|p| is_agent(p)).map(|p| (p.key.clone(), a.name_of(p, true))).collect();
    let name_of = |k: &str| names.get(k).cloned().unwrap_or_default();
    let (notices, _live) = a.m.mutate(a.io, |m| m.compact_sweep(c.now as f64, &name_of));
    for n in &notices {
        say(a.io, &c.locale, n);
    }
}

pub fn tick(a: &mut Acts, sw: &mut Sweeper) {
    let c = Clock::of(a.io);
    let keys: Vec<String> = a.m.model().panes.iter().filter(|p| p.compact.as_ref().is_some_and(|v| !v.is_null())).map(|p| p.key.clone()).collect();
    for key in keys {
        step(a, &key, &c);
    }
    sweep(a, sw, &c);
}
