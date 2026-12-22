use super::model::EdgeJump;
use super::model_opts::{OptAction, OptRow, StepResult, apply_option, lock_wrapped, move_focus, needs_rebuild, needs_refetch, option_rows};
use super::view::{ChangesView, Menu, OpenSourceFn};
use crate::vm::prefs_store;
use core_vm::diff::{DiffLayout, DiffOpts, read_diff_opts, write_diff_opts};
use gpui::{App, Context, KeyDownEvent, Window};

pub fn read_opts(cx: &App) -> DiffOpts {
    read_diff_opts(prefs_store::try_get(cx).and_then(|p| p.diff_opts.as_deref()), None)
}

impl ChangesView {
    pub fn opts(&self) -> DiffOpts {
        self.state.opts
    }

    pub fn set_open_source(&mut self, open: OpenSourceFn) {
        self.open_source = Some(open);
    }

    pub fn set_header(&mut self, parts: super::view::HeaderParts) {
        self.header = parts.views;
        self.on_branch = Some(parts.on_branch);
    }

    pub fn set_open_log(&mut self, open: super::view::OpenLogFn) {
        self.open_log = Some(open);
    }

    pub fn set_open_push(&mut self, open: super::view::OpenLogFn) {
        self.open_push = Some(open);
    }

    pub fn open_push_now(&mut self, cx: &mut Context<Self>) {
        if let Some(open) = self.open_push.clone() {
            open(&self.repo, cx);
        }
    }

    pub fn open_log_now(&mut self, cx: &mut Context<Self>) {
        if let Some(open) = self.open_log.clone() {
            open(&self.repo, cx);
        }
    }

    pub fn set_layout(&mut self, layout: DiffLayout, cx: &mut Context<Self>) {
        let opts = DiffOpts { layout, ..self.state.opts };
        self.set_opts(opts, cx);
    }

    pub fn set_opts(&mut self, opts: DiffOpts, cx: &mut Context<Self>) {
        let old = self.state.opts;
        if old == opts {
            return;
        }
        self.state.opts = opts;
        self.state.edge = None;
        if opts.layout != old.layout {
            self.state.sel_side = None;
        }
        prefs_store::update(cx, |p| p.diff_opts = Some(write_diff_opts(&opts)));
        if needs_refetch(&old, &opts) {
            self.state.expanded_split.clear();
            match self.state.selected.clone() {
                Some(path) => self.select(&path, true, cx),
                None => cx.notify(),
            }
        } else if needs_rebuild(&old, &opts) {
            self.state.expanded_split.clear();
            self.rebuild(cx);
        } else {
            cx.notify();
        }
    }

    pub fn toggle_options(&mut self, cx: &mut Context<Self>) {
        self.opt_ix = None;
        self.toggle_menu(Menu::Options, cx);
    }

    pub fn option_list(&self, cx: &App) -> Vec<OptRow> {
        let rows = option_rows(&self.state.opts, self.open_source.is_some());
        if self.state.opts.layout == DiffLayout::Split && self.wrap(cx) { lock_wrapped(rows) } else { rows }
    }

    pub fn run_option(&mut self, action: OptAction, cx: &mut Context<Self>) {
        match action {
            OptAction::PrevChange | OptAction::NextChange | OptAction::PrevFile | OptAction::NextFile | OptAction::OpenSource => {
                self.menu = None;
                self.opt_ix = None;
                match action {
                    OptAction::PrevChange => self.step_block(-1, cx),
                    OptAction::NextChange => self.step_block(1, cx),
                    OptAction::PrevFile => self.step_file(-1, cx),
                    OptAction::NextFile => self.step_file(1, cx),
                    _ => self.open_source_now(cx),
                }
            }
            other => {
                let next = apply_option(self.state.opts, other);
                self.set_opts(next, cx);
            }
        }
        cx.notify();
    }

    pub fn step_block(&mut self, delta: i32, cx: &mut Context<Self>) {
        match self.state.step_change(delta) {
            StepResult::Scrolled => self.reveal_current(),
            StepResult::File(path) => self.select(&path, false, cx),
            StepResult::Armed | StepResult::Blocked => {}
        }
        cx.notify();
    }

    pub fn step_file(&mut self, delta: i32, cx: &mut Context<Self>) {
        let Some(path) = self.state.neighbor_file(delta) else { return };
        self.state.jump = Some(if delta < 0 { EdgeJump::Last } else { EdgeJump::First });
        self.select(&path, false, cx);
    }

    pub fn reveal_current(&mut self) {
        let Some(block) = self.state.current else { return };
        let diff = self.state.diff.clone();
        if self.state.opts.layout == DiffLayout::Split && !diff.split.frags.is_empty() {
            if let Some(f) = diff.split.frags.iter().find(|f| f.block == block) {
                self.split.reveal_fragment(f);
                self.wrapped.scroll.scroll_to(crate::ui::kit::split_pair_start(&diff.split.frags, f));
            }
        } else if let Some(ix) = diff.inline.scroll_target(block) {
            self.code.scroll_to(ix);
        }
    }

    pub fn open_source_now(&mut self, cx: &mut Context<Self>) {
        let (Some(open), Some(path)) = (self.open_source.clone(), self.state.selected.clone()) else { return };
        let line = self.state.current.and_then(|b| self.state.diff.inline.blocks.get(b)).map_or(1, |b| (b.line1 + 1).max(1) as usize);
        open(&self.repo, &path, line, cx);
    }

    pub(super) fn diff_nav_key(&mut self, ev: &KeyDownEvent, window: &Window, cx: &mut Context<Self>) -> bool {
        let ks = &ev.keystroke;
        if self.menu == Some(Menu::Options) {
            return self.options_key(ks.key.as_str(), cx);
        }
        let bare = !(ks.modifiers.control || ks.modifiers.alt || ks.modifiers.shift || ks.modifiers.platform);
        match ks.key.as_str() {
            "f4" if bare => {
                self.open_source_now(cx);
                true
            }
            "left" if bare && self.focus.is_focused(window) && self.menu.is_none() => {
                self.step_file(-1, cx);
                true
            }
            "right" if bare && self.focus.is_focused(window) && self.menu.is_none() => {
                self.step_file(1, cx);
                true
            }
            _ => false,
        }
    }

    fn options_key(&mut self, key: &str, cx: &mut Context<Self>) -> bool {
        let rows = self.option_list(cx);
        match key {
            "down" | "up" => {
                self.opt_ix = move_focus(&rows, self.opt_ix, if key == "up" { -1 } else { 1 });
                cx.notify();
                true
            }
            "enter" | "space" => {
                if let Some(OptRow::Item(item)) = self.opt_ix.and_then(|ix| rows.get(ix).copied())
                    && item.enabled
                {
                    self.run_option(item.action, cx);
                }
                true
            }
            _ => false,
        }
    }
}
