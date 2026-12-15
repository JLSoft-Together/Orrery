use std::sync::{mpsc, Arc, Weak};
use std::time::Duration;

use serde_json::Value;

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
}

impl TermInfo {
    pub fn from_json(v: &Value) -> TermInfo {
        let s = |k: &str| v.get(k).and_then(Value::as_str).filter(|s| !s.is_empty()).map(str::to_owned);
        TermInfo { alias: s("alias"), title: s("title"), name_source: s("nameSource"), status: s("status").unwrap_or_default(), last_activity_at: s("lastActivityAt") }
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
}
