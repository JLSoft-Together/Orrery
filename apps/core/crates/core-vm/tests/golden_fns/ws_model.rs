use std::collections::{BTreeMap, BTreeSet};

use core_vm::workspace::closed::ViewFields;
use core_vm::workspace::layout::{Edge, FocusDir, GroupMetaPatch, LayoutNode, Size, SplitDir};
use core_vm::workspace::persist::{LastWorkspace, LAST_KEY, PRESET_KEY, RECENT_KEY, STORAGE_KEY};
use core_vm::workspace::store::{
    AgentPick, OpenCaller, OpenLayout, PaneSpec, PendingAccount, PendingLaunch, Placement, SeqIds, SessionOpenInput, SessionTarget, ShowSpec, Source, WsTerminal,
};
use core_vm::workspace::undo::LayoutSnapshot;
use core_vm::workspace::{PaneKind, Tab, WorkspaceModel, WsAction, WsEnv, WsOut, WsStorage};
use serde::de::DeserializeOwned;
use serde_json::{json, Map, Value};

use super::support::{Env, Outcome};

const WS_NOW: f64 = 1_796_810_400_000.0;

fn undef(v: &Value) -> Value {
    match v {
        Value::Object(o) if o.len() == 1 && o.get("$undef") == Some(&Value::Bool(true)) => Value::Null,
        Value::Object(o) => Value::Object(o.iter().map(|(k, x)| (k.clone(), undef(x))).collect()),
        Value::Array(a) => Value::Array(a.iter().map(undef).collect()),
        _ => v.clone(),
    }
}

fn map_strings(v: &Value, f: &dyn Fn(&str) -> String) -> Value {
    match v {
        Value::String(s) => Value::String(f(s)),
        Value::Array(a) => Value::Array(a.iter().map(|x| map_strings(x, f)).collect()),
        Value::Object(o) => Value::Object(o.iter().map(|(k, x)| (f(k), map_strings(x, f))).collect()),
        _ => v.clone(),
    }
}

fn js_str(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        Value::Null => "null".into(),
        other => other.to_string(),
    }
}

fn pick(v: &Value) -> Value {
    match v {
        Value::Object(o) => o.get("paneKey").or_else(|| o.get("pane")).or_else(|| o.get("key")).cloned().unwrap_or(Value::Null),
        other => other.clone(),
    }
}

fn resolve(v: &Value, results: &[Value], m: &WorkspaceModel) -> Value {
    map_strings(v, &|s| {
        let Some(rest) = s.strip_prefix('$') else { return s.to_string() };
        let (num, path) = rest.split_once('.').map_or((rest, ""), |(a, b)| (a, b));
        let Ok(n) = num.parse::<usize>() else { return s.to_string() };
        let mut segs: Vec<&str> = if path.is_empty() { Vec::new() } else { path.split('.').collect() };
        let to_tab = segs.last() == Some(&"tab");
        if to_tab {
            segs.pop();
        }
        let mut cur = results.get(n).cloned().unwrap_or(Value::Null);
        for seg in &segs {
            cur = match &cur {
                Value::Array(a) => seg.parse::<usize>().ok().and_then(|i| a.get(i).cloned()).unwrap_or(Value::Null),
                Value::Object(o) => o.get(*seg).cloned().unwrap_or(Value::Null),
                _ => Value::Null,
            };
        }
        let key = js_str(&if segs.is_empty() { pick(&cur) } else { cur });
        if to_tab {
            m.tab_of(&key).map(|i| m.tabs[i].key.clone()).unwrap_or_default()
        } else {
            key
        }
    })
}

struct Args<'a>(&'a [Value]);

