use std::path::{Path, PathBuf};
use std::sync::Weak;

use core_procs::stop::{same_start, Stop};
use core_store::model::TerminalSession;
use serde_json::Value;

use super::flow::World;
use super::plan::{agent_name_ok, in_pane, is_ancestor, terminal_preset, Facts, Flow};
use crate::core::HostCore;

pub const EVENT: &str = "ccm:session-adopt-event";
const RECORD_MAX: u64 = 262_144;

pub fn facts_of(t: &TerminalSession, in_pane: bool) -> Facts {
    let preset = terminal_preset(t);
    let session_id = match preset {
        Some("codex") => t.codex_session_id.clone(),
        _ => t.claude_session_id.clone(),
    };
    Facts {
        terminal_id: t.id.clone(),
        session_id: session_id.filter(|s| !s.is_empty()),
        preset,
        status: t.status.as_str().to_owned(),
        since: t.status_since.clone(),
        pid: t.process_id.and_then(|p| u32::try_from(p).ok()).filter(|p| *p > 0),
        cwd: t.cwd.clone().filter(|c| !c.trim().is_empty()),
        title: t.alias.clone().filter(|a| !a.is_empty()).unwrap_or_else(|| t.title.clone()),
        ended: t.ended_at.as_deref().is_some_and(|e| !e.is_empty()),
        in_pane,
        fresh: false,
    }
}

pub fn has_log(claude_projects: &Path, codex_sessions: &Path, preset: &str, session_id: &str, cwd: Option<&str>) -> bool {
    if session_id.is_empty() {
        return true;
    }
    match preset {
        "claude" => core_transcript::tracker::find_transcript(claude_projects, session_id, cwd).is_some(),
        "codex" => crate::remote::chat_src::find_rollout(codex_sessions, session_id).is_some(),
        _ => true,
    }
}

fn log_roots(core: &HostCore) -> (PathBuf, PathBuf) {
    let projects = core.serve_cfg.monitor.claude_root.join("projects");
    let sessions = core.serve_cfg.monitor.codex_home.clone().map_or_else(|| crate::remote::chat_src::Roots::from_env().sessions, |h| h.join("sessions"));
    (projects, sessions)
}

pub fn fresh_of(core: &HostCore, preset: Option<&str>, session_id: Option<&str>, cwd: Option<&str>) -> bool {
    let (Some(preset), Some(sid)) = (preset, session_id) else { return false };
    let (projects, sessions) = log_roots(core);
    !has_log(&projects, &sessions, preset, sid, cwd)
}

pub fn pane_pids(core: &HostCore) -> Vec<u32> {
    core.vm().inputs().board.panes().into_iter().filter(|p| p.running && p.pid > 0).map(|p| p.pid).collect()
}

pub fn read_facts(core: &HostCore, terminal_id: &str, parents: &[(u32, u32)]) -> Option<Facts> {
    let snap = core.vm().snapshot();
    let t = snap.state.terminals.get(terminal_id)?.clone();
    let panes = pane_pids(core);
    let linked = t.process_id.and_then(|p| u32::try_from(p).ok()).is_some_and(|p| in_pane(p, parents, &panes));
    let mut facts = facts_of(&t, linked);
    facts.fresh = fresh_of(core, facts.preset, facts.session_id.as_deref(), facts.cwd.as_deref());
    Some(facts)
}

pub fn find_terminal(core: &HostCore, session_id: &str) -> Option<String> {
    let snap = core.vm().snapshot();
    let mut hits: Vec<&std::sync::Arc<TerminalSession>> = snap.state.terminals.values().filter(|t| t.claude_session_id.as_deref() == Some(session_id) || t.codex_session_id.as_deref() == Some(session_id)).collect();
    hits.sort_by_key(|t| t.ended_at.as_deref().is_some_and(|e| !e.is_empty()));
    hits.first().map(|t| t.id.clone())
}

fn registry_file(root: &Path, pid: u32) -> PathBuf {
    root.join("sessions").join(format!("{pid}.json"))
}

pub fn read_record(root: &Path, pid: u32) -> Option<Value> {
    let file = registry_file(root, pid);
    if std::fs::metadata(&file).ok()?.len() > RECORD_MAX {
        return None;
    }
    serde_json::from_slice(&std::fs::read(file).ok()?).ok()
}

pub fn record_check(record: Option<&Value>, session_id: &str, start_ms: Option<i64>) -> Result<(), &'static str> {
    let Some(r) = record else { return Err("session") };
    if r.get("sessionId").and_then(Value::as_str) != Some(session_id) {
        return Err("session");
    }
    match r.get("status").and_then(Value::as_str) {
        None | Some("idle") | Some("shell") => {}
        Some(_) => return Err("newTurn"),
    }
    let ft = r.get("procStartFt").or_else(|| r.get("procStart")).and_then(Value::as_str).filter(|s| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit()));
    if let Some(ft) = ft.and_then(|s| s.parse::<u64>().ok()) {
        if !same_start(start_ms, Some(core_procs::start::filetime_ms(ft))) {
            return Err("pid");
        }
    }
    Ok(())
}

pub struct RealWorld {
    pub core: Weak<HostCore>,
}

impl World for RealWorld {
    fn now(&self) -> i64 {
        core_prefs::now_ms() as i64
    }

    fn facts(&self, terminal_id: &str) -> Option<Facts> {
        let core = self.core.upgrade()?;
        let parents = core_procs::pid_parents().unwrap_or_default();
        read_facts(&core, terminal_id, &parents)
    }

    fn alive(&self, pid: u32, start_ms: Option<i64>) -> bool {
        core_procs::stop::alive(pid, start_ms)
    }

    fn verify(&self, flow: &Flow) -> Result<(), &'static str> {
        let core = self.core.upgrade().ok_or("unavailable")?;
        let rows = core_procs::table().ok_or("denied")?;
        let Some(row) = rows.iter().find(|r| r.pid == flow.pid) else { return Ok(()) };
        if !agent_name_ok(flow.preset, &row.name) || !same_start(flow.start_ms, row.start_ms) {
            return Err("pid");
        }
        let parents: Vec<(u32, u32)> = rows.iter().map(|r| (r.pid, r.ppid)).collect();
        if is_ancestor(flow.pid, std::process::id(), &parents) {
            return Err("self");
        }
        if in_pane(flow.pid, &parents, &pane_pids(&core)) {
            return Err("inPane");
        }
        if flow.preset == "claude" {
            record_check(read_record(&core.serve_cfg.monitor.claude_root, flow.pid).as_ref(), &flow.session_id, flow.start_ms)?;
        }
        Ok(())
    }

    fn stop(&self, pid: u32, start_ms: Option<i64>) -> Stop {
        core_procs::stop::stop_one(pid, start_ms)
    }

    fn emit(&self, event: Value) {
        if let Some(core) = self.core.upgrade() {
            core.emit(EVENT, event);
        }
    }

    fn fresh(&self, flow: &Flow) -> bool {
        self.core.upgrade().is_some_and(|core| fresh_of(&core, Some(flow.preset), Some(&flow.session_id), Some(&flow.cwd)))
    }
}
