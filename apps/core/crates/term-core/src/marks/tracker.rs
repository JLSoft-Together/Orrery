use std::collections::VecDeque;

use super::redact::js_trim;
use super::{COMMANDS_MAX, COMMAND_TEXT_MAX};

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ShellCommand {
    pub id: u64,
    pub prompt: Option<i64>,
    pub start: Option<i64>,
    pub start_x: u16,
    pub output: Option<i64>,
    pub end: Option<i64>,
    pub command: String,
    pub trusted: bool,
    pub executed_at: Option<u64>,
    pub ended_at: Option<u64>,
    pub exit_code: Option<i64>,
    pub elapsed_ms: Option<u64>,
}

impl ShellCommand {
    fn new(id: u64) -> Self {
        ShellCommand { id, ..Default::default() }
    }

    pub fn anchor(&self) -> Option<i64> {
        self.prompt.or(self.start).or(self.output)
    }

    pub fn line(&self, oldest: i64) -> i64 {
        match self.anchor() {
            Some(l) if l >= oldest => l,
            _ => -1,
        }
    }

    pub fn is_multiline(&self) -> bool {
        self.command.contains('\n')
    }
}

fn cap_chars(text: &str, max: usize) -> String {
    text.chars().take(max).collect()
}

#[derive(Debug)]
pub struct CommandTracker {
    done: VecDeque<ShellCommand>,
    pending: Option<ShellCommand>,
    seq: u64,
    max: usize,
    dropped: Vec<u64>,
}

impl Default for CommandTracker {
    fn default() -> Self {
        Self::new(COMMANDS_MAX)
    }
}

impl CommandTracker {
    pub fn new(max: usize) -> Self {
        CommandTracker { done: VecDeque::new(), pending: None, seq: 0, max, dropped: Vec::new() }
    }

    pub fn done(&self) -> impl ExactSizeIterator<Item = &ShellCommand> + DoubleEndedIterator {
        self.done.iter()
    }

    pub fn len(&self) -> usize {
        self.done.len()
    }

    pub fn is_empty(&self) -> bool {
        self.done.is_empty()
    }

    pub fn get(&self, id: u64) -> Option<&ShellCommand> {
        self.done.iter().find(|c| c.id == id)
    }

    pub fn current(&self) -> Option<&ShellCommand> {
        self.pending.as_ref()
    }

    pub fn take_dropped(&mut self) -> Vec<u64> {
        std::mem::take(&mut self.dropped)
    }

    fn next_id(&mut self) -> u64 {
        self.seq += 1;
        self.seq
    }

    fn pending_mut(&mut self) -> &mut ShellCommand {
        if self.pending.is_none() {
            let id = self.next_id();
            self.pending = Some(ShellCommand::new(id));
        }
        self.pending.as_mut().expect("pending")
    }

    pub fn prompt_start(&mut self, line: i64) {
        let id = self.next_id();
        self.pending = Some(ShellCommand { prompt: Some(line), ..ShellCommand::new(id) });
    }

    pub fn command_start(&mut self, line: i64, x: u16) {
        let p = self.pending_mut();
        p.start = Some(line);
        p.start_x = x;
    }

    pub fn command_line(&mut self, command: &str, trusted: bool) {
        if let Some(p) = self.pending.as_mut() {
            p.command = command.to_owned();
            p.trusted = trusted;
        }
    }

    pub fn executed(&mut self, line: i64, now: u64, typed: impl FnOnce(&ShellCommand) -> String) {
        self.pending_mut();
        let p = self.pending.as_mut().expect("pending");
        p.output = Some(line);
        p.executed_at = Some(now);
        if js_trim(&p.command).is_empty() {
            let text = typed(p);
            p.command = cap_chars(js_trim(&text), COMMAND_TEXT_MAX);
            p.trusted = false;
        }
    }

    pub fn finished(&mut self, exit_code: Option<i64>, line: i64, now: u64, replaying: bool) -> Option<&ShellCommand> {
        let mut p = self.pending.take()?;
        let (Some(code), Some(executed_at), Some(_)) = (exit_code, p.executed_at, p.output) else {
            return None;
        };
        if js_trim(&p.command).is_empty() {
            return None;
        }
        p.end = Some(line);
        p.exit_code = Some(code);
        p.ended_at = Some(now);
        p.elapsed_ms = if replaying { None } else { Some(now.saturating_sub(executed_at)) };
        let id = p.id;
        self.done.push_back(p);
        while self.done.len() > self.max {
            if let Some(old) = self.done.pop_front() {
                self.dropped.push(old.id);
            }
        }
        self.get(id)
    }

    pub fn drop_cmd(&mut self, id: u64) -> bool {
        let Some(i) = self.done.iter().position(|c| c.id == id) else {
            return false;
        };
        self.done.remove(i);
        self.dropped.push(id);
        true
    }

    pub fn clear(&mut self) {
        self.pending = None;
        while let Some(c) = self.done.pop_front() {
            self.dropped.push(c.id);
        }
    }

    pub fn prune(&mut self, oldest: i64) -> usize {
        let before = self.done.len();
        let mut kept = VecDeque::with_capacity(before);
        for c in self.done.drain(..) {
            if c.output.is_some_and(|o| o < oldest) {
                self.dropped.push(c.id);
            } else {
                kept.push_back(c);
            }
        }
        self.done = kept;
        before - self.done.len()
    }

    pub fn near(&self, line: i64, dir: i8, oldest: i64) -> Option<&ShellCommand> {
        let mut best: Option<(&ShellCommand, i64)> = None;
        for c in &self.done {
            let at = c.line(oldest);
            if at < 0 {
                continue;
            }
            let better = match best {
                None => true,
                Some((_, b)) => (dir < 0 && at > b) || (dir > 0 && at < b),
            };
            if ((dir < 0 && at < line) || (dir > 0 && at > line)) && better {
                best = Some((c, at));
            }
        }
        best.map(|(c, _)| c)
    }
}