impl Args<'_> {
    fn v(&self, i: usize) -> &Value {
        self.0.get(i).unwrap_or(&Value::Null)
    }
    fn s(&self, i: usize) -> String {
        self.v(i).as_str().unwrap_or("").to_string()
    }
    fn o(&self, i: usize) -> Option<String> {
        self.v(i).as_str().map(str::to_string)
    }
    fn n(&self, i: usize) -> Option<f64> {
        self.v(i).as_f64()
    }
    fn b(&self, i: usize) -> bool {
        self.v(i).as_bool().unwrap_or(false)
    }
    fn t<T: DeserializeOwned>(&self, i: usize) -> Result<T, String> {
        serde_json::from_value(self.v(i).clone()).map_err(|e| format!("arg {i}: {e}"))
    }
    fn keys(&self, i: usize) -> Vec<String> {
        self.v(i).as_array().map(|a| a.iter().filter_map(|x| x.as_str().map(str::to_string)).collect()).unwrap_or_default()
    }
    fn field(&self, i: usize, k: &str) -> Option<&Value> {
        self.v(i).get(k).filter(|x| !x.is_null())
    }
    fn split(&self, i: usize) -> Result<Option<Placement>, String> {
        self.field(i, "split").map(|x| serde_json::from_value(x.clone()).map_err(|e| e.to_string())).transpose()
    }
    fn set(&self, i: usize) -> Option<BTreeSet<String>> {
        self.v(i).as_array().map(|a| a.iter().filter_map(|x| x.as_str().map(str::to_string)).collect())
    }
}

fn spec_of(v: &Value) -> Result<Option<PaneSpec>, String> {
    if v.is_null() {
        return Ok(None);
    }
    let kind = v.get("kind").and_then(Value::as_str).unwrap_or("");
    if kind == "term" {
        return Ok(Some(PaneSpec::Term { preset: v.get("preset").and_then(Value::as_str).unwrap_or("").into() }));
    }
    let k: PaneKind = serde_json::from_value(json!(kind)).map_err(|e| e.to_string())?;
    let line = v.get("line").and_then(Value::as_f64);
    Ok(Some(PaneSpec::View(ViewFields { kind: Some(k), url: v.get("url").and_then(Value::as_str).map(str::to_string), path: v.get("path").and_then(Value::as_str).map(str::to_string), line })))
}

fn caller_of(v: &Value, source: Source) -> OpenCaller {
    let live = v.get("live").and_then(Value::as_array).map(|a| a.iter().filter_map(|x| x.as_str().map(str::to_string)).collect()).unwrap_or_default();
    OpenCaller { source, setup_blocked: v.get("setupBlocked").and_then(Value::as_bool).unwrap_or(false), live_elsewhere: live }
}

fn edge(v: &Value) -> Result<Edge, String> {
    serde_json::from_value(v.clone()).map_err(|e| e.to_string())
}

fn dir(v: &Value) -> Result<FocusDir, String> {
    serde_json::from_value(v.clone()).map_err(|e| e.to_string())
}

fn patch_of(v: &Value) -> GroupMetaPatch {
    let o = v.as_object().cloned().unwrap_or_default();
    GroupMetaPatch {
        name: o.get("name").map(|x| x.as_str().map(str::to_string)),
        tone: o.get("tone").map(Value::as_f64),
        folded: o.get("folded").map(Value::as_bool),
    }
}

