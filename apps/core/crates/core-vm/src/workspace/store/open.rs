use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::super::clean::{can_fork, clean_pane_prompt, dir_of_path, fork_name, is_abs, is_agent_session_id, is_preset, same_dir, within, PANE_LIVE_MAX};
use super::super::closed::ViewFields;
use super::super::layout::{dock_spot, group_of, leaf, split_leaf, Edge, SplitDir, MIN_PANE};
use super::super::model::{PaneKind, PaneState};
use super::action::OpenResult;
use super::place::{size_ok, AgentOpen};
use super::WorkspaceModel;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Placement {
    pub key: String,
    pub dir: SplitDir,
}

#[derive(Clone, Debug, PartialEq)]
pub enum PaneSpec {
    Term { preset: String },
    View(ViewFields),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Source {
    Menu,
    Palette,
    Mcp,
    Url,
    Telegram,
    Restore,
    Phone,
}

struct Policy {
    submit: bool,
    limit: bool,
    dock: bool,
    ask_submit: bool,
}

fn policy(s: Source) -> Policy {
    let p = |submit, limit, dock, ask_submit| Policy { submit, limit, dock, ask_submit };
    match s {
        Source::Menu | Source::Palette | Source::Restore => p(false, false, false, false),
        Source::Mcp => p(false, true, true, true),
        Source::Url => p(false, true, false, false),
        Source::Telegram => p(true, true, false, false),
        Source::Phone => p(false, true, false, true),
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SessionOpenInput {
    pub preset: Value,
    pub cwd: Option<Value>,
    pub resume: Option<Value>,
    pub prompt: Option<Value>,
    pub submit: Option<Value>,
    pub from: Option<Value>,
    pub id: Option<Value>,
    pub tab: Option<Value>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct OpenCaller {
    pub source: Source,
    pub setup_blocked: bool,
    pub live_elsewhere: Vec<String>,
}

fn text(v: Option<&Value>) -> Option<&str> {
    v.and_then(Value::as_str)
}

pub(crate) fn view(kind: PaneKind) -> ViewFields {
    ViewFields { kind: Some(kind), ..ViewFields::default() }
}

impl WorkspaceModel {
    pub(crate) fn preset_enabled(&self, preset: &str) -> bool {
        preset != "deepseek" || self.env.deepseek.enabled
    }

    pub(crate) fn gate(&self, preset: &str) -> bool {
        preset == "deepseek" && !self.env.deepseek.ready
    }

    pub fn open(&mut self, preset: &str, cwd: Option<&str>, resume: Option<&str>, own_tab: bool) -> String {
        let input = SessionOpenInput {
            preset: Value::from(preset),
            cwd: cwd.map(Value::from),
            resume: resume.map(Value::from),
            tab: own_tab.then_some(Value::Bool(true)),
            ..SessionOpenInput::default()
        };
        match self.open_session(&input, &OpenCaller { source: Source::Restore, setup_blocked: false, live_elsewhere: Vec::new() }) {
            OpenResult::Ok { pane_key, .. } => pane_key,
            OpenResult::Err { .. } => {
                let key = self.add_pane(preset, cwd.map(str::to_string), resume, AgentOpen::default());
                self.join_project(&key, own_tab)
            }
        }
    }

    pub fn launch(&mut self, preset: &str, cwd: Option<&str>, resume: Option<&str>, own_tab: bool) -> Option<String> {
        let plan = self.pending_launch.take();
        let acct = self.pending_account.take();
        let name = self.pending_name.take();
        let input = SessionOpenInput {
            preset: Value::from(preset),
            cwd: cwd.map(Value::from),
            resume: resume.map(Value::from),
            tab: own_tab.then_some(Value::Bool(true)),
            ..SessionOpenInput::default()
        };
        let OpenResult::Ok { pane_key, .. } = self.open_session(&input, &OpenCaller { source: Source::Menu, setup_blocked: false, live_elsewhere: Vec::new() }) else { return None };
        let fresh = resume.is_none_or(str::is_empty);
        let provider = preset == "claude" || preset == "codex";
        let pane = self.pane_mut(&pane_key)?;
        if let Some(n) = name.filter(|n| !n.is_empty() && preset == "claude" && fresh) {
            pane.session_name = Some(n);
        }
        if let Some(a) = acct.filter(|a| a.agent == preset && fresh && provider) {
            pane.account = a.account;
        }
        if let Some(p) = plan.filter(|p| p.agent == preset && fresh && preset != "shell") {
            if let Some(o) = p.options.filter(|o| !o.is_null()) {
                pane.launch = Some(o);
            }
            if let Some(prompt) = p.prompt.filter(|s| !s.is_empty()) {
                if pane.prefill.as_deref().is_none_or(str::is_empty) {
                    pane.prefill = clean_pane_prompt(&prompt);
                }
            }
        }
        Some(pane_key)
    }

    pub fn open_session(&mut self, input: &SessionOpenInput, caller: &OpenCaller) -> OpenResult {
        let pol = policy(caller.source);
        let preset = input.preset.as_str().unwrap_or("").to_string();
        if !is_preset(&preset) || !self.preset_enabled(&preset) {
            return OpenResult::fail("preset");
        }
        let blocked = if matches!(caller.source, Source::Menu | Source::Palette) { self.gate(&preset) } else { caller.setup_blocked };
        if preset == "deepseek" && blocked {
            return OpenResult::fail("setup");
        }
        let cwd_v = input.cwd.as_ref().filter(|v| !v.is_null());
        let bad_cwd = if pol.limit { cwd_v.and_then(Value::as_str).is_none_or(|c| crate::js::js_trim(c).is_empty()) } else { cwd_v.is_some_and(|v| !v.is_string()) };
        if bad_cwd {
            return OpenResult::fail("cwd");
        }
        let cwd = cwd_v.and_then(Value::as_str).map(str::to_string);
        let resume = match input.resume.as_ref().filter(|v| !v.is_null()) {
            None => None,
            Some(Value::String(s)) if s.is_empty() => None,
            Some(Value::String(s)) if preset != "shell" && is_agent_session_id(s) => Some(s.clone()),
            Some(_) => return OpenResult::fail("resume"),
        };
        if let Some(id) = &resume {
            if let Some(key) = self.panes.iter().find(|p| self.holds_session(p, id)).map(|p| p.key.clone()) {
                self.activate(&key);
                return OpenResult::ok(key);
            }
            if self.session_live(id) || caller.live_elsewhere.contains(id) {
                return OpenResult::fail("live");
            }
        }
        if pol.limit && self.panes.iter().filter(|p| p.is_term() && matches!(p.state, PaneState::Running | PaneState::Starting)).count() >= PANE_LIVE_MAX {
            return OpenResult::fail("limit");
        }
        let from = text(input.from.as_ref())
            .filter(|f| pol.dock && !f.is_empty())
            .and_then(|f| self.panes.iter().find(|p| p.is_term() && p.session_id.as_deref() == Some(f)))
            .map(|p| p.key.clone());
        let prompt = if preset == "shell" { None } else { text(input.prompt.as_ref()).and_then(clean_pane_prompt) };
        let submit = input.submit.as_ref();
        let wants = if pol.submit { submit != Some(&Value::Bool(false)) } else { pol.ask_submit && submit == Some(&Value::Bool(true)) };
        let extra = AgentOpen {
            open_ticket: text(input.id.as_ref()).filter(|s| !s.is_empty()).map(str::to_string),
            prefill_submit: prompt.is_some() && wants,
            prefill: prompt,
            opened_by: from.clone(),
            account: None,
        };
        let key = self.add_pane(&preset, cwd.clone(), resume.as_deref(), extra);
        let from_tab = from.as_deref().and_then(|f| self.tab_of(f));
        let (Some(from), Some(ti)) = (from, from_tab) else {
            let own = crate::workspace::clean::truthy(input.tab.as_ref());
            return OpenResult::ok(self.join_project(&key, own));
        };
        let size = self.env.canvas;
        let spot = if size_ok(size) { dock_spot(&self.tabs[ti].root, Some(&from), size, MIN_PANE) } else { None };
        match spot {
            Some(spot) => {
                if !self.dock_near(ti, &key, Some(&from), cwd.as_deref()) {
                    let edge = if spot.dir == SplitDir::Col { Edge::Bottom } else { Edge::Right };
                    self.attach(ti, &leaf(&key), cwd.as_deref().unwrap_or(""), &from, edge);
                }
                self.unzoom(ti);
            }
            None => {
                let project = self.tab_project_of(&self.tabs[ti]).or(cwd);
                self.push_tab(&key, project);
            }
        }
        OpenResult::ok(key)
    }

    pub fn open_browser(&mut self, url: &str, cwd: Option<&str>, split: Option<&Placement>) -> String {
        let same = (!url.is_empty())
            .then(|| self.panes.iter().find(|p| p.kind == Some(PaneKind::Browser) && (p.url.as_deref() == Some(url) || (is_abs(url) && same_dir(p.url.as_deref(), Some(url))))))
            .flatten()
            .map(|p| p.key.clone());
        if let Some(k) = same {
            self.activate(&k);
            return k;
        }
        let key = self.add_view(ViewFields { url: Some(url.to_string()), ..view(PaneKind::Browser) }, cwd.map(str::to_string));
        self.place_new(&key, split);
        key
    }

    pub fn auto_open_dev_preview(&mut self, from: &str, url: &str, cwd: Option<&str>) -> Option<String> {
        let ti = self.tab_of(from)?;
        let tab_key = self.tabs[ti].key.clone();
        let seen = self.dev_opened.entry(tab_key.clone()).or_default();
        if seen.iter().any(|u| u == url) {
            return None;
        }
        seen.push(url.to_string());
        let prev_active = self.active_key.clone();
        let prev_focus = self.tabs[ti].focus.clone();
        let key = self.open_browser(url, cwd, Some(&Placement { key: from.to_string(), dir: SplitDir::Row }));
        if let Some(prev) = prev_active.filter(|k| self.pane(k).is_some()) {
            if let Some(ti) = self.tab_index(&tab_key) {
                self.tabs[ti].focus = prev_focus;
            }
            self.activate(&prev);
        }
        Some(key)
    }

    pub fn open_file(&mut self, path: &str, line: Option<f64>, cwd: Option<&str>, split: Option<&Placement>) -> String {
        if let Some(k) = self.panes.iter().find(|p| p.kind == Some(PaneKind::File) && same_dir(p.path.as_deref(), Some(path))).map(|p| p.key.clone()) {
            if let Some(p) = self.pane_mut(&k) {
                p.line = line;
            }
            self.activate(&k);
            return k;
        }
        let dir = cwd.map(str::to_string).unwrap_or_else(|| dir_of_path(path));
        let key = self.add_view(ViewFields { path: Some(path.to_string()), line, ..view(PaneKind::File) }, Some(dir));
        self.place_new(&key, split);
        key
    }

    fn repo_view(&mut self, kind: PaneKind, cwd: &str, split: Option<&Placement>, select: Option<&str>, session: Option<&str>) -> String {
        let same = self
            .panes
            .iter()
            .find(|p| p.kind == Some(kind) && (same_dir(p.cwd.as_deref(), Some(cwd)) || (kind != PaneKind::Run && same_dir(p.root.as_deref(), Some(cwd)))))
            .map(|p| p.key.clone());
        let select = select.filter(|s| !s.is_empty()).map(str::to_string);
        let session = session.filter(|s| !s.is_empty()).map(str::to_string);
        let found = same.is_some();
        let key = match same {
            Some(k) => k,
            None => self.add_view(view(kind), Some(cwd.to_string())),
        };
        if let Some(p) = self.pane_mut(&key) {
            if select.is_some() {
                p.select = select;
            }
            if session.is_some() {
                p.session_filter = session;
            }
        }
        if found {
            self.activate(&key);
        } else {
            self.place_new(&key, split);
        }
        key
    }

    pub fn open_changes(&mut self, cwd: &str, split: Option<&Placement>, select: Option<&str>, session: Option<&str>) -> String {
        self.repo_view(PaneKind::Changes, cwd, split, select, session)
    }

    pub fn open_log(&mut self, cwd: &str, split: Option<&Placement>, select: Option<&str>) -> String {
        self.repo_view(PaneKind::Log, cwd, split, select, None)
    }

    pub fn open_run(&mut self, cwd: &str, split: Option<&Placement>) -> String {
        self.repo_view(PaneKind::Run, cwd, split, None, None)
    }

    pub fn split(&mut self, target: &str, dir: SplitDir, spec: Option<&PaneSpec>, cwd: Option<&str>, resume: Option<&str>) -> Option<String> {
        let ti = self.tab_of(target)?;
        let t = self.pane(target)?;
        let chosen = spec.cloned().unwrap_or_else(|| PaneSpec::Term { preset: if t.is_term() { t.preset.clone() } else { self.preset.clone() } });
        if let PaneSpec::Term { preset } = &chosen {
            if !self.preset_enabled(preset) || self.gate(preset) {
                return None;
            }
        }
        if let Some(id) = resume.filter(|r| !r.is_empty()) {
            if let Some(k) = self.panes.iter().find(|p| self.holds_session(p, id)).map(|p| p.key.clone()) {
                self.activate(&k);
                return Some(k);
            }
        }
        let start = cwd.map(str::to_string).or_else(|| t.work_cwd().map(str::to_string));
        let key = match (&chosen, resume.filter(|r| !r.is_empty())) {
            (PaneSpec::Term { preset }, Some(r)) => {
                let preset = preset.clone();
                self.add_pane(&preset, start, Some(r), AgentOpen::default())
            }
            _ => self.add_spec(&chosen, start),
        };
        let picked = cwd.filter(|c| !c.is_empty());
        if let Some(c) = picked {
            self.remember(c);
        }
        let group = group_of(&self.tabs[ti].root, target).unwrap_or_else(|| self.home_of(ti));
        match picked {
            Some(c) if group.is_empty() || !within(c, &group) => {
                let edge = if dir == SplitDir::Row { Edge::Right } else { Edge::Bottom };
                self.attach(ti, &leaf(&key), c, target, edge);
            }
            _ => {
                self.tabs[ti].root = split_leaf(&self.tabs[ti].root, target, &key, dir);
                self.settle(ti);
            }
        }
        self.tabs[ti].focus = key.clone();
        self.unzoom(ti);
        self.activate(&key);
        Some(key)
    }

    pub fn resume_session(&mut self, preset: &str, cwd: &str, id: &str) -> String {
        let open = self.panes.iter().find(|p| p.agent_session_id.as_deref() == Some(id) && matches!(p.state, PaneState::Running | PaneState::Starting)).map(|p| p.key.clone());
        if let Some(k) = open {
            self.activate(&k);
            return k;
        }
        self.open(preset, Some(cwd), Some(id), false)
    }

    pub fn fork_session(&mut self, preset: &str, cwd: &str, source: &str, title: Option<&str>) -> Option<String> {
        if !can_fork(preset, Some(source)) || !self.preset_enabled(preset) {
            return None;
        }
        let key = self.add_pane(preset, Some(cwd.to_string()), Some(source), AgentOpen::default());
        self.join_project(&key, false);
        let minted = (preset == "claude").then(|| self.env.ids.uuid());
        let name = fork_name(title);
        let pane = self.pane_mut(&key)?;
        pane.fork = Some(true);
        pane.agent_session_id = minted.clone();
        pane.minted_session = minted;
        if let Some(n) = name.filter(|_| preset == "claude") {
            pane.session_name = Some(n);
        }
        Some(key)
    }

    pub fn run_script(&mut self, dir: Option<&str>, run: &str, split: Option<&Placement>, type_only: bool) -> String {
        let key = self.add_pane("shell", dir.map(str::to_string), None, AgentOpen::default());
        if let Some(p) = self.pane_mut(&key) {
            p.command = Some(run.to_string());
            p.pending_command = Some(run.to_string());
            if type_only {
                p.pending_type_only = Some(true);
            }
        }
        self.place_new(&key, split);
        key
    }
}
