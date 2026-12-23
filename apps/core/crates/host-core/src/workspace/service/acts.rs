use core_vm::derive::status::{wait_reason, WaitReason};
use core_vm::workspace::store::{SessionTarget, WsOut};
use core_vm::workspace::{base_of, Pane, PaneState};
use serde_json::{json, Map, Value};

use super::io::{ServiceIo, TermInfo};
use super::model::ModelMirror;
use super::requests::PaneRequest;

pub const TYPED_CHUNK: usize = 3800;
pub const LIST_MAX: usize = 16;
pub const AGENT_PANES: [&str; 2] = ["claude", "codex"];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fail {
    pub error: &'static str,
    pub panes: Vec<String>,
}

impl Fail {
    pub fn of(error: &'static str) -> Fail {
        Fail { error, panes: Vec::new() }
    }

    pub fn with(error: &'static str, panes: Vec<String>) -> Fail {
        Fail { error, panes }
    }
}

#[derive(Clone, Debug, Default)]
pub struct KeyPress {
    pub key: String,
    pub option: Option<u32>,
    pub since: Option<f64>,
    pub tool: Option<String>,
}

pub fn key_of(req: &KeyPress) -> Option<String> {
    Some(match req.key.as_str() {
        "option" => req.option.unwrap_or(0).to_string(),
        "approve" => "1".into(),
        "deny" | "stop" | "esc" => "\u{1b}".into(),
        _ => return None,
    })
}

pub fn keys_ready(req: &KeyPress, s: Option<&TermInfo>, claude: bool, tool: Option<&str>) -> bool {
    let Some(s) = s else { return false };
    let want = if req.key == "option" { WaitReason::Question } else { WaitReason::Permission };
    let waiting = s.status == "waiting";
    let ready = match req.key.as_str() {
        "stop" => s.status == "working",
        "esc" => waiting,
        _ => waiting && wait_reason(s.waiting_for.as_deref()) == want && claude,
    };
    if !ready {
        return false;
    }
    if let Some(since) = req.since {
        let at = s.status_since.as_deref().and_then(core_prefs::parse_iso);
        if at.map(|a| a as f64) != Some(since) {
            return false;
        }
    }
    matches!(req.key.as_str(), "stop" | "esc" | "option") || req.tool.is_none() || tool.is_none() || req.tool.as_deref() == tool
}

pub fn chunks(bytes: &[u8]) -> Vec<&[u8]> {
    let mut out = Vec::new();
    let mut rest = bytes;
    while !rest.is_empty() {
        let mut end = rest.len().min(TYPED_CHUNK);
        while end < rest.len() && end > 0 && (rest[end] & 0xC0) == 0x80 {
            end -= 1;
        }
        out.push(&rest[..end]);
        rest = &rest[end..];
    }
    out
}

pub fn wrap_text(text: &str, submit: bool) -> Vec<u8> {
    let mut out = Vec::new();
    if text.contains('\n') {
        out.extend_from_slice(b"\x1b[200~");
        out.extend_from_slice(text.as_bytes());
        out.extend_from_slice(b"\x1b[201~");
    } else {
        out.extend_from_slice(text.as_bytes());
    }
    if submit {
        out.push(b'\r');
    }
    out
}

pub fn dir_key(p: &str) -> String {
    p.trim_end_matches(['/', '\\']).replace('/', "\\").to_lowercase()
}

pub struct Acts<'a> {
    pub io: &'a dyn ServiceIo,
    pub m: &'a mut ModelMirror,
    pub notes: Vec<(String, String)>,
    pub shows: Vec<PaneRequest>,
    pub reveals: Vec<String>,
    pub at_focus: Vec<String>,
    pub can_wake: bool,
    pub drive: bool,
}