fn action(op: &str, a: &Args) -> Result<WsAction, String> {
    use WsAction as W;
    let tab = |i: usize| a.field(i, "tab").and_then(Value::as_bool).unwrap_or(false);
    Ok(match op {
        "open" => W::Open { preset: a.s(0), cwd: a.o(1), resume: a.o(2), tab: tab(3) },
        "launch" => W::Launch { preset: a.s(0), cwd: a.o(1), resume: a.o(2), tab: tab(3) },
        "openBrowser" => W::OpenBrowser { url: a.s(0), cwd: a.field(1, "cwd").and_then(Value::as_str).map(str::to_string), split: a.split(1)? },
        "openFile" => W::OpenFile { path: a.s(0), line: a.n(1), cwd: a.field(2, "cwd").and_then(Value::as_str).map(str::to_string), split: a.split(2)? },
        "openChanges" => W::OpenChanges {
            cwd: a.s(0),
            split: a.split(1)?,
            select: a.field(1, "select").and_then(Value::as_str).map(str::to_string),
            session: a.field(1, "session").and_then(Value::as_str).map(str::to_string),
        },
        "openLog" => W::OpenLog { cwd: a.s(0), split: a.split(1)?, select: a.field(1, "select").and_then(Value::as_str).map(str::to_string) },
        "openRun" => W::OpenRun { cwd: a.s(0), split: a.split(1)? },
        "autoOpenDevPreview" => W::AutoOpenDevPreview { from: a.s(0), url: a.s(1), cwd: a.o(2) },
        "runScript" => W::RunScript { dir: a.o(0), run: a.s(1), split: a.split(2)?, type_only: a.field(2, "typeOnly").and_then(Value::as_bool).unwrap_or(false) },
        "split" => W::Split {
            target: a.s(0),
            dir: a.t::<SplitDir>(1)?,
            spec: spec_of(a.v(2))?,
            cwd: a.field(3, "cwd").and_then(Value::as_str).map(str::to_string),
            resume: a.field(3, "resume").and_then(Value::as_str).map(str::to_string),
        },
        "openFromAgent" => {
            let input: SessionOpenInput = a.t(0)?;
            let source = if input.from.as_ref().and_then(Value::as_str).is_some_and(|f| !f.is_empty()) { Source::Mcp } else { Source::Url };
            W::OpenSession { input: Box::new(input), caller: caller_of(a.v(1), source) }
        }
        "openSession" => {
            let source: Source = serde_json::from_value(a.v(1).get("source").cloned().unwrap_or(Value::Null)).map_err(|e| e.to_string())?;
            W::OpenSession { input: Box::new(a.t(0)?), caller: caller_of(a.v(1), source) }
        }
        "showForAgent" => W::ShowForAgent { from: a.s(0), spec: a.t::<ShowSpec>(1)? },
        "handBack" => W::HandBack { from: a.s(0), prompt: a.s(1) },
        "sendPrompt" => W::SendPrompt { target: a.t::<SessionTarget>(0)?, prompt: a.s(1) },
        "typeKeys" => W::TypeKeys { target: a.t::<SessionTarget>(0)?, keys: a.s(1) },
        "resumeSession" => W::ResumeSession { preset: a.s(0), cwd: a.s(1), id: a.s(2) },
        "forkSession" => W::ForkSession { preset: a.s(0), cwd: a.s(1), source: a.s(2), title: a.o(3) },
        "openLayout" => W::OpenLayout(Box::new(a.t::<OpenLayout>(0)?)),
        "restoreLast" => W::RestoreLast { run: a.set(0), gone: a.set(1) },
        "reopenInterrupted" => W::ReopenInterrupted { snap: Box::new(a.t::<LastWorkspace>(0)?), commands: a.t::<Option<BTreeMap<String, String>>>(1)?.unwrap_or_default(), gone: a.set(2) },
        "dismissLast" => W::DismissLast,
        "wake" => W::Wake(a.keys(0)),
        "update" => W::Update { key: a.s(0), patch: a.v(1).as_object().cloned().unwrap_or_default() },
        "remove" => W::Remove(a.s(0)),
        "closeTab" => W::CloseTab(a.s(0)),
        "activate" => W::Activate(a.s(0)),
        "activateTab" => W::ActivateTab(a.s(0)),
        "cycleTab" => W::CycleTab { step: a.n(0).unwrap_or(0.0) as i64, scope: a.keys(1) },
        "moveFocus" => W::MoveFocus(dir(a.v(0))?),
        "nextAttention" => W::NextAttention,
        "requestClose" => {
            let busy = match a.v(1) {
                Value::Array(_) => a.keys(1),
                Value::Bool(true) => a.keys(0),
                _ => Vec::new(),
            };
            let record = a.field(2, "record").and_then(Value::as_bool) != Some(false);
            W::RequestClose { keys: a.keys(0), busy, record }
        }
        "confirmClose" => W::ConfirmClose,
        "cancelClose" => W::CancelClose,
        "recordClosed" => W::RecordClosed(a.keys(0)),
        "reopenClosed" => W::ReopenClosed,
        "toggleZoom" => W::ToggleZoom(a.s(0)),
        "clearZoom" => W::ClearZoom(a.s(0)),
        "setDirty" => W::SetDirty { key: a.s(0), dirty: a.b(1) },
        "movePane" => W::MovePane { src: a.s(0), target: a.s(1), edge: edge(a.v(2))? },
        "swapPanes" => W::SwapPanes { a: a.s(0), b: a.s(1) },
        "swapWith" => W::SwapWith(dir(a.v(0))?),
        "mergeTab" => W::MergeTab { tab: a.s(0), target: a.s(1), edge: edge(a.v(2))? },
        "detachPane" => W::DetachPane(a.s(0)),
        "setJob" => W::SetJob { key: a.s(0), raw: a.s(1) },
        "renameTab" => W::RenameTab { tab: a.s(0), name: a.s(1) },
        "moveTab" => W::MoveTab { tab: a.s(0), to: a.n(1).unwrap_or(0.0) as i64 },
        "setFolded" => W::SetFolded { tab: a.s(0), folded: a.b(1) },
        "ungroup" => W::Ungroup(a.s(0)),
        "movePaneToTab" => W::MovePaneToTab { pane: a.s(0), tab: a.s(1) },
        "groupPanes" => W::GroupPanes(a.keys(0)),
        "ungroupPanes" => W::UngroupPanes(a.keys(0)),
        "bringProject" => W::BringProject { tabs: a.keys(0), dir: a.o(1), target: a.s(2), edge: edge(a.v(3))? },
        "setGroupMeta" => W::SetGroupMeta { tab: a.s(0), project: a.s(1), patch: patch_of(a.v(2)) },
        "focusGroup" => W::FocusGroup(dir(a.v(0))?),
        "shiftGroup" => W::ShiftGroup(dir(a.v(0))?),
        "groupToTab" => W::GroupToTab { tab: a.s(0), project: a.s(1) },
        "moveGroup" => W::MoveGroup { tab: a.s(0), project: a.s(1), near: a.s(2), edge: edge(a.v(3))? },
        "setRatio" => W::SetRatio { tab: a.s(0), path: a.s(1), ratio: a.n(2).unwrap_or(f64::NAN) },
        "setLayout" => W::SetLayout { tab: a.s(0), root: Box::new(a.t::<LayoutNode>(1)?) },
        "restoreLayout" => W::RestoreLayout(Box::new(LayoutSnapshot {
            tabs: serde_json::from_value::<Vec<Tab>>(a.v(0).get("tabs").cloned().unwrap_or(json!([]))).map_err(|e| e.to_string())?,
            projects: serde_json::from_value(a.v(0).get("projects").cloned().unwrap_or(json!({}))).map_err(|e| e.to_string())?,
            active: a.v(0).get("active").and_then(Value::as_str).map(str::to_string),
            sig: String::new(),
        })),
        "remember" => W::Remember(a.s(0)),
        "forget" => W::Forget(a.s(0)),
        "canvas" => W::SetCanvas(Size { w: a.n(0).unwrap_or(0.0), h: a.n(1).unwrap_or(0.0) }),
        "clock" => W::SetNow(a.n(0).unwrap_or(0.0)),
        "terminals" => W::SetTerminals(a.t::<Vec<WsTerminal>>(0)?),
        "set" => match a.s(0).as_str() {
            "pendingLaunch" => W::SetPendingLaunch(a.t::<Option<PendingLaunch>>(1)?),
            "pendingAccount" => W::SetPendingAccount(a.t::<Option<PendingAccount>>(1)?),
            "pendingName" => W::SetPendingName(a.o(1)),
            "preset" => W::SetPreset(a.s(1)),
            other => return Err(format!("set {other}")),
        },
        other => return Err(format!("unknown op {other}")),
    })
}

