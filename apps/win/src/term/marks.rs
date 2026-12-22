use parking_lot::Mutex;
use std::sync::Arc;
use term_core::history::CmdEntry;

pub const HISTORY_QUEUE_MAX: usize = 200;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CmdMark {
    pub command: String,
    pub exit_code: i64,
    pub elapsed_ms: u64,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PaneMarks {
    pub host_size: Option<(u16, u16)>,
    pub last: Option<CmdMark>,
    pub running: Option<u64>,
    pub finished: u64,
    pub pid: Option<u32>,
    pub cwd: Option<String>,
    pub history: Vec<CmdEntry>,
}

impl PaneMarks {
    pub fn resized(&mut self, cols: u16, rows: u16) {
        if cols > 0 && rows > 0 {
            self.host_size = Some((cols, rows));
        }
    }

    pub fn finished(&mut self, done: impl IntoIterator<Item = CmdMark>) {
        for m in done {
            self.finished += 1;
            self.last = Some(m);
        }
    }

    pub fn running(&mut self, now: Option<u64>) {
        self.running = now;
    }

    pub fn queue_history(&mut self, list: impl IntoIterator<Item = CmdEntry>) {
        self.history.extend(list);
        let extra = self.history.len().saturating_sub(HISTORY_QUEUE_MAX);
        self.history.drain(..extra);
    }

    pub fn take_history(&mut self) -> Vec<CmdEntry> {
        std::mem::take(&mut self.history)
    }

    pub fn failed_last(&self) -> bool {
        self.last.as_ref().is_some_and(|m| m.exit_code != 0)
    }
}

pub type SharedMarks = Arc<Mutex<PaneMarks>>;

#[cfg(test)]
mod tests {
    use super::*;

    fn mark(cmd: &str, code: i64) -> CmdMark {
        CmdMark { command: cmd.into(), exit_code: code, elapsed_ms: 5 }
    }

    #[test]
    fn host_size_ignores_zero_and_marks_keep_the_latest_command() {
        let mut m = PaneMarks::default();
        m.resized(0, 24);
        assert_eq!(m.host_size, None);
        m.resized(120, 30);
        assert_eq!(m.host_size, Some((120, 30)));
        m.finished([mark("ls", 0), mark("cargo test", 101)]);
        assert_eq!((m.finished, m.last.as_ref().map(|l| l.command.as_str())), (2, Some("cargo test")));
        assert!(m.failed_last());
        m.finished([mark("true", 0)]);
        assert!(!m.failed_last());
        m.running(Some(9));
        assert_eq!(m.running, Some(9));
    }
}