impl<'a> Acts<'a> {
    pub fn new(io: &'a dyn ServiceIo, m: &'a mut ModelMirror) -> Acts<'a> {
        m.refresh(io);
        Acts { io, m, notes: Vec::new(), shows: Vec::new(), reveals: Vec::new(), at_focus: Vec::new(), can_wake: false, drive: false }
    }

    pub fn reveal(&mut self, key: &str) {
        self.reveals.push(key.to_owned());
    }

    pub fn pane(&self, key: &str) -> Option<&Pane> {
        self.m.model().pane(key)
    }

    pub fn session_of(&self, p: &Pane) -> Option<TermInfo> {
        let t = self.io.terminal(p.terminal_id.as_deref().filter(|s| !s.is_empty())?)?;
        (!t.stale()).then_some(t)
    }

    pub fn name_of(&self, p: &Pane, title: bool) -> String {
        let s = self.session_of(p);
        let by_session = s.as_ref().and_then(|s| s.alias.clone().or_else(|| if title { s.title.clone() } else { s.mcp_name() }));
        by_session
            .filter(|n| !n.is_empty())
            .or_else(|| self.m.tab_name(&p.key).map(str::to_owned))
            .or_else(|| Some(base_of(p.work_cwd().unwrap_or_default()).to_owned()).filter(|b| !b.is_empty()))
            .unwrap_or_else(|| "Agent".to_owned())
    }

    pub fn info(&self, p: &Pane) -> Value {
        let s = self.session_of(p);
        let mut o = Map::new();
        o.insert("name".into(), json!(self.name_of(p, true)));
        o.insert("status".into(), json!(s.as_ref().map_or("unknown", |s| s.status.as_str())));
        if let Some(s) = &s {
            if let Some(id) = &p.terminal_id {
                o.insert("terminalId".into(), json!(id));
            }
            if s.status == "working" {
                if let Some(t) = &s.tool {
                    o.insert("tool".into(), json!(t));
                }
            }
            if let Some(since) = s.status_since.as_deref().and_then(core_prefs::parse_iso) {
                o.insert("since".into(), json!(since));
            }
        }
        Value::Object(o)
    }

    pub fn infos(&self, keys: &[String]) -> Vec<Value> {
        let mut list: Vec<Value> = keys.iter().filter_map(|k| self.pane(k)).map(|p| self.info(p)).collect();
        unique_names(&mut list);
        list
    }

    pub fn status(&self, project: &str, nested: &[String]) -> Vec<String> {
        self.m.model().session_panes(project, nested)
    }

    pub fn resolve(&self, t: &SessionTarget) -> Result<String, Fail> {
        match self.m.model().resolve_target(t) {
            Ok(k) => Ok(k),
            Err("many") => Err(Fail::with("many", self.status(&t.project, &t.nested))),
            Err(e) => Err(Fail::of(static_err(e))),
        }
    }

    pub(super) fn ready_to_type(&self, p: &Pane) -> bool {
        self.io.pane_link(&p.key).is_some() && (p.preset_now() == "shell" || p.terminal_id.as_deref().is_some_and(|t| !t.is_empty()))
    }

    pub fn flush_pending(&mut self) {
        let keys: Vec<String> = self
            .m
            .model()
            .panes
            .iter()
            .filter(|p| p.is_term() && (p.prefill.as_deref().is_some_and(|t| !t.is_empty()) || p.type_keys.as_deref().is_some_and(|t| !t.is_empty())) && self.ready_to_type(p))
            .map(|p| p.key.clone())
            .collect();
        for k in keys {
            self.deliver(&k);
        }
    }

    pub fn deliver(&mut self, key: &str) -> bool {
        let Some(p) = self.pane(key) else { return false };
        if !self.ready_to_type(p) {
            return true;
        }
        let keys = p.type_keys.clone().filter(|s| !s.is_empty());
        let held = self.m.waking.holds(key);
        let text = p.prefill.clone().filter(|s| !s.is_empty() && !held);
        let submit = p.prefill_submit == Some(true);
        let bytes = match (&keys, &text) {
            (Some(k), _) => k.clone().into_bytes(),
            (None, Some(t)) => wrap_text(t, submit),
            (None, None) => return true,
        };
        let sent = chunks(&bytes).iter().all(|c| self.io.type_into(key, c).is_ok());
        if let Some(p) = self.m.model_mut().pane_mut(key) {
            p.type_keys = None;
            if !held {
                p.prefill = None;
                p.prefill_submit = None;
                p.prefill_now = None;
                p.extra.remove("prefillAuto");
            }
        }
        sent
    }

    pub fn is_idle_for_prompt(p: &Pane) -> bool {
        p.prefill.as_deref().is_none_or(str::is_empty) && p.compact.as_ref().is_none_or(Value::is_null)
    }

    pub fn send(&mut self, t: &SessionTarget, text: &str) -> Result<String, Fail> {
        let out = self.m.mutate(self.io, |m| m.send_prompt(t, text));
        let key = match out {
            WsOut::Key(k) => k,
            WsOut::Busy { busy } => return Err(Fail::with("busy", vec![busy])),
            WsOut::Text(e) if e == "many" => return Err(Fail::with("many", self.status(&t.project, &t.nested))),
            WsOut::Text(e) => return Err(Fail::of(static_err(&e))),
            _ => return Err(Fail::of("unavailable")),
        };
        if self.deliver(&key) {
            Ok(key)
        } else {
            Err(Fail::of("unavailable"))
        }
    }

    pub fn send_all(&mut self, project: &str, nested: &[String], text: &str) -> Result<Vec<String>, Fail> {
        let candidates = self.status(project, nested);
        let mut sent = Vec::new();
        for k in &candidates {
            let Some(p) = self.pane(k) else { continue };
            if !Self::is_idle_for_prompt(p) {
                continue;
            }
            let Some(tid) = p.terminal_id.clone().filter(|t| !t.is_empty()) else { continue };
            let target = SessionTarget { project: project.to_owned(), nested: nested.to_vec(), terminal_id: Some(tid), ..SessionTarget::default() };
            if let Ok(key) = self.send(&target, text) {
                sent.push(key);
            }
        }
        if sent.is_empty() {
            Err(Fail::of(if candidates.is_empty() { "none" } else { "busy" }))
        } else {
            Ok(sent)
        }
    }

    pub fn press(&mut self, t: &SessionTarget, req: &KeyPress) -> Result<String, Fail> {
        let key = self.resolve(t)?;
        let p = self.pane(&key).ok_or(Fail::of("gone"))?.clone();
        let s = self.session_of(&p);
        let claude = p.preset_now() == "claude";
        let tid = p.terminal_id.clone().filter(|x| !x.is_empty());
        let (Some(bytes), Some(tid)) = (key_of(req), tid) else { return Err(Fail::of("state")) };
        if !keys_ready(req, s.as_ref(), claude, s.as_ref().and_then(|s| s.tool.as_deref())) {
            return Err(Fail::of("state"));
        }
        let target = SessionTarget { terminal_id: Some(tid), ..t.clone() };
        match self.m.mutate(self.io, |m| m.type_keys(&target, &bytes)) {
            WsOut::Key(k) => {
                if self.deliver(&k) {
                    Ok(k)
                } else {
                    Err(Fail::of("unavailable"))
                }
            }
            WsOut::Text(e) if e == "busy" => Err(Fail::with("busy", vec![key])),
            WsOut::Text(e) => Err(Fail::of(static_err(&e))),
            _ => Err(Fail::of("unavailable")),
        }
    }

    pub fn project_of(&self, p: &Pane) -> Option<String> {
        let m = self.m.model();
        let tab_proj = m.tab_of(&p.key).and_then(|i| m.tab_project_of(&m.tabs[i]));
        p.project.clone().filter(|s| !s.is_empty()).or(tab_proj).or_else(|| p.work_cwd().map(str::to_owned))
    }

    pub fn same_project(&self, p: &Pane, project: &str) -> bool {
        let root = dir_key(project);
        let inside = |d: Option<&str>| d.is_some_and(|d| !d.is_empty() && (dir_key(d) == root || dir_key(d).starts_with(&format!("{root}\\"))));
        inside(p.work_cwd()) || self.project_of(p).is_some_and(|m| dir_key(&m) == root)
    }

    pub fn is_busy(&self, p: &Pane) -> bool {
        p.is_term() && matches!(p.state, PaneState::Running | PaneState::Starting) && (p.preset_now() != "shell" || p.ran_command == Some(true) || self.session_of(p).is_some())
    }

    pub fn term_by_session(&self, session_id: &str) -> Option<Pane> {
        self.m.term_of_session(session_id).cloned()
    }
}

pub fn live(p: &Pane) -> bool {
    p.is_term() && matches!(p.state, PaneState::Running | PaneState::Starting)
}

fn static_err(e: &str) -> &'static str {
    match e {
        "none" => "none",
        "many" => "many",
        "gone" => "gone",
        "busy" => "busy",
        "state" => "state",
        _ => "unavailable",
    }
}

pub fn unique_names(list: &mut [Value]) {
    let name = |v: &Value| v["name"].as_str().unwrap_or("").to_owned();
    let names: Vec<String> = list.iter().map(name).collect();
    let mut seen: std::collections::HashMap<String, usize> = std::collections::HashMap::new();
    for (i, n) in names.iter().enumerate() {
        if names.iter().filter(|x| *x == n).count() < 2 {
            continue;
        }
        let c = seen.entry(n.clone()).or_insert(0);
        *c += 1;
        list[i]["name"] = json!(format!("{n} #{c}"));
    }
}
