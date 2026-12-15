use serde_json::{Map, Value};

use super::super::compact::{compact_state, compact_tick, handoff_file, CompactAction, CompactFlow, CompactState, CompactStep, LocalStamp, COMPACT_STEP_TIMEOUT_MS};
use super::super::model::{Pane, PaneState};
use super::WorkspaceModel;
use crate::derive::menus::Translate;
use serde_json::json;

const SAID: &str = "workspace.compact.said.";
const AGENTS: [&str; 2] = ["claude", "codex"];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompactNotice {
    pub key: String,
    pub name: String,
    pub file: Option<String>,
}

pub struct CompactEnv<'a> {
    pub status: Option<&'a str>,
    pub compactions: f64,
    pub session_cwd: Option<&'a str>,
    pub name: &'a str,
    pub auto: bool,
    pub now: f64,
    pub stamp: LocalStamp,
    pub t: Translate<'a>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum CompactTick {
    Idle,
    Check { file: String },
    Resumed(CompactNotice),
}

fn notice(key: &str, name: &str, file: Option<&str>) -> CompactNotice {
    CompactNotice { key: format!("{SAID}{key}"), name: name.to_string(), file: file.map(String::from) }
}

fn num(v: f64) -> Value {
    if v.fract() == 0.0 && v.abs() < 9.0e15 {
        Value::from(v as i64)
    } else {
        Value::from(v)
    }
}

fn patch(items: Vec<(&str, Value)>) -> Map<String, Value> {
    items.into_iter().map(|(k, v)| (k.to_string(), v)).collect()
}

fn auto_fields(auto: bool, now: f64) -> Vec<(&'static str, Value)> {
    vec![("prefillSubmit", if auto { Value::Bool(true) } else { Value::Null }), ("prefillAuto", if auto { num(now) } else { Value::Null })]
}

impl WorkspaceModel {
    pub fn compact_flow(&self, key: &str) -> Option<CompactFlow> {
        self.pane(key)?.compact.clone().filter(|v| !v.is_null()).and_then(|v| serde_json::from_value(v).ok())
    }

    fn prefill_auto(p: &Pane) -> Option<f64> {
        p.extra.get("prefillAuto").and_then(Value::as_f64)
    }

    pub fn compact_state_of(&self, key: &str, status: Option<&str>) -> Option<CompactState> {
        let p = self.pane(key)?;
        if !p.is_term() || !AGENTS.contains(&p.preset_now()) {
            return None;
        }
        Some(compact_state(status, p.compact.as_ref().is_some_and(|c| !c.is_null())))
    }

    pub fn compact_start(&mut self, key: &str, env: &CompactEnv<'_>) -> Option<CompactNotice> {
        if self.compact_state_of(key, env.status)? != CompactState::Ready {
            return None;
        }
        let pane = self.pane(key)?;
        let cwd = env.session_cwd.filter(|c| !c.is_empty()).or(pane.cwd.as_deref().filter(|c| !c.is_empty()))?.to_string();
        let file = handoff_file(&cwd, &env.stamp);
        let flow = CompactFlow { step: CompactStep::Writing, file: file.clone(), base: env.compactions, worked: false, missing: None, auto: Some(env.auto), at: Some(env.now) };
        let prompt = (env.t)("workspace.compact.prompt", Some(&json!({ "file": file })));
        self.update(key, &patch(vec![("prefill", Value::String(prompt)), ("prefillSubmit", Value::Bool(true)), ("compact", serde_json::to_value(&flow).ok()?)]));
        Some(notice("started", env.name, None))
    }

    pub fn compact_cancel(&mut self, key: &str, name: &str) -> Option<CompactNotice> {
        let pane = self.pane(key)?;
        if pane.compact.as_ref().is_none_or(Value::is_null) {
            return None;
        }
        let mut items = vec![("compact", Value::Null)];
        if pane.prefill_submit == Some(true) {
            items.extend([("prefill", Value::Null), ("prefillSubmit", Value::Null), ("prefillAuto", Value::Null)]);
        }
        self.update(key, &patch(items));
        Some(notice("cancelled", name, None))
    }

