use std::collections::{BTreeMap, BTreeSet};

use serde_json::{Map, Value};

use super::super::clean::{agent_id, clean_tab_name, cut, is_abs, is_preset, is_web, js_string, parse_job, sanitize_account, truthy, COMMAND_MAX, OPENED_BY_MAX};
use super::super::closed::{is_term_kind, view_of};
use super::super::layout::{clean_groups, is_layout, leaves, map_leaves, parse_layout, remove_leaf, LayoutNode};
use super::super::model::{Pane, PaneKind, PaneState, Tab};
use super::super::persist::{LastPane, LastWorkspace, LAST_KEY};
use super::place::AgentOpen;
use super::{project_key, WorkspaceModel, WsEnv, RECENT_LIMIT};

#[derive(Clone, Debug, Default, PartialEq)]
pub struct WsStorage {
    pub session: Option<String>,
    pub last: Option<String>,
    pub preset: Option<String>,
    pub recent: Option<String>,
}

fn kind_of(v: Option<&Value>) -> Result<Option<PaneKind>, ()> {
    match v {
        None => Ok(None),
        Some(Value::String(s)) => match s.as_str() {
            "term" => Ok(None),
            "browser" => Ok(Some(PaneKind::Browser)),
            "file" => Ok(Some(PaneKind::File)),
            "changes" => Ok(Some(PaneKind::Changes)),
            "log" => Ok(Some(PaneKind::Log)),
            "run" => Ok(Some(PaneKind::Run)),
            _ => Err(()),
        },
        Some(_) => Err(()),
    }
}

fn abs_of(v: Option<&Value>) -> Option<&str> {
    v.and_then(Value::as_str).filter(|s| is_abs(s))
}

pub(crate) fn clean_pane(v: &Value) -> Option<Map<String, Value>> {
    let o = v.as_object()?;
    if !o.get("key").is_some_and(Value::is_string) || !o.get("preset").and_then(Value::as_str).is_some_and(is_preset) {
        return None;
    }
    let kind = kind_of(o.get("kind")).ok()?;
    let mut out = o.clone();
    for k in ["kind", "url", "path", "line"] {
        out.remove(k);
    }
    match kind {
        None => {}
        Some(PaneKind::Browser) => {
            let url = o.get("url");
            let ok = match url {
                None => true,
                Some(Value::String(s)) => s.is_empty() || is_web(s) || is_abs(s),
                Some(_) => false,
            };
            if !ok {
                return None;
            }
            out.insert("kind".into(), "browser".into());
            out.insert("url".into(), url.cloned().unwrap_or_else(|| "".into()));
        }
        Some(PaneKind::File) => {
            let path = abs_of(o.get("path"))?;
            out.insert("kind".into(), "file".into());
            out.insert("path".into(), path.into());
            if let Some(n) = o.get("line").and_then(Value::as_f64).filter(|n| *n > 0.0) {
                out.insert("line".into(), Value::from(n.floor() as i64));
            }
        }
        Some(k) => {
            abs_of(o.get("cwd"))?;
            out.insert("kind".into(), serde_json::to_value(k).ok()?);
        }
    }
    match abs_of(o.get("project")) {
        Some(p) => out.insert("project".into(), p.into()),
        None => out.remove("project"),
    };
    Some(out)
}

fn set(o: &mut Map<String, Value>, k: &str, v: Option<String>) {
    match v {
        Some(s) => o.insert(k.into(), Value::String(s)),
        None => o.remove(k),
    };
}

fn zoom_of(t: &Map<String, Value>, root: &LayoutNode) -> Option<String> {
    let keys = leaves(root);
    t.get("zoom").and_then(Value::as_str).filter(|z| keys.len() > 1 && keys.iter().any(|k| k == z)).map(str::to_string)
}

fn extras(t: &Map<String, Value>) -> (Option<String>, Option<bool>) {
    (clean_tab_name(t.get("name")), (t.get("folded") == Some(&Value::Bool(true))).then_some(true))
}

fn is_term_map(o: &Map<String, Value>) -> bool {
    matches!(o.get("kind").and_then(Value::as_str), None | Some("term"))
}

struct Saved {
    panes: Vec<Pane>,
    tabs: Vec<Tab>,
    active: Option<Value>,
}

