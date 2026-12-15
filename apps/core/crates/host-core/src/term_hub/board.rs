use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, Weak};

use super::track::Track;
use term_core::client::PtyClient;
use term_core::menu::{SeenMenu, TermMenu};

use crate::sync::lock;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BoardMenu {
    pub menu: TermMenu,
    pub question: String,
    pub since_ms: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BoardPane {
    pub id: String,
    pub pid: u32,
    pub running: bool,
    pub menu: Option<BoardMenu>,
}

struct Entry {
    pid: u32,
    links: usize,
    running: bool,
    own: Option<Weak<PtyClient>>,
    menu: Option<BoardMenu>,
    track: Option<Weak<Mutex<Track>>>,
    exit: Option<i64>,
}

pub type BoardListener = Arc<dyn Fn() + Send + Sync>;

#[derive(Default)]
pub struct TermBoard {
    entries: Mutex<HashMap<String, Entry>>,
    rev: AtomicU64,
    listener: Mutex<Option<BoardListener>>,
}

impl TermBoard {
    fn changed(&self) {
        self.rev.fetch_add(1, Ordering::SeqCst);
        let f = lock(&self.listener).clone();
        if let Some(f) = f {
            f();
        }
    }

    pub fn rev(&self) -> u64 {
        self.rev.load(Ordering::SeqCst)
    }

    pub fn on_change(&self, f: Option<BoardListener>) {
        *lock(&self.listener) = f;
    }

    pub fn register(&self, id: &str, pid: u32, own: Option<Weak<PtyClient>>, track: Option<Weak<Mutex<Track>>>) {
        {
            let mut map = lock(&self.entries);
            let e = map.entry(id.to_owned()).or_insert(Entry { pid, links: 0, running: true, own: None, menu: None, track: None, exit: None });
            e.pid = pid;
            e.links += 1;
            e.running = true;
            e.exit = None;
            if own.is_some() {
                e.own = own;
                e.track = track;
            } else if e.track.as_ref().is_none_or(|t| t.strong_count() == 0) {
                e.track = track;
            }
        }
        self.changed();
    }

    pub fn exited(&self, id: &str, code: i64) {
        let hit = lock(&self.entries).get_mut(id).map(|e| {
            e.running = false;
            e.exit = Some(code);
            e.menu = None;
        });
        if hit.is_some() {
            self.changed();
        }
    }

    pub fn release(&self, id: &str) {
        let removed = {
            let mut map = lock(&self.entries);
            match map.get_mut(id) {
                Some(e) if e.links > 1 => {
                    e.links -= 1;
                    false
                }
                Some(_) => map.remove(id).is_some(),
                None => false,
            }
        };
        if removed {
            self.changed();
        }
    }

    pub fn set_menu(&self, id: &str, seen: Option<SeenMenu>, now_ms: u64) {
        let hit = lock(&self.entries).get_mut(id).map(|e| {
            let since = e.menu.as_ref().filter(|m| seen.as_ref().is_some_and(|s| s.menu == m.menu)).map_or(now_ms, |m| m.since_ms);
            e.menu = seen.map(|s| BoardMenu { menu: s.menu, question: s.question, since_ms: since });
        });
        if hit.is_some() {
            self.changed();
        }
    }

    pub fn owner_of(&self, pid: u32) -> Option<String> {
        if pid == 0 {
            return None;
        }
        lock(&self.entries).iter().find(|(_, e)| e.pid == pid).map(|(id, _)| id.clone())
    }

    pub fn pane(&self, id: &str) -> Option<BoardPane> {
        lock(&self.entries).get(id).map(|e| BoardPane { id: id.to_owned(), pid: e.pid, running: e.running, menu: e.menu.clone() })
    }

    pub fn panes(&self) -> Vec<BoardPane> {
        let mut out: Vec<BoardPane> = lock(&self.entries).iter().map(|(id, e)| BoardPane { id: id.clone(), pid: e.pid, running: e.running, menu: e.menu.clone() }).collect();
        out.sort_by(|a, b| a.id.cmp(&b.id));
        out
    }

    fn track_of(&self, id: &str) -> Option<Arc<Mutex<Track>>> {
        lock(&self.entries).get(id).and_then(|e| e.track.as_ref()).and_then(Weak::upgrade)
    }

    pub fn tail(&self, id: &str, lines: usize) -> Option<String> {
        let track = self.track_of(id)?;
        let text = lock(&track).tail(lines);
        Some(text)
    }

    pub fn shell_exit(&self, id: &str) -> Option<i64> {
        if let Some(code) = self.track_of(id).and_then(|t| lock(&t).last_exit()) {
            return Some(code);
        }
        lock(&self.entries).get(id).and_then(|e| e.exit)
    }

    pub fn client(&self, id: &str) -> Option<Arc<PtyClient>> {
        lock(&self.entries).get(id).and_then(|e| e.own.as_ref()).and_then(Weak::upgrade)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::AtomicUsize;

    #[test]
    fn panes_are_counted_by_link_and_found_by_pid() {
        let board = TermBoard::default();
        let calls = Arc::new(AtomicUsize::new(0));
        let c = calls.clone();
        board.on_change(Some(Arc::new(move || {
            c.fetch_add(1, Ordering::SeqCst);
        })));
        board.register("p1", 42, None, None);
        board.register("p1", 42, None, None);
        assert_eq!(board.owner_of(42).as_deref(), Some("p1"));
        assert!(board.owner_of(0).is_none());
        board.release("p1");
        assert!(board.pane("p1").is_some());
        board.exited("p1", 0);
        assert!(!board.pane("p1").unwrap().running);
        board.release("p1");
        assert!(board.pane("p1").is_none());
        assert_eq!(calls.load(Ordering::SeqCst), 4);
        assert!(board.client("p1").is_none());
    }

    #[test]
    fn tail_and_shell_exit_read_the_registered_track_then_the_process_exit() {
        let board = TermBoard::default();
        let track = Arc::new(Mutex::new(Track::new(40, 6)));
        board.register("p1", 7, None, Some(Arc::downgrade(&track)));
        assert_eq!(board.shell_exit("p1"), None);
        assert_eq!(board.tail("p1", 5).as_deref(), Some(""));
        {
            let mut t = lock(&track);
            t.ready(Some("n1"), false, 1_000);
            t.feed(b"\x1b]633;A\x07$ \x1b]633;B\x07\x1b]633;E;make;n1\x07\x1b]633;C\x07\r\nbuilt ok\r\n\x1b]633;D;3\x07", 2_000);
        }
        assert_eq!(board.tail("p1", 5).unwrap(), "$\nbuilt ok");
        assert_eq!(board.shell_exit("p1"), Some(3));
        assert!(board.tail("nope", 5).is_none());
        board.register("p2", 8, None, None);
        assert_eq!(board.shell_exit("p2"), None);
        board.exited("p2", 9);
        assert_eq!(board.shell_exit("p2"), Some(9));
        drop(track);
        assert!(board.tail("p1", 5).is_none());
    }
}
