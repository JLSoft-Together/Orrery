use super::marks::CmdMark;
use super::remote::{PaneHost, PaneIdent, PaneOpen};
use super::session::{RemotePty, TermFeed};
use crate::vm::core_source::CoreSlot;
use crate::vm::pane_input::{AnswerOutcome, ItemKey, MenuAnswerOutcome, MenuItem, MenuSeen};
use host_core::facade::{TermEvent, TermOpen, TermPane, TermSink, TextResult, inbox_send_text};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;
use term_core::menu::ScreenAsk;

pub const READY_WAIT: Duration = Duration::from_secs(8);

pub struct HubHost {
    slot: Arc<CoreSlot>,
}

impl HubHost {
    pub fn new(slot: Arc<CoreSlot>) -> HubHost {
        HubHost { slot }
    }
}

pub fn term_open(what: &PaneOpen) -> TermOpen {
    match what {
        PaneOpen::Attach(id) => TermOpen::Attach { id: id.clone(), view: false },
        PaneOpen::Shell(cwd) => TermOpen::Shell { cwd: cwd.clone() },
        PaneOpen::Agent { preset, cwd, model, permission, effort, resume } => TermOpen::Agent { preset: preset.clone(), cwd: cwd.clone(), model: model.clone(), permission: permission.clone(), effort: effort.clone(), resume: resume.clone() },
    }
}

pub fn view_sink(ready: std::sync::mpsc::Sender<bool>) -> TermSink {
    let ready = parking_lot::Mutex::new(Some(ready));
    Arc::new(move |ev| {
        let first = match ev {
            TermEvent::Ready { .. } => Some(true),
            TermEvent::Exit { .. } | TermEvent::Gone | TermEvent::Closed | TermEvent::Error(_) => Some(false),
            TermEvent::Data(_) | TermEvent::Resized { .. } | TermEvent::Marks(_) => None,
        };
        if let Some(ok) = first
            && let Some(tx) = ready.lock().take()
        {
            let _ = tx.send(ok);
        }
    })
}

pub fn sink(feed: TermFeed) -> TermSink {
    let replay_next = AtomicBool::new(false);
    Arc::new(move |ev| match ev {
        TermEvent::Data(bytes) => {
            if replay_next.swap(false, Ordering::AcqRel) {
                feed.replay(&bytes);
            } else {
                feed.data(&bytes);
            }
        }
        TermEvent::Exit { .. } | TermEvent::Gone | TermEvent::Closed => feed.end(),
        TermEvent::Error(e) => eprintln!("orrery-win: term hub: {e}"),
        TermEvent::Ready { pid, cwd, cols, rows, replay, .. } => {
            replay_next.store(replay, Ordering::Release);
            let marks = feed.marks();
            let mut m = marks.lock();
            m.resized(cols, rows);
            m.pid = Some(pid).filter(|p| *p > 0);
            m.cwd = Some(cwd).filter(|c| !c.is_empty());
        }
        TermEvent::Resized { cols, rows } => feed.marks().lock().resized(cols, rows),
        TermEvent::Marks(delta) => {
            let marks = feed.marks();
            let mut m = marks.lock();
            m.finished(delta.finished.iter().map(|c| CmdMark { command: c.command.clone(), exit_code: c.exit_code, elapsed_ms: c.elapsed_ms }));
            if delta.running_changed {
                m.running(delta.running);
            }
            let changed = delta.running_changed || !delta.finished.is_empty() || !delta.history.is_empty();
            m.queue_history(delta.history);
            drop(m);
            if changed {
                feed.wake();
            }
        }
    })
}

pub fn first_close(closed: &AtomicBool) -> bool {
    !closed.swap(true, Ordering::AcqRel)
}

struct HubPane {
    pane: TermPane,
    kill: bool,
    closed: AtomicBool,
}

