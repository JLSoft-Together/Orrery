use super::branch::BranchForm;
use super::push::PushDialog;
use super::refs::RefsPanel;
use super::refs_model::{Allowed, allowed, short_ref};
use super::stash::StashPanel;
use super::view::LogView;
use crate::ui::i18n::{t, t_args};
use crate::vm::git_remote::{self, Access, OpError, OpResult};
use gpui::{App, Context, FocusHandle, SharedString, Window};
use serde_json::{Value, json};
use std::rc::Rc;

pub type ManageFn = Rc<dyn Fn(&mut App)>;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Op {
    Fetch,
    Update(String),
    Delete(String),
    Create,
    Push,
    Stash,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Popup {
    Refs,
    Stash,
}

#[derive(Default)]
pub struct AccountSave {
    pub next: Option<(String, String)>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Notice {
    pub text: SharedString,
    pub failed: bool,
}

pub struct OpsState {
    pub refs: RefsPanel,
    pub busy: Option<Op>,
    pub notice: Option<Notice>,
    pub push: Option<PushDialog>,
    pub saving: Option<AccountSave>,
    pub branch: Option<BranchForm>,
    pub stash: StashPanel,
    pub before_compare: Option<String>,
    pub manage: Option<ManageFn>,
    pub revealing: Option<String>,
    pub pressed_out: Option<Popup>,
    pub compare_stops: [FocusHandle; 2],
    focus_next: Option<FocusHandle>,
    skip_click: Option<Popup>,
    return_to: Option<FocusHandle>,
    refocus: bool,
    seq: u64,
}

impl OpsState {
    pub fn new(cx: &mut Context<LogView>) -> OpsState {
        OpsState {
            refs: RefsPanel::new(cx),
            busy: None,
            notice: None,
            push: None,
            saving: None,
            branch: None,
            stash: StashPanel::new(cx),
            before_compare: None,
            manage: None,
            revealing: None,
            pressed_out: None,
            compare_stops: [cx.focus_handle(), cx.focus_handle()],
            focus_next: None,
            skip_click: None,
            return_to: None,
            refocus: false,
            seq: 0,
        }
    }

    pub fn next_seq(&mut self) -> u64 {
        self.seq += 1;
        self.seq
    }

    pub fn dialog_open(&self) -> bool {
        self.push.is_some() || self.branch.is_some()
    }

    pub fn remember_focus(&mut self, window: &Window, cx: &App) {
        self.return_to = window.focused(cx);
        self.refocus = false;
    }

    pub fn send_focus(&mut self, to: FocusHandle) {
        self.focus_next = Some(to);
    }

    pub fn give_focus_back(&mut self) {
        self.refocus = true;
        self.focus_next = None;
    }

    pub fn press_trigger(&mut self, which: Popup) {
        self.skip_click = self.pressed_out.take().filter(|p| *p == which);
    }

    pub fn click_closes(&mut self, which: Popup) -> bool {
        self.skip_click.take() == Some(which)
    }
}

pub fn error_text(e: &OpError, name: &str, cx: &App) -> SharedString {
    let text = t_args(cx, git_remote::error_key(&e.code), &[("name", name.to_owned())]);
    match &e.detail {
        Some(d) => SharedString::from(format!("{text} {d}")),
        None => text,
    }
}

impl LogView {
    pub fn set_manage_accounts(&mut self, f: ManageFn) {
        self.ops.manage = Some(f);
    }

    pub fn ops_busy(&self) -> Option<&Op> {
        self.ops.busy.as_ref()
    }

    pub fn notice(&self) -> Option<&Notice> {
        self.ops.notice.as_ref()
    }

    pub fn allowed(&self) -> Allowed {
        let head = self.state.refs.as_ref().is_some_and(|r| r.head.branch.as_deref().is_some_and(|b| !b.is_empty()));
        allowed(self.picked().as_ref(), self.state.root.is_some() && self.state.refs.is_some(), head, self.ops.busy.is_some() || self.ops.dialog_open())
    }

    pub(super) fn say(&mut self, text: SharedString, failed: bool, cx: &mut Context<Self>) {
        self.ops.notice = Some(Notice { text, failed });
        cx.notify();
    }

    pub fn dismiss_notice(&mut self, cx: &mut Context<Self>) {
        self.ops.notice = None;
        cx.notify();
    }

    pub(super) fn settle_focus(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(next) = self.ops.focus_next.take() {
            window.focus(&next, cx);
            return;
        }
        if !std::mem::take(&mut self.ops.refocus) {
            return;
        }
        let own = self.focus.clone();
        let to = self.ops.return_to.take().unwrap_or(own);
        window.focus(&to, cx);
    }

    pub(super) fn after_write(&mut self, cx: &mut Context<Self>) {
        self.reload(cx);
        self.load_stashes(Access::Quiet, cx);
    }

    fn run_branch_op(&mut self, op: Op, channel: &'static str, args: Vec<Value>, name: String, done_key: &'static str, cx: &mut Context<Self>) {
        self.ops.busy = Some(op);
        self.ops.notice = None;
        let cwd = self.repo.clone();
        git_remote::ask(cx, &cwd, channel, args, Access::Ask, move |v: &mut LogView, reply, cx| {
            v.ops.busy = None;
            v.report(git_remote::op_result(reply), done_key, &name, cx);
        });
        cx.notify();
    }

    pub(super) fn report(&mut self, res: OpResult, done_key: &str, name: &str, cx: &mut Context<Self>) {
        match res {
            Ok(()) => self.say(t_args(cx, done_key, &[("name", name.to_owned())]), false, cx),
            Err(e) if e.cancelled() => {}
            Err(e) => self.say(error_text(&e, name, cx), true, cx),
        }
        self.after_write(cx);
    }

    pub fn fetch(&mut self, cx: &mut Context<Self>) {
        let Some(root) = self.state.root.clone().filter(|_| self.allowed().fetch) else { return };
        self.run_branch_op(Op::Fetch, git_remote::FETCH, vec![json!(root)], String::new(), "log.branches.done.fetch", cx);
    }

    pub fn update_branch(&mut self, cx: &mut Context<Self>) {
        let (Some(root), Some(pick)) = (self.state.root.clone(), self.picked().filter(|_| self.allowed().update)) else { return };
        let args = vec![json!({ "root": root, "ref": pick.reference })];
        self.run_branch_op(Op::Update(pick.name.clone()), git_remote::BRANCH_UPDATE, args, pick.name, "log.branches.done.update", cx);
    }

    pub fn delete_branch(&mut self, cx: &mut Context<Self>) {
        let (Some(root), Some(pick)) = (self.state.root.clone(), self.picked().filter(|_| self.allowed().delete)) else { return };
        let args = vec![json!({ "root": root, "ref": pick.reference })];
        self.run_branch_op(Op::Delete(pick.name.clone()), git_remote::BRANCH_DELETE, args, pick.name, "log.branches.done.delete", cx);
    }

    pub fn compare(&mut self, cx: &mut Context<Self>) {
        let Some(pick) = self.picked().filter(|_| self.allowed().compare) else { return };
        if self.state.filters.not_ref.is_none() {
            self.ops.before_compare = self.state.filters.branch.clone();
        }
        let head = self.state.refs.as_ref().and_then(|r| r.head.branch.clone()).filter(|b| !b.is_empty());
        let base = head.map_or_else(|| "HEAD".to_owned(), |b| format!("refs/heads/{b}"));
        self.patch(json!({ "branch": pick.reference, "notRef": base }), cx);
    }

    pub fn swap_compare(&mut self, cx: &mut Context<Self>) {
        let (Some(a), Some(b)) = (self.state.filters.branch.clone(), self.state.filters.not_ref.clone()) else { return };
        self.patch(json!({ "branch": b, "notRef": a }), cx);
    }

    pub fn clear_compare(&mut self, cx: &mut Context<Self>) {
        let back = self.ops.before_compare.take();
        self.patch(json!({ "branch": back, "notRef": null }), cx);
    }

    pub fn compared(&self) -> Option<(String, String)> {
        let f = &self.state.filters;
        Some((short_ref(f.branch.as_deref()?).to_owned(), short_ref(f.not_ref.as_deref()?).to_owned()))
    }

    pub(super) fn busy_text(&self, cx: &App) -> Option<SharedString> {
        let named = |key: &str, n: &String| t_args(cx, key, &[("name", n.clone())]);
        match self.ops.busy.as_ref()? {
            Op::Fetch => Some(t(cx, "log.branches.running.fetch")),
            Op::Update(n) => Some(named("log.branches.running.update", n)),
            Op::Delete(n) => Some(named("log.branches.running.delete", n)),
            Op::Create | Op::Push | Op::Stash => None,
        }
    }
}