fn query(op: &str, a: &Args, m: &WorkspaceModel) -> Option<Value> {
    Some(match op {
        "tabOf" => m.tab_of(&a.s(0)).map_or(Value::Null, |i| json!(m.tabs[i].key)),
        "canDock" => json!(m.can_dock(&a.s(0), &a.s(1))),
        "groupKeys" => json!(m.group_keys(&a.s(0), &a.s(1))),
        "sessionLive" => json!(m.session_live(&a.s(0))),
        "sessionPanes" => json!(m.session_panes(&a.s(0), &a.keys(1))),
        "resolveTarget" => json!(m.resolve_target(&a.t::<SessionTarget>(0).ok()?).unwrap_or_else(|e| e.to_string())),
        "resolveAgentPane" => match m.resolve_agent_pane(&a.s(0)) {
            AgentPick::Pane { pane } => json!({ "pane": pane }),
            AgentPick::Choices { choices } => json!({ "choices": choices }),
        },
        _ => return None,
    })
}

#[derive(Default)]
struct Store {
    session: Option<String>,
    last: Option<String>,
    preset: Option<String>,
    recent: Option<String>,
}

impl Store {
    fn apply(&mut self, writes: Vec<(String, String)>) {
        for (k, v) in writes {
            match k.as_str() {
                STORAGE_KEY => self.session = Some(v),
                LAST_KEY => self.last = Some(v),
                PRESET_KEY => self.preset = Some(v),
                RECENT_KEY => self.recent = Some(v),
                _ => {}
            }
        }
    }

