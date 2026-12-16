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
    Agent { preset: String, cwd: Option<String>, model: Option<String> },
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
            TermOpen::Agent { preset, cwd, model } => {
                if preset != "claude" && preset != "codex" {
                    return None;
                }
                let launch = model.clone().filter(|m| !m.is_empty()).map(|m| LaunchOpts { model: Some(m), ..LaunchOpts::default() });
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

struct Pending {
    id: String,
    pid: u32,
    cwd: String,
    replay: bool,
}

struct Runner {
    board: Arc<TermBoard>,
    track: Arc<Mutex<Track>>,
    sink: TermSink,
    view: bool,
    own: Option<Weak<PtyClient>>,
    id: Option<String>,
    pending: Option<Pending>,
    tap: Option<Arc<dyn LifeTap>>,
}

impl Runner {
    fn emit_ready(&mut self, p: Pending, size: Option<(u16, u16)>) {
        let (cols, rows) = {
            let mut t = lock(&self.track);
            if let Some((c, r)) = size {
                t.resize(c, r);
            }
            t.size()
        };
        self.board.register(&p.id, p.pid, self.own.clone(), Some(Arc::downgrade(&self.track)));
        self.id = Some(p.id.clone());
        (self.sink)(TermEvent::Ready { id: p.id, pid: p.pid, cwd: p.cwd, replay: p.replay, cols, rows });
    }

    fn flush_pending(&mut self) {
        if let Some(p) = self.pending.take() {
            self.emit_ready(p, None);
        }
    }

    fn on_event(&mut self, ev: ClientEvent) -> bool {
        if let Some(tap) = &self.tap {
            tap.on_client(&ev);
        }
        match ev {
            ClientEvent::Ready { id, pid, cwd, replay, si, .. } => {
                lock(&self.track).ready(si.as_deref(), replay, wall_ms());
                let p = Pending { id, pid, cwd, replay };
                if self.view {
                    self.pending = Some(p);
                } else {
                    self.emit_ready(p, None);
                }
                false
            }
            ClientEvent::Resized { cols, rows } => {
                match self.pending.take() {
                    Some(p) => self.emit_ready(p, Some((cols, rows))),
                    None => {
                        lock(&self.track).resize(cols, rows);
                        (self.sink)(TermEvent::Resized { cols, rows });
                    }
                }
                false
            }
            ClientEvent::Data(chunk) => {
                self.flush_pending();
                let delta = lock(&self.track).feed(chunk.as_slice(), wall_ms());
                (self.sink)(TermEvent::Data(chunk.as_slice().to_vec()));
                drop(chunk);
                if !delta.is_empty() {
                    (self.sink)(TermEvent::Marks(delta));
                }
                false
            }
            ClientEvent::Reattaching { .. } => {
                let delta = lock(&self.track).reset();
                if !delta.is_empty() {
                    (self.sink)(TermEvent::Marks(delta));
                }
                false
            }
            ClientEvent::Exit { code } => {
                self.flush_pending();
                if let Some(id) = &self.id {
                    self.board.exited(id, code);
                }
                (self.sink)(TermEvent::Exit { code });
                false
            }
            other => {
                self.flush_pending();
                let Some(out) = map_event(other) else { return false };
                let last = matches!(out, TermEvent::Gone | TermEvent::Closed);
                (self.sink)(out);
                last
            }
        }
    }

    fn poll_menu(&mut self) {
        let now = wall_ms();
        let seen = lock(&self.track).poll_menu(now);
        if let (Some(seen), Some(id)) = (seen, &self.id) {
            self.board.set_menu(id, seen, now);
        }
    }

    fn deadline(&self) -> Option<Duration> {
        let due = lock(&self.track).menu_deadline()?;
        Some(Duration::from_millis(due.saturating_sub(wall_ms())))
    }

    fn finish(&mut self) {
        if let Some(id) = self.id.take() {
            self.board.release(&id);
        }
    }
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
mod tests {
    use super::*;

    #[test]
    fn launches_map_to_hub_messages() {
        let Some(Launch::Attach { id, mode }) = (TermOpen::Attach { id: "p1".into(), view: true }).launch() else { panic!() };
        assert_eq!((id.as_str(), mode), ("p1", AttachMode::View));
        assert!((TermOpen::Attach { id: String::new(), view: false }).launch().is_none());
        let Some(Launch::Spawn(spec)) = (TermOpen::Shell { cwd: Some("/tmp".into()) }).launch() else { panic!() };
        assert_eq!((spec.preset.as_str(), spec.cwd.as_deref()), ("shell", Some("/tmp")));
        let Some(Launch::Spawn(spec)) = (TermOpen::Agent { preset: "claude".into(), cwd: None, model: Some("opus".into()) }).launch() else { panic!() };
        assert_eq!(spec.launch.and_then(|l| l.model).as_deref(), Some("opus"));
        assert!((TermOpen::Agent { preset: "rm".into(), cwd: None, model: None }).launch().is_none());
    }

    #[test]
    fn owners_reply_keeps_only_numeric_pids() {
        let reply = json!({ "t": "owners", "owners": { "42": "pane-a", "x": "pane-b", "7": 3 } });
        let got = owners_of(&reply);
        assert_eq!(got.len(), 1);
        assert_eq!(got.get(&42).map(String::as_str), Some("pane-a"));
        assert!(owners_of(&json!({ "t": "other" })).is_empty());
    }

    #[test]
    fn events_end_on_gone_or_disconnect() {
        assert_eq!(map_event(ClientEvent::Gone), Some(TermEvent::Gone));
        assert_eq!(map_event(ClientEvent::Disconnected { code: None }), Some(TermEvent::Closed));
        assert_eq!(map_event(ClientEvent::Exit { code: 3 }), Some(TermEvent::Exit { code: 3 }));
        assert_eq!(map_event(ClientEvent::Pid(5)), None);
        assert_eq!(map_event(ClientEvent::Resized { cols: 90, rows: 30 }), Some(TermEvent::Resized { cols: 90, rows: 30 }));
    }

    fn runner(view: bool) -> (Runner, Arc<Mutex<Vec<TermEvent>>>, Arc<TermBoard>) {
        let got = Arc::new(Mutex::new(Vec::new()));
        let seen = got.clone();
        let board = Arc::new(TermBoard::default());
        let r = Runner { board: board.clone(), track: Arc::new(Mutex::new(Track::new(80, 24))), sink: Arc::new(move |e| lock(&seen).push(e)), view, own: None, id: None, pending: None, tap: None };
        (r, got, board)
    }

    fn ready(id: &str, pid: u32) -> ClientEvent {
        ClientEvent::Ready { id: id.into(), preset: "shell".into(), pid, cwd: "/w".into(), replay: false, si: None, account_missing: false }
    }

    #[test]
    fn a_view_reports_the_hub_size_in_ready_and_registers_the_owner() {
        let (mut r, got, board) = runner(true);
        r.on_event(ready("p1", 77));
        assert!(lock(&got).is_empty());
        r.on_event(ClientEvent::Resized { cols: 120, rows: 40 });
        assert_eq!(lock(&got)[0], TermEvent::Ready { id: "p1".into(), pid: 77, cwd: "/w".into(), replay: false, cols: 120, rows: 40 });
        assert_eq!(board.owner_of(77).as_deref(), Some("p1"));
        r.on_event(ClientEvent::Resized { cols: 100, rows: 30 });
        assert_eq!(lock(&got)[1], TermEvent::Resized { cols: 100, rows: 30 });
        assert!(r.on_event(ClientEvent::Gone));
        r.finish();
        assert!(board.owner_of(77).is_none());
    }

    #[test]
    fn an_own_pane_is_ready_at_once_and_data_before_resize_flushes_a_view() {
        let (mut r, got, _) = runner(false);
        r.on_event(ready("p2", 5));
        assert!(matches!(lock(&got)[0], TermEvent::Ready { cols: 80, rows: 24, .. }));
        let (mut v, got, _) = runner(true);
        v.on_event(ready("p3", 6));
        v.on_event(ClientEvent::Data(term_core::flow::Chunk::plain(b"hi")));
        let list = lock(&got).clone();
        assert!(matches!(list[0], TermEvent::Ready { cols: 80, rows: 24, .. }));
        assert_eq!(list[1], TermEvent::Data(b"hi".to_vec()));
    }

    #[test]
    fn shell_marks_reach_the_sink_and_a_reattach_resets_them() {
        let (mut r, got, _) = runner(false);
        r.on_event(ClientEvent::Ready { id: "p4".into(), preset: "shell".into(), pid: 9, cwd: "/w".into(), replay: false, si: Some("n1".into()), account_missing: false });
        r.on_event(ClientEvent::Data(term_core::flow::Chunk::plain(b"\x1b]633;A\x07$ \x1b]633;B\x07\x1b]633;E;false;n1\x07\x1b]633;C\x07\r\n\x1b]633;D;1\x07")));
        let marks: Vec<MarksDelta> = lock(&got).iter().filter_map(|e| if let TermEvent::Marks(m) = e { Some(m.clone()) } else { None }).collect();
        assert!(marks.iter().any(|m| m.finished.len() == 1 && m.bookmarks.len() == 1 && m.history.len() == 1), "{marks:?}");
        r.on_event(ClientEvent::Reattaching { attempt: 1 });
        let last = lock(&got).last().cloned();
        assert!(matches!(last, Some(TermEvent::Marks(m)) if m.bookmarks_dropped.len() == 1));
    }

    #[test]
    fn answer_keys_take_only_a_plain_numbered_choice() {
        let menu = TermMenu {
            kind: TermMenuKind::Permission,
            agent: "claude",
            items: vec![
                TermMenuItem { index: 1, label: "Yes".into(), row: 1, selected: true, checked: None, is_other: false, is_submit: false },
                TermMenuItem { index: 2, label: "Other".into(), row: 2, selected: false, checked: None, is_other: true, is_submit: false },
            ],
            highlighted: Some(1),
            numbered: true,
            confident: true,
            first_row: 1,
            last_row: 2,
        };
        assert_eq!(answer_keys(&menu, 0).unwrap(), b"1".to_vec());
        assert!(answer_keys(&menu, 1).is_err());
        assert!(answer_keys(&menu, 5).is_err());
        let c = menu_choices("p", &BoardMenu { menu, question: "Go?".into(), since_ms: 3 });
        assert_eq!((c.owner.as_str(), c.items.len(), c.since_ms), ("p", 2, 3));
    }

    #[test]
    fn a_hub_without_the_core_binary_cannot_open() {
        let (core, dir) = crate::testing::temp_core("term-hub");
        let hub = TermHub::new(Arc::downgrade(&core));
        let err = hub.open(&TermOpen::Shell { cwd: None }, 80, 24, Arc::new(|_| {})).err().unwrap_or_default();
        assert!(err.contains("orrery-core not found"), "{err}");
        assert!(hub.owners(&[1, 2]).is_empty());
        assert!(hub.owner_of(1).is_none());
        assert!(hub.send_keys("p", b"1").is_err());
        assert!(hub.send_keys("", b"1").is_err());
        assert!(hub.answer_menu("p", 0).is_err());
        core.shutdown();
        let _ = std::fs::remove_dir_all(dir);
    }
}