    pub fn compact_tick(&mut self, key: &str, env: &CompactEnv<'_>) -> CompactTick {
        let (Some(flow), Some(pane)) = (self.compact_flow(key), self.pane(key)) else { return CompactTick::Idle };
        if pane.state != PaneState::Running {
            self.update(key, &patch(vec![("compact", Value::Null)]));
            return CompactTick::Idle;
        }
        let (next, action) = compact_tick(&flow, env.status, env.compactions);
        if action == Some(CompactAction::Resume) {
            return CompactTick::Resumed(self.compact_resume(key, &flow, env));
        }
        if next != flow {
            if let Ok(v) = serde_json::to_value(&next) {
                self.update(key, &patch(vec![("compact", v)]));
            }
        }
        match action {
            Some(CompactAction::Check) => CompactTick::Check { file: next.file },
            _ => CompactTick::Idle,
        }
    }

    fn compact_resume(&mut self, key: &str, flow: &CompactFlow, env: &CompactEnv<'_>) -> CompactNotice {
        let auto = flow.auto == Some(true);
        let mut items = vec![("compact", Value::Null), ("prefill", Value::String((env.t)("workspace.compact.resume", Some(&json!({ "file": flow.file })))))];
        items.extend(auto_fields(auto, env.now));
        self.update(key, &patch(items));
        notice(if auto { "resumedAuto" } else { "resumed" }, env.name, None)
    }

    pub fn compact_file_checked(&mut self, key: &str, file: &str, missing: bool, env: &CompactEnv<'_>) -> Option<CompactNotice> {
        let flow = self.compact_flow(key).filter(|f| f.file == file)?;
        if missing {
            let first = flow.missing != Some(true);
            let next = CompactFlow { missing: Some(true), ..flow };
            self.update(key, &patch(vec![("compact", serde_json::to_value(&next).ok()?)]));
            return first.then(|| notice("missing", env.name, Some(file)));
        }
        let auto = flow.auto == Some(true);
        let next = CompactFlow { step: CompactStep::Compact, missing: None, base: env.compactions, at: Some(env.now), ..flow };
        let mut items = vec![("compact", serde_json::to_value(&next).ok()?), ("prefill", Value::String("/compact".into()))];
        items.extend(auto_fields(auto, env.now));
        self.update(key, &patch(items));
        Some(notice(if auto { "readyAuto" } else { "ready" }, env.name, None))
    }

    fn compact_disarm(&mut self, key: &str, why: &str, name: &str) -> Option<CompactNotice> {
        let pane = self.pane(key)?;
        let mut items: Vec<(&str, Value)> = Vec::new();
        if let Some(flow) = self.compact_flow(key).filter(|f| f.auto == Some(true)) {
            items.push(("compact", serde_json::to_value(CompactFlow { auto: Some(false), ..flow }).ok()?));
        }
        if Self::prefill_auto(pane).is_some() {
            items.extend([("prefillSubmit", Value::Null), ("prefillAuto", Value::Null)]);
        }
        if items.is_empty() {
            return None;
        }
        self.update(key, &patch(items));
        Some(notice(why, name, None))
    }

    pub fn compact_stop_auto(&mut self, key: &str, name: &str) -> Option<CompactNotice> {
        self.compact_disarm(key, "manual", name)
    }

    pub fn compact_sweep(&mut self, now: f64, name_of: &dyn Fn(&str) -> String) -> (Vec<CompactNotice>, bool) {
        let mut out = Vec::new();
        let mut live = false;
        let keys: Vec<String> = self.panes.iter().map(|p| p.key.clone()).collect();
        for key in keys {
            let Some(pane) = self.pane(&key) else { continue };
            let flow_at = self.compact_flow(&key).filter(|f| f.auto == Some(true)).and_then(|f| f.at);
            let Some(since) = Self::prefill_auto(pane).or(flow_at) else { continue };
            if now - since > COMPACT_STEP_TIMEOUT_MS {
                out.extend(self.compact_disarm(&key, "timeout", &name_of(&key)));
            } else {
                live = true;
            }
        }
        (out, live)
    }
}