fn load_saved(text: Option<&str>) -> Saved {
    let empty = || Saved { panes: Vec::new(), tabs: Vec::new(), active: None };
    let Some(raw) = text.and_then(|t| serde_json::from_str::<Value>(t).ok()) else { return empty() };
    if !truthy(Some(&raw)) {
        return empty();
    }
    let bare = raw.is_array();
    let list = match &raw {
        Value::Array(a) => a.clone(),
        other => match other.get("panes") {
            None | Some(Value::Null) => Vec::new(),
            Some(Value::Array(a)) => a.clone(),
            Some(_) => return empty(),
        },
    };
    let mut panes: Vec<Pane> = Vec::new();
    for p in list.iter().filter_map(clean_pane) {
        let term = is_term_map(&p);
        let parked = p.get("parked") == Some(&Value::Bool(true));
        if term && !truthy(p.get("sessionId")) && !parked {
            continue;
        }
        let mut o = p.clone();
        let key = o.get("key").and_then(Value::as_str).unwrap_or("").to_string();
        let s = |k: &str| p.get(k).and_then(Value::as_str);
        set(&mut o, "resume", agent_id(s("resume")));
        set(&mut o, "agentSessionId", agent_id(s("agentSessionId")));
        let same = |k: &str| truthy(p.get(k)) && p.get(k) == p.get("agentSessionId");
        set(&mut o, "mintedSession", if same("mintedSession") { agent_id(s("mintedSession")) } else { None });
        set(&mut o, "untouchedSession", if same("untouchedSession") { agent_id(s("untouchedSession")) } else { None });
        match p.get("ranCommand") == Some(&Value::Bool(true)) {
            true => o.insert("ranCommand".into(), Value::Bool(true)),
            false => o.remove("ranCommand"),
        };
        set(&mut o, "command", s("command").map(|c| cut(c, COMMAND_MAX)));
        set(&mut o, "openedBy", s("openedBy").filter(|b| !b.is_empty() && *b != key).map(|b| cut(b, OPENED_BY_MAX)));
        let preset = s("preset").unwrap_or("");
        set(&mut o, "account", if term && preset != "shell" { sanitize_account(p.get("account")) } else { None });
        set(&mut o, "job", parse_job(p.get("job")));
        o.remove("parked");
        let state = if term && !truthy(p.get("sessionId")) && parked {
            "parked"
        } else if term {
            "starting"
        } else {
            "running"
        };
        o.insert("state".into(), state.into());
        if let Ok(pane) = serde_json::from_value::<Pane>(Value::Object(o)) {
            panes.push(pane);
        }
    }
    let known: BTreeSet<String> = panes.iter().map(|p| p.key.clone()).collect();
    let raw_tabs: Vec<Value> = if bare {
        panes.iter().map(|p| serde_json::json!({ "key": format!("t{}", p.key), "root": { "pane": p.key }, "focus": p.key })).collect()
    } else {
        match raw.get("tabs") {
            None | Some(Value::Null) => Vec::new(),
            Some(Value::Array(a)) => a.clone(),
            Some(_) => return empty(),
        }
    };
    let mut tabs: Vec<Tab> = Vec::new();
    for tv in &raw_tabs {
        let Some(t) = tv.as_object() else { continue };
        let Some(key) = t.get("key").and_then(Value::as_str) else { continue };
        let Some(raw_root) = t.get("root").filter(|r| is_layout(r)).and_then(parse_layout) else { continue };
        let mut root = Some(clean_groups(&raw_root));
        for k in leaves(&raw_root) {
            if !known.contains(&k) {
                root = root.and_then(|r| remove_leaf(&r, &k));
            }
        }
        let Some(root) = root else { continue };
        let left = leaves(&root);
        let zoom = zoom_of(t, &root);
        let focus = zoom.clone().or_else(|| t.get("focus").and_then(Value::as_str).filter(|f| left.iter().any(|k| k == f)).map(str::to_string)).unwrap_or_else(|| left[0].clone());
        let (name, folded) = extras(t);
        tabs.push(Tab { key: key.to_string(), root, focus, project: abs_of(t.get("project")).map(str::to_string), name, folded, zoom });
    }
    let placed: BTreeSet<String> = tabs.iter().flat_map(|t| leaves(&t.root)).collect();
    panes.retain(|p| placed.contains(&p.key));
    let active = if bare { None } else { raw.get("active").filter(|a| !a.is_null()).cloned() };
    Saved { panes, tabs, active }
}

