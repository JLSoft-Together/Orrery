use super::model::{ChangesState, EdgeJump, Note};
use crate::ui::kit::step_block;
use crate::vm::git::whitespace_args;
use core_vm::diff::{CONTEXTS, DiffHighlight, DiffLayout, DiffOpts, DiffWhitespace};
use std::rc::Rc;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OptAction {
    Collapse,
    Context(u32),
    Whitespace(DiffWhitespace),
    Highlight(DiffHighlight),
    Align,
    Sync,
    PrevChange,
    NextChange,
    PrevFile,
    NextFile,
    OpenSource,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OptItem {
    pub action: OptAction,
    pub label: &'static str,
    pub checked: Option<bool>,
    pub enabled: bool,
    pub hint: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OptRow {
    Section(&'static str),
    Item(OptItem),
    Note(&'static str),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum StepResult {
    Scrolled,
    Armed,
    File(String),
    Blocked,
}

const WHITESPACE: [(DiffWhitespace, &str); 5] = [
    (DiffWhitespace::None, "diff.opt.ws.none"),
    (DiffWhitespace::Eol, "diff.opt.ws.eol"),
    (DiffWhitespace::All, "diff.opt.ws.all"),
    (DiffWhitespace::AllBlank, "diff.opt.ws.allBlank"),
    (DiffWhitespace::Imports, "diff.opt.ws.imports"),
];

const HIGHLIGHT: [(DiffHighlight, &str); 5] = [
    (DiffHighlight::Lines, "diff.opt.hl.lines"),
    (DiffHighlight::Words, "diff.opt.hl.words"),
    (DiffHighlight::Split, "diff.opt.hl.split"),
    (DiffHighlight::Chars, "diff.opt.hl.chars"),
    (DiffHighlight::None, "diff.opt.hl.none"),
];

fn context_label(c: u32) -> &'static str {
    match c {
        3 => "diff.opt.ctx3",
        5 => "diff.opt.ctx5",
        _ => "diff.opt.ctx10",
    }
}

pub fn option_rows(o: &DiffOpts, can_open: bool) -> Vec<OptRow> {
    let split = o.layout == DiffLayout::Split;
    let item = |action, label, checked, enabled, hint| OptRow::Item(OptItem { action, label, checked, enabled, hint });
    let mut rows = vec![OptRow::Section("diff.opt.sec.view"), item(OptAction::Collapse, "diff.opt.collapse", Some(o.collapse), true, "")];
    rows.extend(CONTEXTS.iter().map(|c| item(OptAction::Context(*c), context_label(*c), Some(o.context == *c), o.collapse, "")));
    rows.push(OptRow::Section("diff.opt.sec.ws"));
    rows.extend(WHITESPACE.iter().map(|(w, l)| item(OptAction::Whitespace(*w), *l, Some(o.whitespace == *w), true, "")));
    rows.push(OptRow::Section("diff.opt.sec.hl"));
    rows.extend(HIGHLIGHT.iter().map(|(h, l)| item(OptAction::Highlight(*h), *l, Some(o.highlight == *h), true, "")));
    rows.push(OptRow::Section("diff.opt.sec.split"));
    rows.push(item(OptAction::Align, "diff.opt.align", Some(o.align), split, ""));
    rows.push(item(OptAction::Sync, "diff.opt.sync", Some(o.sync), split, ""));
    rows.push(OptRow::Section("diff.opt.sec.cmd"));
    rows.push(item(OptAction::PrevChange, "diff.opt.prevChange", None, true, "Shift+F7"));
    rows.push(item(OptAction::NextChange, "diff.opt.nextChange", None, true, "F7"));
    rows.push(item(OptAction::PrevFile, "diff.opt.prevFile", None, true, "Left"));
    rows.push(item(OptAction::NextFile, "diff.opt.nextFile", None, true, "Right"));
    rows.push(item(OptAction::OpenSource, "diff.opt.open", None, can_open, "F4"));
    rows
}

pub fn lock_wrapped(mut rows: Vec<OptRow>) -> Vec<OptRow> {
    let mut after = None;
    for (ix, row) in rows.iter_mut().enumerate() {
        let OptRow::Item(item) = row else { continue };
        if matches!(item.action, OptAction::Align | OptAction::Sync) {
            item.enabled = false;
            after = Some(ix + 1);
        }
    }
    if let Some(at) = after {
        rows.insert(at, OptRow::Note("diff.opt.wrapLocked"));
    }
    rows
}

pub fn apply_option(mut o: DiffOpts, action: OptAction) -> DiffOpts {
    let split = o.layout == DiffLayout::Split;
    match action {
        OptAction::Collapse => o.collapse = !o.collapse,
        OptAction::Context(c) if CONTEXTS.contains(&c) && o.collapse => o.context = c,
        OptAction::Whitespace(w) => o.whitespace = w,
        OptAction::Highlight(h) => o.highlight = h,
        OptAction::Align if split => o.align = !o.align,
        OptAction::Sync if split => o.sync = !o.sync,
        _ => {}
    }
    o
}

pub fn needs_refetch(a: &DiffOpts, b: &DiffOpts) -> bool {
    whitespace_args(a.whitespace) != whitespace_args(b.whitespace)
}

pub fn needs_rebuild(a: &DiffOpts, b: &DiffOpts) -> bool {
    (a.layout, a.collapse, a.context, a.whitespace, a.highlight, a.align) != (b.layout, b.collapse, b.context, b.whitespace, b.highlight, b.align)
}

pub fn move_focus(rows: &[OptRow], current: Option<usize>, dir: i32) -> Option<usize> {
    let live: Vec<usize> = rows.iter().enumerate().filter(|(_, r)| matches!(r, OptRow::Item(i) if i.enabled)).map(|(ix, _)| ix).collect();
    if live.is_empty() {
        return None;
    }
    let at = current.and_then(|c| live.iter().position(|ix| *ix == c));
    let n = live.len() as i64;
    let next = match at {
        Some(p) => (p as i64 + i64::from(dir.signum())).rem_euclid(n) as usize,
        None if dir < 0 => live.len() - 1,
        None => 0,
    };
    live.get(next).copied()
}

fn clear_hint(note: &mut Option<Note>) {
    if matches!(note, Some(Note::Hint(_))) {
        *note = None;
    }
}

impl ChangesState {
    pub fn locked(&self) -> bool {
        self.opts.whitespace != DiffWhitespace::None || self.diff.opts().whitespace != DiffWhitespace::None
    }

    pub fn expand_split(&mut self, key: &str) {
        if self.expanded_split.iter().any(|k| k == key) {
            return;
        }
        self.expanded_split.push(key.to_owned());
        let keys = self.expanded_split.clone();
        Rc::make_mut(&mut self.diff).build_split(&keys);
    }

    pub fn neighbor_file(&self, delta: i32) -> Option<String> {
        let order = super::sections::ordered_paths(&self.files);
        let at = self.selected.as_deref().and_then(|p| order.iter().position(|f| f == p))?;
        let to = if delta < 0 { at.checked_sub(1)? } else { at + 1 };
        order.get(to).cloned()
    }

    pub fn step_change(&mut self, delta: i32) -> StepResult {
        let dir = if delta < 0 { -1 } else { 1 };
        let count = self.diff.inline.block_count();
        let at_edge = count == 0
            || match self.current {
                Some(c) if dir > 0 => c + 1 >= count,
                Some(c) => c == 0,
                None => false,
            };
        if !at_edge {
            self.edge = None;
            clear_hint(&mut self.note);
            self.current = step_block(self.current, count, dir);
            return StepResult::Scrolled;
        }
        if self.edge == Some(dir) {
            self.edge = None;
            clear_hint(&mut self.note);
            return match self.neighbor_file(dir) {
                Some(path) => {
                    self.jump = Some(if dir > 0 { EdgeJump::First } else { EdgeJump::Last });
                    StepResult::File(path)
                }
                None => {
                    self.note = Some(Note::Hint("diff.edge.none"));
                    StepResult::Blocked
                }
            };
        }
        self.edge = Some(dir);
        self.note = Some(Note::Hint(if dir > 0 { "diff.edge.next" } else { "diff.edge.prev" }));
        StepResult::Armed
    }
}

#[cfg(test)]
mod tests;
