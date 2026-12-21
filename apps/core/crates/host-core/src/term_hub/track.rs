use std::time::{SystemTime, UNIX_EPOCH};

use term_core::anchor::row_hash;
use term_core::bookmarks::{Bookmark, TermBookmarks, Toggle};
use term_core::history::{finish_plan, CmdEntry};
use term_core::marks::{FinishedCommand, ShellMarks};
use term_core::menu::{holds_only, read_screen, scan_screen, Gate, MenuState, ScreenAsk, SeenMenu, MENU_THROTTLE_MS};
use term_core::{ModelConfig, TermModel};

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MarksDelta {
    pub finished: Vec<FinishedCommand>,
    pub dropped: Vec<u64>,
    pub running: Option<u64>,
    pub running_changed: bool,
    pub bookmarks: Vec<Bookmark>,
    pub bookmarks_dropped: Vec<u64>,
    pub history: Vec<CmdEntry>,
}

impl MarksDelta {
    pub fn is_empty(&self) -> bool {
        !self.running_changed && self.finished.is_empty() && self.dropped.is_empty() && self.bookmarks.is_empty() && self.bookmarks_dropped.is_empty() && self.history.is_empty()
    }
}

pub const QUIET_MS: u64 = 100;

pub fn wall_ms() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_millis() as u64)
}

pub struct Track {
    pub model: TermModel,
    pub marks: ShellMarks,
    pub bookmarks: TermBookmarks,
    pub menu: MenuState,
    running: Option<u64>,
    last_exit: Option<i64>,
    cols: u16,
    rows: u16,
    last_output: Option<u64>,
}

impl Track {
    pub fn new(cols: u16, rows: u16) -> Track {
        Track { model: TermModel::new(ModelConfig::new(cols.max(2), rows.max(1))), marks: ShellMarks::new(), bookmarks: TermBookmarks::new(), menu: MenuState::new(), running: None, last_exit: None, cols: cols.max(2), rows: rows.max(1), last_output: None }
    }

    pub fn last_exit(&self) -> Option<i64> {
        self.last_exit
    }

    pub fn tail(&self, lines: usize) -> String {
        self.model.snapshot_text(lines)
    }

    pub fn size(&self) -> (u16, u16) {
        (self.cols, self.rows)
    }

    pub fn ready(&mut self, si: Option<&str>, replay: bool, now: u64) {
        self.marks.attach(si, replay, now);
    }

    pub fn reset(&mut self) -> MarksDelta {
        self.marks.reset();
        self.bookmarks.clear();
        self.running = None;
        self.last_output = None;
        self.menu.detach();
        MarksDelta { dropped: self.marks.take_dropped(), bookmarks_dropped: self.bookmarks.list_mut().take_dropped(), ..MarksDelta::default() }
    }

    pub fn resize(&mut self, cols: u16, rows: u16) {
        self.cols = cols.max(2);
        self.rows = rows.max(1);
        self.model.resize(self.cols, self.rows);
    }

    pub fn feed(&mut self, bytes: &[u8], now: u64) -> MarksDelta {
        let at = self.model.feed(bytes);
        let finished = self.marks.feed(&self.model, &at, now);
        self.marks.prune(&self.model);
        let oldest = self.model.oldest_abs();
        self.bookmarks.list_mut().prune(oldest);
        let mut out = MarksDelta::default();
        for done in &finished {
            let plan = finish_plan(done, self.marks.is_active(), true);
            if let Some((line, code)) = plan.error_bookmark {
                if let Some(id) = self.bookmarks.add_error(line, code) {
                    self.stamp_hash(id, line);
                    out.bookmarks.extend(self.bookmarks.list().get(id).cloned());
                }
            }
            out.history.extend(plan.history);
        }
        if let Some(last) = finished.last() {
            self.last_exit = Some(last.exit_code);
        }
        out.finished = finished;
        out.dropped = self.marks.take_dropped();
        out.bookmarks_dropped = self.bookmarks.list_mut().take_dropped();
        let running = self.marks.running_id();
        out.running = running;
        if running != self.running {
            self.running = running;
            out.running_changed = true;
        }
        if !at.is_empty() || !bytes.is_empty() {
            self.menu.schedule(now, MENU_THROTTLE_MS);
            self.last_output = Some(now);
        }
        out
    }

