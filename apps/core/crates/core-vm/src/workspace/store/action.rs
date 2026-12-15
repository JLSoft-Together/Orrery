use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use super::super::closed::ClosedEntry;
use super::super::layout::{Edge, FocusDir, GroupMetaPatch, LayoutNode, Size, SplitDir};
use super::super::persist::LastWorkspace;
use super::super::undo::LayoutSnapshot;
use super::agent::{SessionTarget, ShowSpec};
use super::layout_open::OpenLayout;
use super::open::{OpenCaller, PaneSpec, Placement, SessionOpenInput};
use super::{PendingAccount, PendingLaunch, WorkspaceModel, WsTerminal};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum OpenResult {
    Ok {
        ok: bool,
        #[serde(rename = "paneKey")]
        pane_key: String,
    },
    Err {
        ok: bool,
        error: String,
    },
}

impl OpenResult {
    pub fn ok(pane_key: String) -> OpenResult {
        OpenResult::Ok { ok: true, pane_key }
    }

    pub fn fail(error: &str) -> OpenResult {
        OpenResult::Err { ok: false, error: error.to_string() }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ShownPane {
    #[serde(rename = "paneKey")]
    pub pane_key: String,
    pub reused: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Reopened {
    pub keys: Vec<String>,
    pub from: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum AgentPick {
    Pane { pane: String },
    Choices { choices: Vec<String> },
}

#[derive(Clone, Debug, Default, PartialEq, Serialize)]
#[serde(untagged)]
pub enum WsOut {
    #[default]
    None,
    Key(String),
    Text(String),
    Bool(bool),
    Count(usize),
    Keys(Vec<String>),
    Open(OpenResult),
    Shown(ShownPane),
    Busy { busy: String },
    Reopened(Reopened),
    Closed(Box<ClosedEntry>),
    Agent(AgentPick),
}

impl WsOut {
    fn key(k: Option<String>) -> WsOut {
        k.map_or(WsOut::None, WsOut::Key)
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct WsChanges {
    pub out: WsOut,
    pub dirty: bool,
    pub wake: Vec<String>,
    pub writes: Vec<(String, String)>,
}

pub enum WsAction {
    Open { preset: String, cwd: Option<String>, resume: Option<String>, tab: bool },
    Launch { preset: String, cwd: Option<String>, resume: Option<String>, tab: bool },
    OpenSession { input: Box<SessionOpenInput>, caller: OpenCaller },
    ShowForAgent { from: String, spec: ShowSpec },
    HandBack { from: String, prompt: String },
    SendPrompt { target: SessionTarget, prompt: String },
    TypeKeys { target: SessionTarget, keys: String },
    InsertInto { pane_key: String, text: String },
    InsertImage(String),
    RequestSearch { query: Value, root: Option<String> },
    Touch { key: String, at: f64 },
    GiveUpTyped(String),
    RequestRestart(String),
    DeliverDeferred(String),
    LaunchShellWith { cwd: String, keys: String },
    OpenBrowser { url: String, cwd: Option<String>, split: Option<Placement> },
    AutoOpenDevPreview { from: String, url: String, cwd: Option<String> },
    OpenFile { path: String, line: Option<f64>, cwd: Option<String>, split: Option<Placement> },
    OpenChanges { cwd: String, split: Option<Placement>, select: Option<String>, session: Option<String> },
    OpenLog { cwd: String, split: Option<Placement>, select: Option<String> },
    OpenRun { cwd: String, split: Option<Placement> },
    RunScript { dir: Option<String>, run: String, split: Option<Placement>, type_only: bool },
    Split { target: String, dir: SplitDir, spec: Option<PaneSpec>, cwd: Option<String>, resume: Option<String> },
    ResumeSession { preset: String, cwd: String, id: String },
    ForkSession { preset: String, cwd: String, source: String, title: Option<String> },
    OpenLayout(Box<OpenLayout>),
    RestoreLast { run: Option<BTreeSet<String>>, gone: Option<BTreeSet<String>> },
    ReopenInterrupted { snap: Box<LastWorkspace>, commands: BTreeMap<String, String>, gone: Option<BTreeSet<String>> },
    DismissLast,
    Wake(Vec<String>),
    Update { key: String, patch: Map<String, Value> },
    Remove(String),
    CloseTab(String),
    Activate(String),
    ActivateTab(String),
    CycleTab { step: i64, scope: Vec<String> },
    MoveFocus(FocusDir),
    NextAttention,
    RequestClose { keys: Vec<String>, busy: Vec<String>, record: bool },
    ConfirmClose,
    CancelClose,
    RecordClosed(Vec<String>),
    ReopenClosed,
    ToggleZoom(String),
    ClearZoom(String),
    SetDirty { key: String, dirty: bool },
    MovePane { src: String, target: String, edge: Edge },
    SwapPanes { a: String, b: String },
    SwapWith(FocusDir),
    MergeTab { tab: String, target: String, edge: Edge },
    DetachPane(String),
    SetJob { key: String, raw: String },
    RenameTab { tab: String, name: String },
    MoveTab { tab: String, to: i64 },
    SetFolded { tab: String, folded: bool },
    Ungroup(String),
    MovePaneToTab { pane: String, tab: String },
    GroupPanes(Vec<String>),
    UngroupPanes(Vec<String>),
    BringProject { tabs: Vec<String>, dir: Option<String>, target: String, edge: Edge },
    SetGroupMeta { tab: String, project: String, patch: GroupMetaPatch },
    FocusGroup(FocusDir),
    ShiftGroup(FocusDir),
    GroupToTab { tab: String, project: String },
    MoveGroup { tab: String, project: String, near: String, edge: Edge },
    SetRatio { tab: String, path: String, ratio: f64 },
    SetLayout { tab: String, root: Box<LayoutNode> },
    RestoreLayout(Box<LayoutSnapshot>),
    Remember(String),
    Forget(String),
    SetCanvas(Size),
    SetPreset(String),
    SetPendingLaunch(Option<PendingLaunch>),
    SetPendingAccount(Option<PendingAccount>),
    SetPendingName(Option<String>),
    SetTerminals(Vec<WsTerminal>),
    SetNow(f64),
}

impl WorkspaceModel {
    pub fn dispatch(&mut self, a: WsAction) -> WsChanges {
        let out = self.apply(a);
        WsChanges { out, dirty: self.changed(), wake: std::mem::take(&mut self.wakes), writes: std::mem::take(&mut self.writes) }
    }

    pub fn take_writes(&mut self) -> Vec<(String, String)> {
        std::mem::take(&mut self.writes)
    }

    fn apply(&mut self, a: WsAction) -> WsOut {
        use WsAction as A;
        let s = |v: &Option<String>| v.clone();
        match a {
            A::Open { preset, cwd, resume, tab } => WsOut::Key(self.open(&preset, cwd.as_deref(), resume.as_deref(), tab)),
            A::Launch { preset, cwd, resume, tab } => WsOut::key(self.launch(&preset, cwd.as_deref(), resume.as_deref(), tab)),
            A::OpenSession { input, caller } => WsOut::Open(self.open_session(&input, &caller)),
            A::ShowForAgent { from, spec } => self.show_for_agent(&from, &spec),
            A::HandBack { from, prompt } => self.hand_back(&from, &prompt),
            A::SendPrompt { target, prompt } => self.send_prompt(&target, &prompt),
            A::TypeKeys { target, keys } => self.type_keys(&target, &keys),
            A::InsertInto { pane_key, text } => {
                self.insert_into(&pane_key, &text);
                WsOut::None
            }
            A::RequestSearch { query, root } => {
                self.request_search(query, root);
                WsOut::None
            }
            A::Touch { key, at } => {
                self.touch(&key, at);
                WsOut::None
            }
            A::GiveUpTyped(k) => {
                self.give_up_typed(&k);
                WsOut::None
            }
            A::InsertImage(k) => {
                self.insert_image(&k);
                WsOut::None
            }
            A::RequestRestart(k) => {
                self.request_restart(&k);
                WsOut::None
            }
            A::DeliverDeferred(k) => {
                self.deliver_deferred(&k);
                WsOut::None
            }
            A::LaunchShellWith { cwd, keys } => WsOut::key(self.launch_shell_with(&cwd, &keys)),
            A::OpenBrowser { url, cwd, split } => WsOut::Key(self.open_browser(&url, cwd.as_deref(), split.as_ref())),
            A::AutoOpenDevPreview { from, url, cwd } => WsOut::key(self.auto_open_dev_preview(&from, &url, cwd.as_deref())),
            A::OpenFile { path, line, cwd, split } => WsOut::Key(self.open_file(&path, line, cwd.as_deref(), split.as_ref())),
            A::OpenChanges { cwd, split, select, session } => WsOut::Key(self.open_changes(&cwd, split.as_ref(), select.as_deref(), session.as_deref())),
            A::OpenLog { cwd, split, select } => WsOut::Key(self.open_log(&cwd, split.as_ref(), select.as_deref())),
            A::OpenRun { cwd, split } => WsOut::Key(self.open_run(&cwd, split.as_ref())),
            A::RunScript { dir, run, split, type_only } => WsOut::Key(self.run_script(dir.as_deref(), &run, split.as_ref(), type_only)),
            A::Split { target, dir, spec, cwd, resume } => WsOut::key(self.split(&target, dir, spec.as_ref(), cwd.as_deref(), resume.as_deref())),
            A::ResumeSession { preset, cwd, id } => WsOut::Key(self.resume_session(&preset, &cwd, &id)),
            A::ForkSession { preset, cwd, source, title } => WsOut::key(self.fork_session(&preset, &cwd, &source, title.as_deref())),
            A::OpenLayout(l) => WsOut::Count(self.open_layout(&l)),
            A::RestoreLast { run, gone } => {
                self.restore_last(run.as_ref(), gone.as_ref());
                WsOut::None
            }
            A::ReopenInterrupted { snap, commands, gone } => {
                self.reopen_interrupted(&snap, &commands, gone.as_ref());
                WsOut::None
            }
            A::DismissLast => {
                self.dismiss_last();
                WsOut::None
            }
            A::Wake(keys) => {
                self.wake(&keys);
                WsOut::None
            }
            A::Update { key, patch } => {
                self.update(&key, &patch);
                WsOut::None
            }
            A::Remove(k) => {
                self.remove(&k);
                WsOut::None
            }
            A::CloseTab(k) => {
                self.close_tab(&k);
                WsOut::None
            }
            A::Activate(k) => {
                self.activate(&k);
                WsOut::None
            }
            A::ActivateTab(k) => {
                self.activate_tab(&k);
                WsOut::None
            }
            A::CycleTab { step, scope } => {
                self.cycle_tab(step, &scope);
                WsOut::None
            }
            A::MoveFocus(d) => {
                self.move_focus(d);
                WsOut::None
            }
            A::NextAttention => WsOut::key(self.next_attention()),
            A::RequestClose { keys, busy, record } => {
                self.request_close(&keys, &|p| busy.contains(&p.key), record);
                WsOut::None
            }
            A::ConfirmClose => {
                self.confirm_close();
                WsOut::None
            }
            A::CancelClose => {
                self.cancel_close();
                WsOut::None
            }
            A::RecordClosed(keys) => self.record_closed(&keys).map_or(WsOut::None, |e| WsOut::Closed(Box::new(e))),
            A::ReopenClosed => self.reopen_closed().map_or(WsOut::None, WsOut::Reopened),
            A::ToggleZoom(k) => WsOut::Bool(self.toggle_zoom(&k)),
            A::ClearZoom(k) => {
                self.clear_zoom(&k);
                WsOut::None
            }
            A::SetDirty { key, dirty } => {
                self.set_dirty(&key, dirty);
                WsOut::None
            }
            A::MovePane { src, target, edge } => {
                self.move_pane(&src, &target, edge);
                WsOut::None
            }
            A::SwapPanes { a, b } => {
                self.swap_panes(&a, &b);
                WsOut::None
            }
            A::SwapWith(d) => {
                self.swap_with(d);
                WsOut::None
            }
            A::MergeTab { tab, target, edge } => {
                self.merge_tab(&tab, &target, edge);
                WsOut::None
            }
            A::DetachPane(k) => {
                self.detach_pane(&k);
                WsOut::None
            }
            A::SetJob { key, raw } => WsOut::key(self.set_job(&key, &raw)),
            A::RenameTab { tab, name } => {
                self.rename_tab(&tab, &name);
                WsOut::None
            }
            A::MoveTab { tab, to } => {
                self.move_tab(&tab, to);
                WsOut::None
            }
            A::SetFolded { tab, folded } => {
                self.set_folded(&tab, folded);
                WsOut::None
            }
            A::Ungroup(t) => {
                self.ungroup(&t);
                WsOut::None
            }
            A::MovePaneToTab { pane, tab } => {
                self.move_pane_to_tab(&pane, &tab);
                WsOut::None
            }
            A::GroupPanes(keys) => WsOut::key(self.group_panes(&keys)),
            A::UngroupPanes(keys) => WsOut::Count(self.ungroup_panes(&keys)),
            A::BringProject { tabs, dir, target, edge } => self.bring_project(&tabs, s(&dir).as_deref(), &target, edge).map_or(WsOut::None, |v| WsOut::Text(v.into())),
            A::SetGroupMeta { tab, project, patch } => WsOut::Bool(self.set_group_meta(&tab, &project, &patch)),
            A::FocusGroup(d) => WsOut::Bool(self.focus_group(d)),
            A::ShiftGroup(d) => WsOut::Bool(self.shift_group(d)),
            A::GroupToTab { tab, project } => WsOut::key(self.group_to_tab(&tab, &project)),
            A::MoveGroup { tab, project, near, edge } => {
                self.move_group(&tab, &project, &near, edge);
                WsOut::None
            }
            A::SetRatio { tab, path, ratio } => {
                self.set_tab_ratio(&tab, &path, ratio);
                WsOut::None
            }
            A::SetLayout { tab, root } => WsOut::Bool(self.set_layout(&tab, *root)),
            A::RestoreLayout(snap) => WsOut::Bool(self.restore_layout(&snap)),
            A::Remember(d) => {
                self.remember(&d);
                WsOut::None
            }
            A::Forget(d) => {
                self.forget(&d);
                WsOut::None
            }
            A::SetCanvas(size) => {
                self.env.canvas = size;
                WsOut::None
            }
            A::SetPreset(p) => {
                self.write(super::super::persist::PRESET_KEY, p.clone());
                self.preset = p;
                WsOut::None
            }
            A::SetPendingLaunch(p) => {
                self.pending_launch = p;
                WsOut::None
            }
            A::SetPendingAccount(p) => {
                self.pending_account = p;
                WsOut::None
            }
            A::SetPendingName(p) => {
                self.pending_name = p;
                WsOut::None
            }
            A::SetTerminals(list) => {
                self.terminals = list;
                WsOut::None
            }
            A::SetNow(now) => {
                self.env.now = now;
                WsOut::None
            }
        }
    }
}
