use super::view::TerminalView;
use alacritty_terminal::term::TermMode;
use gpui::Context;
use term_core::marks::ShellMarks;
use term_core::{MarkAt, TermModel};

pub const PASTE_START: &str = "\x1b[200~";
pub const PASTE_END: &str = "\x1b[201~";

pub struct PromptScan {
    marks: ShellMarks,
    integrated: bool,
}

impl Default for PromptScan {
    fn default() -> Self {
        let mut marks = ShellMarks::new();
        marks.attach(Some(""), false, 0);
        PromptScan { marks, integrated: false }
    }
}

impl PromptScan {
    pub fn feed(&mut self, model: &TermModel, at: &[MarkAt]) {
        for m in at {
            let _ = self.marks.on_mark(model, m, 0);
            self.integrated |= self.marks.at_prompt() || self.marks.running_id().is_some();
        }
        self.marks.prune(model);
    }

    pub fn integrated(&self) -> bool {
        self.integrated
    }

    pub fn at_prompt(&self) -> bool {
        self.marks.at_prompt()
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Facts {
    pub shell: bool,
    pub live: bool,
    pub normal_buffer: bool,
    pub running: bool,
    pub integrated: bool,
    pub at_prompt: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Block {
    NotShell,
    Unavailable,
    Busy,
    NoIntegration,
    Multiline,
    Empty,
}

impl Block {
    pub fn key(self) -> &'static str {
        match self {
            Block::NotShell => "x4.block.notShell",
            Block::Unavailable => "x4.block.unavailable",
            Block::Busy => "x4.block.busy",
            Block::NoIntegration => "x4.block.noIntegration",
            Block::Multiline => "x4.block.multiline",
            Block::Empty => "x4.block.empty",
        }
    }
}

pub fn gate_insert(f: &Facts) -> Result<(), Block> {
    if !f.shell {
        return Err(Block::NotShell);
    }
    if !f.live {
        return Err(Block::Unavailable);
    }
    if !f.normal_buffer || f.running || (f.integrated && !f.at_prompt) {
        return Err(Block::Busy);
    }
    Ok(())
}

pub fn gate_run(f: &Facts) -> Result<(), Block> {
    gate_insert(f)?;
    if !f.integrated {
        return Err(Block::NoIntegration);
    }
    Ok(())
}

fn unify(cmd: &str) -> String {
    cmd.replace("\r\n", "\n").replace('\r', "\n")
}

fn strip_controls(text: &str) -> String {
    text.chars().filter(|c| matches!(c, '\t' | '\n') || !c.is_control()).collect()
}

pub fn insertion(cmd: &str, bracketed: bool) -> (String, bool) {
    let unified = unify(cmd);
    let body = unified.trim_end_matches('\n');
    let multi = body.contains('\n');
    let kept = if bracketed || !multi { body } else { body.split('\n').next().unwrap_or_default() };
    (strip_controls(kept), multi && !bracketed)
}

pub fn runnable(cmd: &str) -> Result<String, Block> {
    let unified = unify(cmd);
    let line = unified.trim();
    if line.contains('\n') {
        return Err(Block::Multiline);
    }
    let clean = strip_controls(line).trim().to_owned();
    if clean.is_empty() { Err(Block::Empty) } else { Ok(clean) }
}

pub fn paste_wrap(text: &str, bracketed: bool) -> Vec<u8> {
    if bracketed { format!("{PASTE_START}{text}{PASTE_END}").into_bytes() } else { text.as_bytes().to_vec() }
}

impl TerminalView {
    pub(super) fn mode(&self) -> TermMode {
        self.session.as_ref().map_or_else(TermMode::empty, |s| *s.model().term().mode())
    }

    pub fn command_facts(&self, shell: bool) -> Facts {
        let Some(s) = &self.session else { return Facts { shell, ..Facts::default() } };
        let normal_buffer = !self.mode().contains(TermMode::ALT_SCREEN);
        let running = s.marks().lock().running.is_some();
        let (integrated, at_prompt) = {
            let prompt = s.prompt();
            let p = prompt.lock();
            (p.integrated(), p.at_prompt())
        };
        Facts { shell, live: s.is_live(), normal_buffer, running, integrated, at_prompt }
    }

    pub fn shell_pid(&self) -> Option<u32> {
        self.session.as_ref().and_then(|s| s.marks().lock().pid)
    }

    pub fn insert_command(&mut self, cmd: &str, shell: bool, cx: &mut Context<Self>) -> Result<bool, Block> {
        gate_insert(&self.command_facts(shell))?;
        let bracketed = self.mode().contains(TermMode::BRACKETED_PASTE);
        let (text, first_line_only) = insertion(cmd, bracketed);
        if text.is_empty() {
            return Err(Block::Empty);
        }
        self.send(&paste_wrap(&text, bracketed), cx);
        Ok(first_line_only)
    }

    pub fn run_command(&mut self, cmd: &str, shell: bool, cx: &mut Context<Self>) -> Result<(), Block> {
        let line = runnable(cmd)?;
        gate_run(&self.command_facts(shell))?;
        let bracketed = self.mode().contains(TermMode::BRACKETED_PASTE);
        self.send(&paste_wrap(&line, bracketed), cx);
        self.send(b"\r", cx);
        Ok(())
    }
}
