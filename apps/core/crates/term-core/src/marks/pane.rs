use term_proto::osc::Mark;

use super::prompt::{output_prompt, PromptFacts};
use super::text::range_text;
use super::tracker::{CommandTracker, ShellCommand};
use super::REPLAY_MS;
use crate::anchor::row_hash;
use crate::model::{MarkAt, TermModel};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FinishedCommand {
    pub id: u64,
    pub trusted: bool,
    pub command: String,
    pub exit_code: i64,
    pub elapsed_ms: u64,
    pub ended_at: u64,
    pub line: i64,
    pub hash: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RunBlock {
    Untrusted,
    Multiline,
    Busy,
    Unknown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JumpTo {
    Line(i64),
    Bottom,
    Stay,
}

#[derive(Debug, Default)]
pub struct ShellMarks {
    tracker: CommandTracker,
    nonce: Option<String>,
    replay_until: u64,
    at_prompt: bool,
}

impl ShellMarks {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_max(max: usize) -> Self {
        ShellMarks { tracker: CommandTracker::new(max), ..Self::default() }
    }

    pub fn attach(&mut self, si: Option<&str>, replay: bool, now: u64) {
        self.nonce = si.map(str::to_owned);
        self.replay_until = if replay { now + REPLAY_MS } else { 0 };
    }

    pub fn reset(&mut self) {
        self.tracker.clear();
        self.at_prompt = false;
        self.nonce = None;
    }

    pub fn is_active(&self) -> bool {
        self.nonce.is_some()
    }

    pub fn at_prompt(&self) -> bool {
        self.at_prompt
    }

    pub fn tracker(&self) -> &CommandTracker {
        &self.tracker
    }

    pub fn get(&self, id: u64) -> Option<&ShellCommand> {
        self.tracker.get(id)
    }

    pub fn running_id(&self) -> Option<u64> {
        self.tracker.current().filter(|c| c.executed_at.is_some()).map(|c| c.id)
    }

    pub fn take_dropped(&mut self) -> Vec<u64> {
        self.tracker.take_dropped()
    }

    pub fn feed(&mut self, model: &TermModel, marks: &[MarkAt], now: u64) -> Vec<FinishedCommand> {
        marks.iter().filter_map(|m| self.on_mark(model, m, now)).collect()
    }

    pub fn on_mark(&mut self, model: &TermModel, at: &MarkAt, now: u64) -> Option<FinishedCommand> {
        if !self.is_active() || at.alt {
            return None;
        }
        match &at.mark {
            Mark::CommandLine { command, nonce } => {
                let trusted = self.nonce.is_some() && nonce.as_deref() == self.nonce.as_deref();
                self.tracker.command_line(command, trusted);
                None
            }
            Mark::PromptStart => {
                self.at_prompt = true;
                self.tracker.prompt_start(at.line);
                None
            }
            Mark::CommandStart => {
                self.at_prompt = true;
                self.tracker.command_start(at.line, at.col);
                None
            }
            Mark::Executed => {
                self.at_prompt = false;
                let oldest = model.oldest_abs();
                self.tracker.executed(at.line, now, |cur| match cur.start {
                    Some(s) if s >= oldest => range_text(model, s, at.line, cur.start_x),
                    _ => String::new(),
                });
                None
            }
            Mark::Finished(code) => self.finished(model, *code, at.line, now),
            _ => None,
        }
    }

    fn finished(&mut self, model: &TermModel, code: Option<i64>, line: i64, now: u64) -> Option<FinishedCommand> {
        let replaying = now < self.replay_until;
        let oldest = model.oldest_abs();
        let cmd = self.tracker.finished(code, line, now, replaying)?;
        if replaying {
            return None;
        }
        let line = cmd.line(oldest);
        let hash = model.line_text(line).map_or(0, |t| row_hash(&t));
        Some(FinishedCommand {
            id: cmd.id,
            trusted: cmd.trusted,
            command: cmd.command.clone(),
            exit_code: cmd.exit_code.unwrap_or_default(),
            elapsed_ms: cmd.elapsed_ms.unwrap_or_default(),
            ended_at: cmd.ended_at.unwrap_or(now),
            line,
            hash,
        })
    }

    pub fn prune(&mut self, model: &TermModel) -> usize {
        self.tracker.prune(model.oldest_abs())
    }

    pub fn output_of(&self, model: &TermModel, id: u64) -> String {
        let Some(cmd) = self.tracker.get(id) else {
            return String::new();
        };
        let oldest = model.oldest_abs();
        match (cmd.output, cmd.end) {
            (Some(o), Some(e)) if o >= oldest && e >= oldest => range_text(model, o, e, 0).trim_end().to_owned(),
            _ => String::new(),
        }
    }

    pub fn agent_prompt(&self, model: &TermModel, id: u64, place: &str) -> Option<String> {
        let cmd = self.tracker.get(id)?;
        let facts = PromptFacts { command: &cmd.command, exit_code: cmd.exit_code, elapsed_ms: cmd.elapsed_ms };
        Some(output_prompt(facts, &self.output_of(model, id), place))
    }

    pub fn run_block(&self, id: u64, running: bool) -> Option<RunBlock> {
        let Some(cmd) = self.tracker.get(id) else {
            return Some(RunBlock::Unknown);
        };
        if !cmd.trusted {
            Some(RunBlock::Untrusted)
        } else if cmd.is_multiline() {
            Some(RunBlock::Multiline)
        } else if !self.at_prompt || !running {
            Some(RunBlock::Busy)
        } else {
            None
        }
    }

    pub fn run_again(&self, id: u64, running: bool) -> Result<Vec<u8>, RunBlock> {
        if let Some(block) = self.run_block(id, running) {
            return Err(block);
        }
        let cmd = self.tracker.get(id).ok_or(RunBlock::Unknown)?;
        let mut out = cmd.command.clone().into_bytes();
        out.push(b'\r');
        Ok(out)
    }

    pub fn jump(&self, model: &TermModel, view_top: i64, dir: i8) -> Option<JumpTo> {
        if model.is_alt_screen() || self.tracker.is_empty() {
            return None;
        }
        match self.tracker.near(view_top, dir, model.oldest_abs()) {
            Some(c) => Some(JumpTo::Line(c.line(model.oldest_abs()))),
            None if dir > 0 => Some(JumpTo::Bottom),
            None => Some(JumpTo::Stay),
        }
    }
}
