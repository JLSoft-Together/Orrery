mod runner;
use runner::*;
mod board;
mod track;

use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock, Weak};
use std::time::Duration;

use serde_json::{json, Value};
use term_core::client::{request, AttachMode, ClientEvent, Endpoint, Launch, LaunchOpts, PtyClient, SpawnSpec};
use term_core::menu::{plan_menu_keys, MenuAfter, TermMenu};
use tokio::runtime::Runtime;

pub use board::{BoardMenu, BoardPane, TermBoard};
pub use term_core::bookmarks::{Bookmark, BookmarkKind, Toggle};
pub use term_core::history::CmdEntry;
pub use term_core::marks::FinishedCommand;
pub use term_core::menu::{TermMenuItem, TermMenuKind};
pub use track::{MarksDelta, Track};

use crate::core::HostCore;
use crate::sync::lock;
use track::wall_ms;

const OWNERS_TIMEOUT: Duration = Duration::from_secs(3);
const KEYS_READY_MAX: Duration = Duration::from_secs(3);
const MAX_OWNER_PIDS: usize = 64;
pub const SEND_KEYS_MAX: usize = 4096;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TermOpen {
    Attach { id: String, view: bool },
    Shell { cwd: Option<String> },
    Agent { preset: String, cwd: Option<String>, model: Option<String>, permission: Option<String>, effort: Option<String> },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TermEvent {
    Ready { id: String, pid: u32, cwd: String, replay: bool, cols: u16, rows: u16 },
    Data(Vec<u8>),
    Resized { cols: u16, rows: u16 },
    Marks(MarksDelta),
    Exit { code: i64 },
    Gone,
    Error(String),
    Closed,
}

pub type TermSink = Arc<dyn Fn(TermEvent) + Send + Sync>;

pub trait LifeTap: Send + Sync {
    fn on_client(&self, ev: &ClientEvent);
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MenuChoices {
    pub owner: String,
    pub kind: TermMenuKind,
    pub agent: String,
    pub question: String,
    pub numbered: bool,
    pub since_ms: u64,
    pub items: Vec<TermMenuItem>,
}

pub struct TermHub {
    core: Weak<HostCore>,
    rt: OnceLock<Option<Runtime>>,
}

pub struct TermPane {
    client: Arc<PtyClient>,
    track: Arc<Mutex<Track>>,
}

impl TermOpen {
    pub fn launch(&self) -> Option<Launch> {
        match self {
            TermOpen::Attach { id, view } if !id.is_empty() => Some(Launch::Attach { id: id.clone(), mode: if *view { AttachMode::View } else { AttachMode::Own } }),
            TermOpen::Attach { .. } => None,
            TermOpen::Shell { cwd } => Some(Launch::Spawn(Box::new(SpawnSpec { cwd: cwd.clone(), integrate: Some(true), ..SpawnSpec::shell() }))),
            TermOpen::Agent { preset, cwd, model, permission, effort } => {
                if preset != "claude" && preset != "codex" {
                    return None;
                }
                let opts = LaunchOpts { model: model.clone().filter(|m| !m.is_empty()), permission: permission.clone().filter(|m| !m.is_empty()), effort: effort.clone().filter(|m| !m.is_empty()) };
                let launch = (opts != LaunchOpts::default()).then_some(opts);
                Some(Launch::Spawn(Box::new(SpawnSpec { preset: preset.clone(), cwd: cwd.clone(), shim: Some(true), launch, ..SpawnSpec::default() })))
            }
        }
    }

    pub fn is_view(&self) -> bool {
        matches!(self, TermOpen::Attach { view: true, .. })
    }
}

pub fn map_event(ev: ClientEvent) -> Option<TermEvent> {
    Some(match ev {
        ClientEvent::Ready { id, pid, cwd, replay, .. } => TermEvent::Ready { id, pid, cwd, replay, cols: 0, rows: 0 },
        ClientEvent::Data(chunk) => TermEvent::Data(chunk.as_slice().to_vec()),
        ClientEvent::Resized { cols, rows } => TermEvent::Resized { cols, rows },
        ClientEvent::Exit { code } => TermEvent::Exit { code },
        ClientEvent::Gone => TermEvent::Gone,
        ClientEvent::Error { message } => TermEvent::Error(message),
        ClientEvent::Disconnected { .. } => TermEvent::Closed,
        _ => return None,
    })
}

pub fn owners_of(reply: &Value) -> HashMap<u32, String> {
    let mut out = HashMap::new();
    if reply.get("t").and_then(Value::as_str) != Some("owners") {
        return out;
    }
    let Some(map) = reply.get("owners").and_then(Value::as_object) else { return out };
    for (pid, id) in map {
        if let (Ok(pid), Some(id)) = (pid.parse::<u32>(), id.as_str()) {
            out.insert(pid, id.to_owned());
        }
    }
    out
}

pub fn menu_choices(owner: &str, m: &BoardMenu) -> MenuChoices {
    MenuChoices {
        owner: owner.to_owned(),
        kind: m.menu.kind,
        agent: m.menu.agent.to_owned(),
        question: m.question.clone(),
        numbered: m.menu.numbered,
        since_ms: m.since_ms,
        items: m.menu.items.clone(),
    }
}

pub fn answer_keys(menu: &TermMenu, item: usize) -> Result<Vec<u8>, String> {
    let plan = plan_menu_keys(menu, item, None).ok_or("no such choice")?;
    if plan.after != MenuAfter::None {
        return Err("choice needs typing".into());
    }
    Ok(plan.keys.into_bytes())
}

impl TermHub {
    pub fn new(core: Weak<HostCore>) -> TermHub {
        TermHub { core, rt: OnceLock::new() }
    }

    fn rt(&self) -> Result<&Runtime, String> {
        self.rt
            .get_or_init(|| tokio::runtime::Builder::new_multi_thread().worker_threads(2).thread_name("term-hub").enable_all().build().ok())
            .as_ref()
            .ok_or_else(|| "term hub runtime".to_owned())
    }

    fn endpoint(&self) -> Result<Endpoint, String> {
        let core = self.core.upgrade().ok_or("core stopped")?;
        let ep = core.pty.endpoint()?;
        Ok(Endpoint { url: ep.url, protocol: ep.protocol })
    }

    fn board(&self) -> Arc<TermBoard> {
        self.core.upgrade().map(|c| c.term_board.clone()).unwrap_or_default()
    }

    pub fn open(&self, what: &TermOpen, cols: u16, rows: u16, sink: TermSink) -> Result<TermPane, String> {
        self.open_tapped(what, cols, rows, sink, None)
    }

    pub fn open_tapped(&self, what: &TermOpen, cols: u16, rows: u16, sink: TermSink, tap: Option<Arc<dyn LifeTap>>) -> Result<TermPane, String> {
        let launch = what.launch().ok_or("bad launch")?;
        let endpoint = self.endpoint()?;
        let rt = self.rt()?;
        let (cols, rows) = (cols.max(2), rows.max(1));
        let (client, mut events) = PtyClient::connect(rt.handle(), endpoint, launch, cols, rows);
        let client = Arc::new(client);
        let track = Arc::new(Mutex::new(Track::new(cols, rows)));
        let view = what.is_view();
        let mut runner = Runner { board: self.board(), track: track.clone(), sink, view, own: (!view).then(|| Arc::downgrade(&client)), id: None, pending: None, tap };
        rt.spawn(async move {
            loop {
                let wait = runner.deadline();
                let ev = match wait {
                    Some(d) => tokio::select! {
                        ev = events.recv() => ev,
                        _ = tokio::time::sleep(d) => {
                            runner.poll_menu();
                            continue;
                        }
                    },
                    None => events.recv().await,
                };
                let Some(ev) = ev else { break };
                if runner.on_event(ev) {
                    break;
                }
            }
            runner.finish();
        });
        Ok(TermPane { client, track })
    }

    pub fn owners(&self, pids: &[u32]) -> HashMap<u32, String> {
        let pids: Vec<u32> = pids.iter().copied().filter(|p| *p > 0).take(MAX_OWNER_PIDS).collect();
        if pids.is_empty() {
            return HashMap::new();
        }
        let board = self.board();
        let mut out: HashMap<u32, String> = pids.iter().filter_map(|p| board.owner_of(*p).map(|o| (*p, o))).collect();
        let rest: Vec<u32> = pids.iter().copied().filter(|p| !out.contains_key(p)).collect();
        if rest.is_empty() {
            return out;
        }
        let (Ok(endpoint), Ok(rt)) = (self.endpoint(), self.rt()) else { return out };
        let asked = rt.block_on(request(&endpoint, json!({ "t": "owners", "pids": rest }), OWNERS_TIMEOUT)).map(|v| owners_of(&v)).unwrap_or_default();
        out.extend(asked);
        out
    }

    pub fn owner_of(&self, pid: u32) -> Option<String> {
        self.board().owner_of(pid).or_else(|| self.owners(&[pid]).remove(&pid))
    }

    pub fn panes(&self) -> Vec<BoardPane> {
        self.board().panes()
    }

    pub fn menu_choices(&self, owner: &str) -> Option<MenuChoices> {
        let pane = self.board().pane(owner)?;
        pane.menu.as_ref().map(|m| menu_choices(owner, m))
    }

    pub fn answer_menu(&self, owner: &str, item: usize) -> Result<(), String> {
        let pane = self.board().pane(owner).ok_or("no such pane")?;
        if !pane.running {
            return Err("pane ended".into());
        }
        let menu = pane.menu.ok_or("no menu on screen")?;
        let keys = answer_keys(&menu.menu, item)?;
        self.send_keys(owner, &keys)
    }

    pub fn send_keys(&self, owner: &str, bytes: &[u8]) -> Result<(), String> {
        if owner.is_empty() || bytes.is_empty() || bytes.len() > SEND_KEYS_MAX {
            return Err("bad keys".into());
        }
        if let Some(client) = self.board().client(owner) {
            return if client.input(bytes) { Ok(()) } else { Err("input refused".into()) };
        }
        let (tx, rx) = std::sync::mpsc::channel::<bool>();
        let tx = Mutex::new(Some(tx));
        let sink: TermSink = Arc::new(move |ev| {
            let done = match ev {
                TermEvent::Ready { .. } => Some(true),
                TermEvent::Gone | TermEvent::Closed | TermEvent::Error(_) => Some(false),
                _ => None,
            };
            if let Some(ok) = done {
                if let Some(tx) = lock(&tx).take() {
                    let _ = tx.send(ok);
                }
            }
        });
        let pane = self.open(&TermOpen::Attach { id: owner.to_owned(), view: true }, 80, 24, sink)?;
        let ready = rx.recv_timeout(KEYS_READY_MAX).unwrap_or(false);
        let sent = ready && pane.input(bytes);
        pane.detach();
        if sent {
            Ok(())
        } else if ready {
            Err("input refused".into())
        } else {
            Err("pane not ready".into())
        }
    }
}

impl Drop for TermHub {
    fn drop(&mut self) {
        if let Some(Some(rt)) = self.rt.take() {
            rt.shutdown_background();
        }
    }
}

impl TermPane {
    pub fn input(&self, data: &[u8]) -> bool {
        self.client.input(data)
    }

    pub fn resize(&self, cols: u16, rows: u16) {
        let (cols, rows) = (cols.max(2), rows.max(1));
        lock(&self.track).resize(cols, rows);
        self.client.resize(cols, rows);
    }

    pub fn detach(&self) {
        self.client.detach();
    }

    pub fn kill(&self) {
        self.client.kill();
    }

    pub fn bookmarks(&self) -> Vec<Bookmark> {
        lock(&self.track).bookmarks()
    }

    pub fn toggle_bookmark(&self, line: i64) -> Toggle {
        lock(&self.track).toggle_bookmark(line)
    }
}

#[cfg(test)]
mod tests;