pub(crate) fn load_last(text: Option<&str>) -> Option<LastWorkspace> {
    let raw: Value = serde_json::from_str(text?).ok()?;
    let panes_raw = raw.get("panes")?.as_array()?;
    let tabs_raw = raw.get("tabs")?.as_array()?;
    let mut panes: Vec<LastPane> = Vec::new();
    for mut o in panes_raw.iter().filter_map(clean_pane) {
        let home = abs_of(o.get("home")).filter(|h| o.get("cwd").and_then(Value::as_str) != Some(*h)).map(str::to_string);
        set(&mut o, "home", home);
        let job = parse_job(o.get("job"));
        set(&mut o, "job", job);
        if let Ok(p) = serde_json::from_value::<LastPane>(Value::Object(o)) {
            panes.push(p);
        }
    }
    let known: BTreeSet<String> = panes.iter().map(|p| p.key.clone()).collect();
    let listed: BTreeSet<&str> = panes_raw.iter().filter_map(|p| p.get("key").and_then(Value::as_str)).collect();
    let mut tabs: Vec<Tab> = Vec::new();
    for tv in tabs_raw {
        let Some(t) = tv.as_object() else { continue };
        let Some(raw_root) = t.get("root").filter(|r| is_layout(r)).and_then(parse_layout) else { continue };
        let lost: Vec<String> = leaves(&raw_root).into_iter().filter(|k| !known.contains(k)).collect();
        if !lost.iter().all(|k| listed.contains(k.as_str())) {
            continue;
        }
        let Some(root) = lost.iter().try_fold(clean_groups(&raw_root), |r, k| remove_leaf(&r, k)) else { continue };
        let zoom = zoom_of(t, &root);
        let (name, folded) = extras(t);
        let wanted = zoom.clone().unwrap_or_else(|| js_string(t.get("focus")));
        let focus = if lost.contains(&wanted) { leaves(&root)[0].clone() } else { wanted };
        tabs.push(Tab { key: js_string(t.get("key")), root, focus, project: abs_of(t.get("project")).map(str::to_string), name, folded, zoom });
    }
    let placed: BTreeSet<String> = tabs.iter().flat_map(|t| leaves(&t.root)).collect();
    panes.retain(|p| placed.contains(&p.key));
    if tabs.is_empty() {
        return None;
    }
    let at = match raw.get("at") {
        None | Some(Value::Null) => String::new(),
        v => js_string(v),
    };
    Some(LastWorkspace { at, panes, tabs })
}

fn load_recent(text: Option<&str>) -> Vec<String> {
    let Some(Value::Array(a)) = text.and_then(|t| serde_json::from_str::<Value>(t).ok()) else { return Vec::new() };
    a.iter().filter_map(|v| v.as_str().map(str::to_string)).take(RECENT_LIMIT).collect()
}

impl WorkspaceModel {
    pub fn load(storage: &WsStorage, env: WsEnv) -> WorkspaceModel {
        let mut m = WorkspaceModel::blank(env);
        let saved = load_saved(storage.session.as_deref());
        m.panes = saved.panes;
        m.tabs = saved.tabs;
        let active = saved.active.as_ref().and_then(Value::as_str).filter(|a| m.pane(a).is_some()).map(str::to_string);
        m.active_key = active.or_else(|| m.tabs.first().map(|t| t.focus.clone()));
        m.last = if m.panes.is_empty() { load_last(storage.last.as_deref()) } else { None };
        m.recent_dirs = load_recent(storage.recent.as_deref());
        m.preset = storage.preset.clone().filter(|p| is_preset(p)).unwrap_or_else(|| "claude".into());
        if let Some(ti) = m.active_key.clone().and_then(|k| m.tab_of(&k)) {
            if m.tabs[ti].zoom.is_some() && m.tabs[ti].zoom != m.active_key {
                m.tabs[ti].zoom = None;
            }
        }
        m.mark_clean();
        for ti in 0..m.tabs.len() {
            m.settle(ti);
        }
        m
    }

    pub fn reloaded(self, storage: &WsStorage) -> WorkspaceModel {
        WorkspaceModel::load(storage, self.env)
    }