impl HubPane {
    fn new(pane: TermPane, kill: bool) -> HubPane {
        HubPane { pane, kill, closed: AtomicBool::new(false) }
    }
}

impl Drop for HubPane {
    fn drop(&mut self) {
        self.close();
    }
}

impl RemotePty for HubPane {
    fn input(&self, data: &[u8]) -> bool {
        self.pane.input(data)
    }

    fn resize(&self, cols: u16, rows: u16) {
        self.pane.resize(cols, rows);
    }

    fn close(&self) {
        if !first_close(&self.closed) {
            return;
        }
        if self.kill { self.pane.kill() } else { self.pane.detach() }
    }
}

impl PaneHost for HubHost {
    fn owner(&self, pids: &[u32]) -> Option<String> {
        let hub = self.slot.wait_hub(READY_WAIT)?;
        pids.iter().find_map(|p| hub.owner_of(*p))
    }

    fn send_keys(&self, owner: &str, bytes: &[u8]) -> bool {
        let Some(hub) = self.slot.wait_hub(READY_WAIT) else { return false };
        hub.send_keys(owner, bytes).is_ok()
    }

    fn screen_clear(&self, owner: &str) -> bool {
        self.slot.wait_hub(READY_WAIT).is_some_and(|hub| hub.screen_clear(owner))
    }

    fn screen_ask(&self, owner: &str) -> Option<ScreenAsk> {
        self.slot.wait_hub(READY_WAIT)?.screen_ask(owner)
    }

    fn answer_item(&self, item: &ItemKey, text: &str) -> AnswerOutcome {
        let Some(core) = self.slot.wait_ready(READY_WAIT) else { return AnswerOutcome::Unavailable };
        match inbox_send_text(core, &item.id, &item.stamp, text) {
            TextResult::Sent => AnswerOutcome::Sent,
            TextResult::TextOnly => AnswerOutcome::TextOnly,
            TextResult::Changed => AnswerOutcome::Changed,
            TextResult::Busy => AnswerOutcome::Busy,
            TextResult::Draft => AnswerOutcome::Draft,
            TextResult::Empty | TextResult::TooLong => AnswerOutcome::Refused,
            TextResult::Gone | TextResult::Failed => AnswerOutcome::Unavailable,
        }
    }

    fn menu_items(&self, owner: &str) -> Option<Vec<MenuItem>> {
        let hub = self.slot.wait_hub(READY_WAIT)?;
        let choices = hub.menu_choices(owner)?;
        Some(choices.items.iter().map(|i| MenuItem { index: i.index, label: i.label.clone() }).collect())
    }

    fn menu_seen(&self, owner: &str) -> Option<MenuSeen> {
        let hub = self.slot.wait_hub(READY_WAIT)?;
        let c = hub.menu_choices(owner)?;
        let items = c.items.iter().map(|i| core_vm::derive::inbox_answer::AnswerMenuItem { index: i64::from(i.index), label: i.label.clone(), row: i.row as i64, is_other: i.is_other, is_submit: i.is_submit }).collect();
        let menu = core_vm::derive::inbox_answer::AnswerMenu { kind: host_core::monitor::menu_kind(c.kind), agent: c.agent, items, numbered: c.numbered };
        Some(MenuSeen { pane_key: c.owner, menu, question: c.question, since_ms: c.since_ms })
    }

    fn answer_menu_sig(&self, pane_key: &str, sig: &str, index: i64) -> MenuAnswerOutcome {
        let Some(hub) = self.slot.wait_hub(READY_WAIT) else { return MenuAnswerOutcome::Unavailable };
        let Ok(index) = u8::try_from(index) else { return MenuAnswerOutcome::Changed };
        let pane = hub.panes().into_iter().find(|p| p.id == pane_key);
        match host_core::services::inbox::answer_keys_for(pane, sig, index) {
            Ok((owner, at)) => match hub.answer_menu(&owner, at) {
                Ok(()) => MenuAnswerOutcome::Sent,
                Err(_) => MenuAnswerOutcome::Unavailable,
            },
            Err(e) if matches!(e.as_str(), "menu changed" | "no menu on screen" | "no such choice") => MenuAnswerOutcome::Changed,
            Err(_) => MenuAnswerOutcome::Unavailable,
        }
    }

