use std::sync::{mpsc, Arc, Weak};
use std::time::Duration;

use serde_json::Value;

use core_vm::remote::menu::{MenuLike, TermMenu as RemoteTermMenu, TermMenuItem};
use core_vm::workspace::pane_state::McpFacts;
use core_vm::workspace::store::{SeqIds, WsIds};

use crate::core::HostCore;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PanePlace {
    pub cwd: String,
    pub live_cwd: Option<String>,
    pub pid: u32,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TermInfo {
    pub alias: Option<String>,
    pub title: Option<String>,
    pub name_source: Option<String>,
    pub status: String,
    pub last_activity_at: Option<String>,
    pub status_since: Option<String>,
    pub waiting_for: Option<String>,
    pub git_branch: Option<String>,
    pub tool: Option<String>,
    pub limit: Option<(Option<String>, Option<String>)>,
    pub compactions: u64,
    pub cwd: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PaneLink {
    pub session_id: String,
    pub terminal_id: Option<String>,
    pub running: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ShellExit {
    pub code: i32,
}

impl TermInfo {
    pub fn from_json(v: &Value) -> TermInfo {
        let s = |k: &str| v.get(k).and_then(Value::as_str).filter(|s| !s.is_empty()).map(str::to_owned);
        let hit = v.get("limitHit").filter(|h| h.is_object()).map(|h| {
            let f = |k: &str| h.get(k).and_then(Value::as_str).filter(|s| !s.is_empty()).map(str::to_owned);
            (f("resetsAt"), f("window"))
        });
        TermInfo {
            alias: s("alias"),
            title: s("title"),
            name_source: s("nameSource"),
            status: s("status").unwrap_or_default(),
            last_activity_at: s("lastActivityAt"),
            status_since: s("statusSince"),
            waiting_for: s("waitingFor"),
            git_branch: s("gitBranch"),
            tool: s("currentTool"),
            limit: hit,
            compactions: v.get("compactions").and_then(Value::as_f64).filter(|n| *n > 0.0).map_or(0, |n| n as u64),
            cwd: s("cwd"),
        }
    }

    pub fn auto_named(&self) -> bool {
        self.alias.is_none() && matches!(self.name_source.as_deref(), None | Some("derived") | Some("auto"))
    }

    pub fn stale(&self) -> bool {
        self.status == "stale"
    }

    pub fn mcp_name(&self) -> Option<String> {
        self.alias.clone().or_else(|| if self.auto_named() { None } else { self.title.clone() })
    }
}

pub trait ServiceIo: Send + Sync + 'static {
    fn desk(&self, channel: &str, args: Value, project: Option<&str>) -> Option<Value>;
    fn pane(&self, from: &str) -> Option<PanePlace>;
    fn terminal_of_pid(&self, pid: u32) -> Option<String>;
    fn terminal(&self, id: &str) -> Option<TermInfo>;
    fn pref(&self, key: &str) -> Option<String>;
    fn now_ms(&self) -> u64;
    fn notes_changed(&self, _notes: &Value) {}
    fn set_pref(&self, _key: &str, _value: &str) {}
    fn terminals(&self) -> Vec<Value> {
        Vec::new()
    }
    fn pane_link(&self, _pane_key: &str) -> Option<PaneLink> {
        None
    }
    fn type_into(&self, _pane_key: &str, _bytes: &[u8]) -> Result<(), String> {
        Err("offline".into())
    }
    fn menu_of(&self, _pane_key: &str) -> Option<MenuLike> {
        None
    }
    fn answer_menu(&self, _pane_key: &str, _sig: &str, _index: u8) -> Result<(), String> {
        Err("offline".into())
    }
    fn inbox_of(&self, _pane_key: &str) -> Option<Value> {
        None
    }
    fn reveal(&self, _pane_key: &str) {}
    fn changed(&self, _rev: u64) {}
    fn publish_summary(&self, _summary: &Value) -> bool {
        false
    }
    fn shell_exit(&self, _pane_key: &str) -> Option<ShellExit> {
        None
    }
    fn tail(&self, _pane_key: &str, _lines: usize) -> Option<String> {
        None
    }
    fn locale(&self) -> String {
        "en".into()
    }
    fn toast(&self, _text: &str, _detail: &str) {}
    fn drive_waking(&self) -> bool {
        false
    }
    fn offset_min(&self, _utc_ms: u64) -> i32 {
        0
    }
    fn watch_status(&self, _pane_key: &str, _dir: Option<&str>) {}
    fn mcp_facts(&self, _session_id: &str) -> McpFacts {
        McpFacts::default()
    }
    fn ids(&self) -> Box<dyn WsIds> {
        Box::new(SeqIds::default())
    }
}


pub fn desk_within(io: &Arc<dyn ServiceIo>, wait: Duration, channel: &'static str, args: Value, project: Option<String>) -> Option<Option<Value>> {
    let (tx, rx) = mpsc::channel();
    let io = io.clone();
    std::thread::Builder::new()
        .name("ws-run".into())
        .spawn(move || {
            let _ = tx.send(io.desk(channel, args, project.as_deref()));
        })
        .ok()?;
    rx.recv_timeout(wait).ok()
}

pub struct HostIo {
    core: Weak<HostCore>,
}

impl HostIo {
    pub fn new(core: Weak<HostCore>) -> HostIo {
        HostIo { core }
    }
}

impl ServiceIo for HostIo {
    fn desk(&self, channel: &str, args: Value, project: Option<&str>) -> Option<Value> {
        let core = self.core.upgrade()?;
        match project {
            Some(p) => core.call_inside_allowing(channel, args, p).ok(),
            None => core.call_inside(channel, args).ok(),
        }
    }

    fn pane(&self, from: &str) -> Option<PanePlace> {
        let core = self.core.upgrade()?;
        let (cwd, live_cwd, pid) = core.mcp_link()?.reg.pane_place(from)?;
        Some(PanePlace { cwd, live_cwd, pid })
    }

    fn terminal_of_pid(&self, pid: u32) -> Option<String> {
        self.core.upgrade()?.vm().terminal_of_pid(pid)
    }

    fn terminal(&self, id: &str) -> Option<TermInfo> {
        let raw = self.core.upgrade()?.vm().terminals_json(&[id.to_owned()]).into_iter().next()?;
        serde_json::from_str::<Value>(&raw).ok().map(|v| TermInfo::from_json(&v))
    }

    fn pref(&self, key: &str) -> Option<String> {
        self.core.upgrade()?.prefs()?.get(key)
    }

    fn now_ms(&self) -> u64 {
        core_prefs::now_ms()
    }

    fn notes_changed(&self, notes: &Value) {
        if let Some(core) = self.core.upgrade() {
            core.services().set_notes(notes);
        }
    }

    fn set_pref(&self, key: &str, value: &str) {
        if let Some(prefs) = self.core.upgrade().and_then(|c| c.prefs()) {
            let _ = prefs.apply(&[core_prefs::PrefOp::Set { key: key.to_owned(), value: value.to_owned() }]);
        }
    }

    fn terminals(&self) -> Vec<Value> {
        let Some(core) = self.core.upgrade() else { return Vec::new() };
        let vm = core.vm();
        let ids: Vec<String> = vm.snapshot().state.terminals.values().map(|t| t.id.clone()).collect();
        vm.terminals_json(&ids).iter().filter_map(|r| serde_json::from_str(r).ok()).collect()
    }

    fn pane_link(&self, pane_key: &str) -> Option<PaneLink> {
        let core = self.core.upgrade()?;
        let vm = core.vm();
        let p = vm.inputs().board.pane(pane_key)?;
        Some(PaneLink { session_id: p.id.clone(), terminal_id: vm.terminal_of_pid(p.pid), running: p.running })
    }

    fn tail(&self, pane_key: &str, lines: usize) -> Option<String> {
        self.core.upgrade()?.term_board.tail(pane_key, lines)
    }

    fn mcp_facts(&self, session_id: &str) -> McpFacts {
        let Some(core) = self.core.upgrade() else { return McpFacts::default() };
        let Some(link) = core.mcp_link() else { return McpFacts::default() };
        match link.reg.mcp_state(session_id) {
            Some((called, age)) => McpFacts { has_token: true, called, age_ms: age as u64 },
            None => McpFacts::default(),
        }
    }

    fn shell_exit(&self, pane_key: &str) -> Option<ShellExit> {
        let core = self.core.upgrade()?;
        let key = core.workspace_service().actual_key(pane_key);
        let code = core.term_board.shell_exit(&key)?;
        Some(ShellExit { code: i32::try_from(code).unwrap_or(-1) })
    }

    fn type_into(&self, pane_key: &str, bytes: &[u8]) -> Result<(), String> {
        let core = self.core.upgrade().ok_or("offline")?;
        crate::facade::term_hub(&core).send_keys(pane_key, bytes)
    }

    fn menu_of(&self, pane_key: &str) -> Option<MenuLike> {
        let core = self.core.upgrade()?;
        let p = core.vm().inputs().board.pane(pane_key).filter(|p| p.running)?;
        let m = p.menu?;
        let items = m
            .menu
            .items
            .iter()
            .map(|i| TermMenuItem {
                index: i64::from(i.index),
                label: i.label.clone(),
                row: i.row as i64,
                selected: i.selected,
                checked: i.checked,
                is_other: i.is_other.then_some(true),
                is_submit: i.is_submit.then_some(true),
            })
            .collect();
        let menu = RemoteTermMenu { kind: crate::monitor::menu_kind(m.menu.kind), agent: m.menu.agent.to_owned(), items, numbered: m.menu.numbered, confident: m.menu.confident };
        Some(MenuLike { menu, question: m.question, since: m.since_ms as i64 })
    }

    fn answer_menu(&self, pane_key: &str, sig: &str, index: u8) -> Result<(), String> {
        let core = self.core.upgrade().ok_or("offline")?;
        let (pane, at) = crate::services::inbox::answer_keys_for(core.vm().inputs().board.pane(pane_key), sig, index)?;
        crate::facade::term_hub(&core).answer_menu(&pane, at)
    }

    fn reveal(&self, pane_key: &str) {
        if let Some(core) = self.core.upgrade() {
            core.effects().reveal_pane(pane_key, true);
        }
    }

    fn changed(&self, rev: u64) {
        if let Some(core) = self.core.upgrade() {
            core.effects().workspace_changed(rev);
        }
    }

    fn drive_waking(&self) -> bool {
        let core = self.core.clone();
        let drive = move || loop {
            std::thread::sleep(super::waking::DRIVE_EVERY);
            let Some(core) = core.upgrade() else { return };
            if !core.workspace_service().drive_waking() {
                return;
            }
        };
        std::thread::Builder::new().name("ws-wake".into()).spawn(drive).is_ok()
    }

    fn publish_summary(&self, summary: &Value) -> bool {
        self.core.upgrade().and_then(|c| c.remote().map(|r| r.publish(summary))).unwrap_or(false)
    }

    fn inbox_of(&self, pane_key: &str) -> Option<Value> {
        let core = self.core.upgrade()?;
        let items = core.vm().inbox();
        let i = items.iter().find(|i| i.pane_key.as_deref() == Some(pane_key))?;
        let mut o = serde_json::Map::new();
        o.insert("reason".into(), serde_json::to_value(i.reason).ok()?);
        for (k, v) in [("since", &i.since), ("file", &i.file), ("peer", &i.peer)] {
            if let Some(v) = v.as_deref().filter(|v| !v.is_empty()) {
                o.insert(k.into(), Value::from(v));
            }
        }
        Some(Value::Object(o))
    }

    fn watch_status(&self, pane_key: &str, dir: Option<&str>) {
        if let Some(core) = self.core.upgrade() {
            let _ = core.call_inside("ccm:agent-status-watch", serde_json::json!([pane_key, dir]));
        }
    }

    fn ids(&self) -> Box<dyn WsIds> {
        Box::new(super::ui_sync::HostIds)
    }

    fn offset_min(&self, utc_ms: u64) -> i32 {
        (core_transcript::time::local_offset_ms(utc_ms as i64) / 60_000) as i32
    }

    fn locale(&self) -> String {
        self.core.upgrade().map(|c| c.locale().to_owned()).unwrap_or_else(|| "en".into())
    }

    fn toast(&self, text: &str, detail: &str) {
        let Some(core) = self.core.upgrade() else { return };
        let input = core_vm::toasts::ToastInput {
            id: None,
            kind: core_vm::toasts::ToastKind::Info,
            text: text.to_owned(),
            title: None,
            detail: Some(detail.chars().take(200).collect()),
            meta: None,
            art: None,
            timeout_ms: Some(6_000),
            actions: Vec::new(),
        };
        core.services().toasts.push(&core, input);
    }
}