    pub fn dismiss_last(&mut self) {
        self.last = None;
        self.write(LAST_KEY, "null".into());
    }

    pub fn restore_last(&mut self, run: Option<&BTreeSet<String>>, gone: Option<&BTreeSet<String>>) {
        let snap = self.last.take();
        self.write(LAST_KEY, "null".into());
        if let Some(snap) = snap {
            self.materialize(&snap, run, gone, None);
        }
    }

    pub fn reopen_interrupted(&mut self, snap: &LastWorkspace, commands: &BTreeMap<String, String>, gone: Option<&BTreeSet<String>>) {
        self.last = None;
        self.write(LAST_KEY, "null".into());
        self.materialize(snap, None, gone, Some(commands));
    }

    fn materialize(&mut self, snap: &LastWorkspace, run: Option<&BTreeSet<String>>, gone: Option<&BTreeSet<String>>, commands: Option<&BTreeMap<String, String>>) {
        let first_cwd = |tab: &Tab| -> Option<String> { leaves(&tab.root).first().and_then(|k| snap.panes.iter().find(|p| p.key == *k)).and_then(|p| p.cwd.clone()) };
        let mut sleeping: BTreeSet<String> = BTreeSet::new();
        if let Some(run) = run {
            for tab in &snap.tabs {
                let project = tab.project.clone().or_else(|| first_cwd(tab));
                if !run.contains(&project_key(project.as_deref())) {
                    sleeping.extend(leaves(&tab.root));
                }
            }
        }
        let mut keys: BTreeMap<String, String> = BTreeMap::new();
        for p in &snap.panes {
            let fill = |k: &str, m: &mut Self, project: &Option<String>, job: &Option<String>| {
                if let Some(pane) = m.pane_mut(k) {
                    if let Some(pr) = project.clone().filter(|s| !s.is_empty()) {
                        pane.project = Some(pr);
                    }
                    if let Some(j) = job.clone().filter(|s| !s.is_empty()) {
                        pane.job = Some(j);
                    }
                }
            };
            if !is_term_kind(p.kind) {
                let k = self.add_view(view_of(p.kind, p.url.as_deref(), p.path.as_deref(), p.line), p.cwd.clone());
                fill(&k, self, &p.project, &p.job);
                keys.insert(p.key.clone(), k);
                continue;
            }
            let command = commands.and_then(|c| c.get(&p.key)).filter(|c| !c.is_empty()).cloned();
            let moved = p.home.as_deref().filter(|h| !h.is_empty()).is_some() && p.cwd.as_deref().is_some_and(|c| !c.is_empty() && gone.is_some_and(|g| g.contains(c)));
            let cwd = if moved { p.home.clone() } else { p.cwd.clone() };
            let account = sanitize_account(p.account.as_ref().map(|a| Value::from(a.as_str())).as_ref());
            let k = self.add_pane(&p.preset, cwd, p.resume.as_deref(), AgentOpen { account: Some(account), prefill: command, ..AgentOpen::default() });
            fill(&k, self, &p.project, &p.job);
            if sleeping.contains(&p.key) {
                if let Some(pane) = self.pane_mut(&k) {
                    pane.state = PaneState::Parked;
                }
            }
            keys.insert(p.key.clone(), k);
        }
        let fresh = self.tabs.len();
        for tab in &snap.tabs {
            let zoom = tab.zoom.as_ref().filter(|z| !z.is_empty()).and_then(|z| keys.get(z)).cloned();
            let first = leaves(&tab.root).first().cloned().unwrap_or_default();
            let focus = zoom.clone().or_else(|| keys.get(&tab.focus).cloned()).or_else(|| keys.get(&first).cloned()).unwrap_or_default();
            let key = self.new_key('t');
            let root = map_leaves(&tab.root, &|k| keys.get(k).cloned().unwrap_or_default());
            let name = tab.name.as_deref().and_then(super::super::clean::clean_tab_name_str);
            self.tabs.push(Tab { key, root, focus, project: tab.project.clone().or_else(|| first_cwd(tab)), name, folded: (tab.folded == Some(true)).then_some(true), zoom });
        }
        for ti in fresh..self.tabs.len() {
            self.settle(ti);
        }
        self.active_key = self.tabs.first().map(|t| t.focus.clone());
    }
}
