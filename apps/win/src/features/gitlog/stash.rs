use super::ops::{Notice, Op, Popup};
use super::view::LogView;
use crate::ui::i18n::{t, t_args};
use crate::vm::git_remote::{self, Access, OpError, StashItem};
use core_vm::git_view::{stash_error_key, stash_title};
use gpui::{App, Context, FocusHandle, KeyDownEvent, ScrollHandle, SharedString, Window};
use serde_json::json;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StashOp {
    Apply,
    Pop,
    Drop,
}

impl StashOp {
    fn wire(self) -> &'static str {
        match self {
            StashOp::Apply => "apply",
            StashOp::Pop => "pop",
            StashOp::Drop => "drop",
        }
    }

    fn done_key(self) -> &'static str {
        match self {
            StashOp::Apply => "log.stash.done.apply",
            StashOp::Pop => "log.stash.done.pop",
            StashOp::Drop => "log.stash.done.drop",
        }
    }
}

pub struct StashPanel {
    pub open: bool,
    pub items: Vec<StashItem>,
    pub active: usize,
    pub note: Option<Notice>,
    pub loading: bool,
    pub button: FocusHandle,
    pub focus: FocusHandle,
    pub scroll: ScrollHandle,
    root: Option<String>,
    again: bool,
}

impl StashPanel {
    pub fn new(cx: &mut Context<LogView>) -> StashPanel {
        StashPanel { open: false, items: Vec::new(), active: 0, note: None, loading: false, button: cx.focus_handle(), focus: cx.focus_handle(), scroll: ScrollHandle::new(), root: None, again: false }
    }
}

pub fn stash_error(e: &OpError, cx: &App) -> SharedString {
    let text = t(cx, &stash_error_key(&e.code));
    match &e.detail {
        Some(d) => SharedString::from(format!("{text} {}", d.lines().take(3).collect::<Vec<_>>().join(" "))),
        None => text,
    }
}

impl LogView {
    pub fn stash(&self) -> &StashPanel {
        &self.ops.stash
    }

    pub(super) fn sync_stash_root(&mut self, cx: &mut Context<Self>) {
        if self.state.root.is_some() && self.ops.stash.root != self.state.root {
            self.ops.stash.root = self.state.root.clone();
            self.load_stashes(Access::Quiet, cx);
        }
    }

    pub(super) fn load_stashes(&mut self, access: Access, cx: &mut Context<Self>) {
        let Some(root) = self.state.root.clone() else { return };
        if self.ops.stash.loading {
            self.ops.stash.again = true;
            return;
        }
        self.ops.stash.loading = true;
        let cwd = self.repo.clone();
        git_remote::ask(cx, &cwd, git_remote::STASH, vec![json!({ "root": root, "op": "list" })], access, move |v: &mut LogView, reply, cx| {
            let s = &mut v.ops.stash;
            s.loading = false;
            match git_remote::stash_list(reply) {
                Ok(list) => {
                    s.active = s.active.min(list.len().saturating_sub(1));
                    s.items = list;
                }
                Err(e) if s.open && s.note.is_none() => s.note = Some(Notice { text: stash_error(&e, cx), failed: true }),
                Err(_) => {}
            }
            if std::mem::take(&mut v.ops.stash.again) {
                v.load_stashes(Access::Quiet, cx);
            }
            cx.notify();
        });
        cx.notify();
    }

    pub fn toggle_stash(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.ops.click_closes(Popup::Stash) {
            return;
        }
        if self.ops.stash.open {
            self.close_stash(window, cx);
            return;
        }
        self.menu = None;
        self.ops.refs.menu = None;
        let s = &mut self.ops.stash;
        s.open = true;
        s.active = 0;
        s.note = None;
        window.focus(&s.focus, cx);
        self.load_stashes(Access::Ask, cx);
    }

    pub fn close_stash(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.ops.stash.open = false;
        window.focus(&self.ops.stash.button, cx);
        cx.notify();
    }

    pub fn run_stash(&mut self, op: StashOp, hash: &str, cx: &mut Context<Self>) {
        let Some(root) = self.state.root.clone().filter(|_| self.ops.busy.is_none() && !self.ops.dialog_open()) else { return };
        let Some(item) = self.ops.stash.items.iter().find(|s| s.hash == hash) else { return };
        let name = stash_title(&item.message, item.index);
        let args = vec![json!({ "root": root, "op": op.wire(), "hash": item.hash })];
        self.ops.busy = Some(Op::Stash);
        self.ops.stash.note = None;
        let cwd = self.repo.clone();
        git_remote::ask(cx, &cwd, git_remote::STASH, args, Access::Ask, move |v: &mut LogView, reply, cx| {
            v.ops.busy = None;
            v.ops.stash.note = match git_remote::op_result(reply) {
                Ok(()) => Some(Notice { text: t_args(cx, op.done_key(), &[("name", name)]), failed: false }),
                Err(e) if e.cancelled() => None,
                Err(e) => Some(Notice { text: stash_error(&e, cx), failed: true }),
            };
            v.after_write(cx);
            cx.notify();
        });
        cx.notify();
    }

    pub(super) fn on_stash_key(&mut self, ev: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let last = self.ops.stash.items.len().saturating_sub(1);
        let at = self.ops.stash.active;
        let next = match ev.keystroke.key.as_str() {
            "escape" | "tab" => {
                self.close_stash(window, cx);
                at
            }
            "down" => (at + 1).min(last),
            "up" => at.saturating_sub(1),
            "home" => 0,
            "end" => last,
            key @ ("enter" | "delete") => {
                let op = match (key, ev.keystroke.modifiers.shift) {
                    ("delete", _) => StashOp::Drop,
                    (_, true) => StashOp::Pop,
                    _ => StashOp::Apply,
                };
                if let Some(h) = self.ops.stash.items.get(at).map(|s| s.hash.clone()).filter(|_| !ev.is_held) {
                    self.run_stash(op, &h, cx);
                }
                at
            }
            _ => return,
        };
        cx.stop_propagation();
        self.ops.stash.active = next;
        self.ops.stash.scroll.scroll_to_item(next);
        cx.notify();
    }
}