    fn stamp_hash(&mut self, id: u64, line: i64) {
        let hash = self.model.line_text(line).map_or(0, |t| row_hash(&t));
        self.bookmarks.list_mut().set_hash(id, hash);
    }

    pub fn toggle_bookmark(&mut self, line: i64) -> Toggle {
        let t = self.bookmarks.toggle(line);
        if let Toggle::Added(id) = t {
            self.stamp_hash(id, line);
        }
        t
    }

    pub fn bookmarks(&self) -> Vec<Bookmark> {
        self.bookmarks.list().sorted().into_iter().cloned().collect()
    }

    pub fn menu_deadline(&self) -> Option<u64> {
        self.menu.deadline()
    }

    pub fn read_now(&self, now: u64) -> (ScreenAsk, Option<SeenMenu>) {
        if !self.quiet(now) {
            return (ScreenAsk::Unread, None);
        }
        scan_screen(&read_screen(&self.model))
    }

    pub fn typed_now(&self, text: &str, now: u64) -> bool {
        self.quiet(now) && holds_only(&read_screen(&self.model), text)
    }

    fn quiet(&self, now: u64) -> bool {
        self.last_output.is_some_and(|at| now >= at + QUIET_MS)
    }

    pub fn poll_menu(&mut self, now: u64) -> Option<(ScreenAsk, Option<SeenMenu>)> {
        let model = &self.model;
        let tick = self.menu.poll(now, Gate { enabled: false, observe: true }, || read_screen(model))?;
        (tick.seen_changed || tick.ask_changed).then(|| (self.menu.ask(), self.menu.seen().cloned()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_failed_shell_command_adds_an_error_bookmark_and_a_history_entry() {
        let mut t = Track::new(80, 24);
        t.ready(Some("n1"), false, 1_000);
        let mut bytes = Vec::new();
        bytes.extend_from_slice(b"\x1b]633;A\x07$ \x1b]633;B\x07");
        bytes.extend_from_slice(b"\x1b]633;E;false;n1\x07\x1b]633;C\x07\r\n");
        bytes.extend_from_slice(b"\x1b]633;D;2\x07");
        let d = t.feed(&bytes, 2_000);
        assert_eq!(d.finished.len(), 1, "{d:?}");
        assert_eq!(d.finished[0].exit_code, 2);
        assert_eq!(d.history.len(), 1);
        assert_eq!(d.history[0].cmd, "false");
        assert_eq!(d.bookmarks.len(), 1);
        assert_eq!(t.bookmarks().len(), 1);
        let cleared = t.reset();
        assert_eq!(cleared.bookmarks_dropped.len(), 1);
        assert_eq!(t.size(), (80, 24));
    }

    #[test]
    fn bookmarks_and_finished_commands_carry_the_row_hash() {
        let mut t = Track::new(80, 24);
        t.ready(Some("n1"), false, 1_000);
        let mut bytes = Vec::new();
        bytes.extend_from_slice(b"\x1b]633;A\x07$ \x1b]633;B\x07");
        bytes.extend_from_slice(b"\x1b]633;E;false;n1\x07false\x1b]633;C\x07\r\n");
        bytes.extend_from_slice(b"\x1b]633;D;2\x07hello world\r\n");
        let d = t.feed(&bytes, 2_000);
        let done = &d.finished[0];
        assert_ne!(done.hash, 0);
        assert_eq!(done.hash, row_hash("$ false"));
        assert_eq!(d.bookmarks[0].hash, done.hash);
        let Toggle::Added(id) = t.toggle_bookmark(done.line + 1) else { panic!("not added") };
        let b = t.bookmarks().into_iter().find(|b| b.id == id).expect("bookmark");
        assert_eq!(b.hash, row_hash("hello world"));
    }

    #[test]
    fn a_numbered_menu_on_screen_is_seen_after_the_throttle() {
        let mut t = Track::new(80, 24);
        let screen = "Do you want to proceed?\r\n\u{276f} 1. Yes\r\n  2. No, and tell Claude what to do differently (esc)\r\n\r\nEnter to confirm \u{b7} Esc to cancel\r\n";
        t.feed(screen.as_bytes(), 0);
        assert!(t.poll_menu(10).is_none());
        let seen = t.poll_menu(MENU_THROTTLE_MS + 1).and_then(|(_, seen)| seen).expect("menu");
        assert_eq!(seen.menu.items.len(), 2);
        assert!(t.poll_menu(MENU_THROTTLE_MS * 3).is_none());
    }
}