    fn answer_menu(&self, owner: &str, item: usize) -> bool {
        let Some(hub) = self.slot.wait_hub(READY_WAIT) else { return false };
        hub.answer_menu(owner, item).is_ok()
    }

    fn open(&self, what: &PaneOpen, cols: u16, rows: u16, feed: TermFeed) -> Result<Box<dyn RemotePty>, String> {
        let hub = self.slot.wait_hub(READY_WAIT).ok_or_else(|| "core not ready".to_owned())?;
        let pane = hub.open(&term_open(what), cols, rows, sink(feed))?;
        Ok(Box::new(HubPane::new(pane, what.kills_on_close())))
    }

    fn open_as(&self, ident: &PaneIdent, what: &PaneOpen, cols: u16, rows: u16, feed: TermFeed) -> Result<Box<dyn RemotePty>, String> {
        let hub = self.slot.wait_hub(READY_WAIT).ok_or_else(|| "core not ready".to_owned())?;
        let id = host_core::facade::PaneIdent { key: ident.key.clone(), session: ident.session.clone(), fork: ident.fork, name: ident.name.clone(), account: ident.account.clone() };
        let pane = hub.open_keyed(&term_open(what), &id, cols, rows, sink(feed))?;
        Ok(Box::new(HubPane::new(pane, what.kills_on_close())))
    }

