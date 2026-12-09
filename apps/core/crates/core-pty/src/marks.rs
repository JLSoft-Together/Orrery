use std::time::Instant;
use term_proto::osc::{Mark, OscScanner};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CmdEvent {
    Started { command: String },
    Finished { command: String, code: i64, ms: u64, cwd: Option<String> },
}

#[derive(Debug)]
pub struct CommandClock {
    nonce: String,
    command: String,
    started: Option<Instant>,
    cwd: Option<String>,
}

impl CommandClock {
    pub fn new(nonce: &str) -> Self {
        CommandClock { nonce: nonce.to_owned(), command: String::new(), started: None, cwd: None }
    }

    pub fn on_mark(&mut self, mark: Mark, now: Instant) -> Option<CmdEvent> {
        match mark {
            Mark::PromptStart => {
                self.started = None;
                self.command.clear();
                None
            }
            Mark::CommandStart | Mark::WorkingDir(_) | Mark::Hyperlink { .. } | Mark::Clipboard { .. } => None,
            Mark::CommandLine { command, nonce } => {
                if nonce.as_deref() == Some(self.nonce.as_str()) {
                    self.command = command.trim().to_owned();
                }
                None
            }
            Mark::Cwd(dir) => {
                self.cwd = Some(dir).filter(|d| !d.is_empty());
                None
            }
            Mark::Executed => {
                self.started = Some(now);
                Some(CmdEvent::Started { command: self.command.clone() })
            }
            Mark::Finished(code) => {
                let started = self.started.take();
                let command = std::mem::take(&mut self.command);
                let (start, code) = (started?, code?);
                let ms = u64::try_from(now.saturating_duration_since(start).as_millis()).unwrap_or(u64::MAX);
                Some(CmdEvent::Finished { command, code, ms, cwd: self.cwd.clone() })
            }
        }
    }
}

#[derive(Debug)]
pub struct Marks {
    scanner: OscScanner,
    clock: CommandClock,
}

impl Marks {
    pub fn new(nonce: &str) -> Self {
        Marks { scanner: OscScanner::default(), clock: CommandClock::new(nonce) }
    }

    pub fn feed(&mut self, chunk: &[u8], now: Instant) -> Vec<CmdEvent> {
        let marks = self.scanner.push(chunk);
        marks.into_iter().filter_map(|m| self.clock.on_mark(m, now)).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn the_clock_reports_start_and_end_with_exit_code_time_and_cwd() {
        let t0 = Instant::now();
        let mut m = Marks::new("n0nce");
        assert!(m.feed(b"\x1b]633;P;Cwd=/w\x07\x1b]633;A\x07$ \x1b]633;B\x07", t0).is_empty());
        let started = m.feed(b"\x1b]633;E;sleep 12;n0nce\x07\x1b]633;C\x07", t0);
        assert_eq!(started, vec![CmdEvent::Started { command: "sleep 12".into() }]);
        let done = m.feed(b"\x1b]633;D;0\x07", t0 + Duration::from_millis(12_345));
        assert_eq!(done, vec![CmdEvent::Finished { command: "sleep 12".into(), code: 0, ms: 12_345, cwd: Some("/w".into()) }]);
    }

    #[test]
    fn a_command_line_without_the_nonce_is_not_trusted() {
        let t0 = Instant::now();
        let mut m = Marks::new("n0nce");
        m.feed(b"\x1b]633;A\x07\x1b]633;E;rm -rf;evil\x07\x1b]633;C\x07", t0);
        let done = m.feed(b"\x1b]633;D;1\x07", t0);
        assert_eq!(done, vec![CmdEvent::Finished { command: String::new(), code: 1, ms: 0, cwd: None }]);
    }

    #[test]
    fn nothing_ran_means_no_finished_event() {
        let t0 = Instant::now();
        let mut m = Marks::new("n");
        assert!(m.feed(b"\x1b]633;A\x07\x1b]633;D\x07\x1b]633;A\x07\x1b]633;D;0\x07", t0).is_empty());
        m.feed(b"\x1b]633;C\x07", t0);
        assert!(m.feed(b"\x1b]633;D\x07", t0).is_empty());
    }
}