    fn view(&self) -> WsStorage {
        WsStorage { session: self.session.clone(), last: self.last.clone(), preset: self.preset.clone(), recent: self.recent.clone() }
    }
}

fn stored(text: &Option<String>) -> Value {
    let Some(v) = text.as_deref().and_then(|t| serde_json::from_str::<Value>(t).ok()) else { return Value::Null };
    match v {
        Value::Object(mut o) if o.contains_key("at") => {
            o.remove("at");
            Value::Object(o)
        }
        other => other,
    }
}

fn raw_text(v: Option<&Value>) -> Option<String> {
    match v {
        None => None,
        Some(Value::String(s)) => Some(s.clone()),
        Some(other) => Some(other.to_string()),
    }
}

fn state(m: &WorkspaceModel) -> Result<Value, String> {
    let v = |x: Result<Value, serde_json::Error>| x.map_err(|e| e.to_string());
    let mut o = Map::new();
    o.insert("panes".into(), v(serde_json::to_value(&m.panes))?);
    o.insert("tabs".into(), v(serde_json::to_value(&m.tabs))?);
    o.insert("activeKey".into(), json!(m.active_key));
    o.insert("pendingClose".into(), json!(m.pending_close));
    o.insert("closedStack".into(), v(serde_json::to_value(&m.closed_stack))?);
    o.insert("recentDirs".into(), json!(m.recent_dirs));
    o.insert("preset".into(), json!(m.preset));
    o.insert("last".into(), v(serde_json::to_value(&m.last))?);
    o.insert("pendingLaunch".into(), v(serde_json::to_value(&m.pending_launch))?);
    o.insert("pendingAccount".into(), v(serde_json::to_value(&m.pending_account))?);
    o.insert("pendingName".into(), json!(m.pending_name));
    Ok(Value::Object(o))
}

fn run(input: &Value) -> Result<Value, String> {
    let input = undef(input);
    let mut store = Store { session: raw_text(input.get("session")), last: raw_text(input.get("last")), preset: input.get("preset").and_then(Value::as_str).map(str::to_string), recent: raw_text(input.get("recent")) };
    let canvas = input.get("canvas").map_or(Size { w: 0.0, h: 0.0 }, |c| Size { w: c["w"].as_f64().unwrap_or(0.0), h: c["h"].as_f64().unwrap_or(0.0) });
    let env = WsEnv {
        ids: Box::new(SeqIds { stamp: Some("~".into()), seq: 0, uuids: 0 }),
        now: input.get("now").and_then(Value::as_f64).unwrap_or(WS_NOW),
        canvas,
        ..WsEnv::default()
    };
    let mut m = WorkspaceModel::load(&store.view(), env);
    let mut results: Vec<Value> = Vec::new();
    let steps = input.get("steps").and_then(Value::as_array).cloned().unwrap_or_default();
    for step in &steps {
        let op = step.get("op").and_then(Value::as_str).unwrap_or("");
        let raw = resolve(step.get("args").unwrap_or(&json!([])), &results, &m);
        let list = raw.as_array().cloned().unwrap_or_default();
        let a = Args(&list);
        let out = match op {
            "persist" => {
                m.persist("");
                store.apply(m.take_writes());
                json!({ "saved": stored(&store.session), "last": stored(&store.last) })
            }
            "reload" => {
                store.apply(m.take_writes());
                m = m.reloaded(&store.view());
                Value::Null
            }
            "clearSession" => {
                store.session = None;
                Value::Null
            }
            "namer" => {
                m.closed_namer = if a.b(0) { Some(Box::new(|p| format!("name:{}", p.preset))) } else { None };
                Value::Null
            }
            _ => match query(op, &a, &m) {
                Some(v) => v,
                None => {
                    let ch = m.dispatch(action(op, &a)?);
                    store.apply(ch.writes);
                    match ch.out {
                        WsOut::None => Value::Null,
                        other => serde_json::to_value(other).map_err(|e| e.to_string())?,
                    }
                }
            },
        };
        results.push(out);
    }
    Ok(json!({ "results": results, "state": state(&m)? }))
}

pub fn scenario(f: &str, args: &[Value], _env: &Env) -> Outcome {
    if f != "wsScenario" {
        return None;
    }
    Some(run(args.first().unwrap_or(&Value::Null)))
}