    fn view(&self, owner: &str, wait: Duration) -> Option<Box<dyn RemotePty>> {
        let hub = self.slot.wait_hub(READY_WAIT)?;
        let (tx, rx) = std::sync::mpsc::channel();
        let pane = hub.open(&TermOpen::Attach { id: owner.to_owned(), view: true }, 0, 0, view_sink(tx)).ok()?;
        match rx.recv_timeout(wait) {
            Ok(true) => Some(Box::new(HubPane::new(pane, false))),
            _ => {
                pane.detach();
                None
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shells_spawn_and_sessions_attach_as_owner() {
        assert_eq!(term_open(&PaneOpen::Attach("p1".into())), TermOpen::Attach { id: "p1".into(), view: false });
        assert_eq!(term_open(&PaneOpen::Shell(Some("/tmp".into()))), TermOpen::Shell { cwd: Some("/tmp".into()) });
        let agent = PaneOpen::Agent { preset: "codex".into(), cwd: Some("/r".into()), model: Some("gpt-5".into()), permission: Some("read-only".into()), effort: None, resume: None };
        assert_eq!(term_open(&agent), TermOpen::Agent { preset: "codex".into(), cwd: Some("/r".into()), model: Some("gpt-5".into()), permission: Some("read-only".into()), effort: None, resume: None });
        let resumed = PaneOpen::Agent { preset: "claude".into(), cwd: Some("/r".into()), model: None, permission: None, effort: None, resume: Some("0f8fad5b-d9cb-469f-a165-70867728950e".into()) };
        assert_eq!(term_open(&resumed), TermOpen::Agent { preset: "claude".into(), cwd: Some("/r".into()), model: None, permission: None, effort: None, resume: Some("0f8fad5b-d9cb-469f-a165-70867728950e".into()) });
        assert!(agent.kills_on_close() && PaneOpen::Shell(None).kills_on_close() && !PaneOpen::Attach("p".into()).kills_on_close());
        let (tx, rx) = std::sync::mpsc::channel();
        let v = view_sink(tx);
        v(TermEvent::Data(b"x".to_vec()));
        assert!(rx.try_recv().is_err());
        v(TermEvent::Ready { id: "p".into(), pid: 1, cwd: "/".into(), replay: false, cols: 80, rows: 24 });
        v(TermEvent::Gone);
        assert_eq!(rx.try_recv().ok(), Some(true));
        assert!(rx.try_recv().is_err());
        let (tx, rx) = async_channel::bounded(4);
        let feed = TermFeed::new(20, 4, tx);
        let s = sink(feed);
        s(TermEvent::Data(b"hi".to_vec()));
        assert!(rx.try_recv().is_ok());
        s(TermEvent::Gone);
        assert!(rx.try_recv().is_ok());
    }

    #[test]
    fn size_and_command_marks_land_in_the_feed() {
        let (tx, _rx) = async_channel::bounded(4);
        let feed = TermFeed::new(20, 4, tx);
        let s = sink(feed.clone());
        s(TermEvent::Ready { id: "p".into(), pid: 1, cwd: "/".into(), replay: false, cols: 100, rows: 40 });
        assert_eq!(feed.marks().lock().host_size, Some((100, 40)));
        s(TermEvent::Resized { cols: 90, rows: 30 });
        assert_eq!(feed.marks().lock().host_size, Some((90, 30)));
        let delta = host_core::facade::MarksDelta { running: Some(3), running_changed: true, ..Default::default() };
        s(TermEvent::Marks(delta));
        assert_eq!(feed.marks().lock().running, Some(3));
        s(TermEvent::Marks(host_core::facade::MarksDelta::default()));
        assert_eq!(feed.marks().lock().running, Some(3));
    }

    struct Wire(Arc<parking_lot::Mutex<Vec<u8>>>);

    impl RemotePty for Wire {
        fn input(&self, data: &[u8]) -> bool {
            self.0.lock().extend_from_slice(data);
            true
        }
        fn resize(&self, _cols: u16, _rows: u16) {}
        fn close(&self) {}
    }

    #[test]
    fn replayed_bytes_only_paint_and_never_answer_or_copy() {
        let (tx, _rx) = async_channel::bounded(4);
        let feed = TermFeed::new(20, 4, tx);
        let wire = Arc::new(parking_lot::Mutex::new(Vec::new()));
        let session = crate::term::session::TermSession::remote(&feed, Box::new(Wire(wire.clone())));
        let s = sink(feed);
        s(TermEvent::Ready { id: "p".into(), pid: 1, cwd: "/".into(), replay: true, cols: 20, rows: 4 });
        s(TermEvent::Data(b"old\x1b[6n\x1b]52;c;aGk=\x07".to_vec()));
        assert!(session.answer_queries().is_empty());
        assert!(wire.lock().is_empty());
        assert!(session.model().screen_text().contains("old"));
        s(TermEvent::Data(b"\x1b[6n".to_vec()));
        session.answer_queries();
        assert!(!wire.lock().is_empty());
        wire.lock().clear();
        s(TermEvent::Ready { id: "p".into(), pid: 1, cwd: "/".into(), replay: false, cols: 20, rows: 4 });
        s(TermEvent::Data(b"\x1b[6n".to_vec()));
        session.answer_queries();
        assert!(!wire.lock().is_empty());
    }

    #[test]
    fn a_pane_closes_once() {
        let closed = AtomicBool::new(false);
        assert!(first_close(&closed));
        assert!(!first_close(&closed));
        assert!(!first_close(&closed));
    }

    #[test]
    fn a_slot_without_core_never_blocks_long() {
        let host = HubHost::new(CoreSlot::new());
        host.slot.shutdown();
        let t = std::time::Instant::now();
        assert!(host.owner(&[1]).is_none());
        assert!(host.open(&PaneOpen::Shell(None), 80, 24, TermFeed::new(80, 24, async_channel::bounded(1).0)).is_err());
        assert!(host.view("p1", Duration::from_millis(50)).is_none());
        assert!(t.elapsed() < Duration::from_secs(1));
    }
}
