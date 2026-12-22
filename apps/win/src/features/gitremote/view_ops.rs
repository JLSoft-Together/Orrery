use super::data::{self, CiState, Fetch, MergeGate};
use super::ops::{self, Bases, Log};
use super::view::{GitRemoteView, Note};
use crate::ui::i18n::t;
use crate::ui::kit::{InputEvent, TextInput};
use crate::vm::channels::{ChannelEvent, install_bus};
use crate::vm::ci_board::{BoardCi, CiDone, EVENT, repo_path};
use crate::vm::git_remote::{self, Access, OpError};
use gpui::{AppContext, Context, Entity, Subscription};
use std::time::Instant;

pub struct CreateForm {
    pub(super) title: Entity<TextInput>,
    pub(super) body: Entity<TextInput>,
    pub(super) bases: Fetch<Bases>,
    pub(super) base: Option<String>,
    pub(super) creating: bool,
    pub(super) error: Option<OpError>,
    _subs: Vec<Subscription>,
}

impl CreateForm {
    pub fn base(&self) -> Option<&str> {
        self.base.as_deref()
    }

    pub fn creating(&self) -> bool {
        self.creating
    }

    pub fn error(&self) -> Option<&OpError> {
        self.error.as_ref()
    }

    pub fn inputs(&self) -> (Entity<TextInput>, Entity<TextInput>) {
        (self.title.clone(), self.body.clone())
    }
}

pub struct LogState {
    pub(super) name: String,
    pub(super) job_id: u64,
    pub(super) log: Fetch<Log>,
}

impl LogState {
    pub fn job_id(&self) -> u64 {
        self.job_id
    }

    pub fn log(&self) -> &Fetch<Log> {
        &self.log
    }
}

impl GitRemoteView {
    pub fn create_form(&self) -> Option<&CreateForm> {
        self.create.as_ref()
    }

    pub fn log_state(&self) -> Option<&LogState> {
        self.log.as_ref()
    }

    pub fn closed_pr(&self) -> Option<&data::Pr> {
        self.pr().filter(|p| data::merge_gate(p) == MergeGate::Closed).or(self.closed.as_ref())
    }

    pub fn can_delete_branch(&self) -> bool {
        !self.merging && self.closed_pr().is_some()
    }

    pub(super) fn load_closed(&mut self, cx: &mut Context<Self>) {
        let Some(branch) = self.branch.clone() else { return };
        let (mine, repo) = (self.seq, self.repo.clone());
        git_remote::ask(cx, &repo, data::PR, ops::find_closed_args(&repo, &branch), Access::Quiet, move |v: &mut GitRemoteView, reply, cx| {
            if v.seq == mine && v.branch.as_deref() == Some(branch.as_str()) {
                v.closed = data::parse_pr(reply).ok().flatten().filter(|p| data::merge_gate(p) == MergeGate::Closed);
                cx.notify();
            }
        });
    }

    pub(super) fn release_watch(&mut self, old: Option<String>, cx: &mut Context<Self>) {
        let (Some(_), Some(branch)) = (self.watching.take(), old) else { return };
        let repo = self.repo.clone();
        git_remote::ask(cx, &repo, data::CI, ops::unwatch_args(&repo, &branch), Access::Quiet, |_: &mut GitRemoteView, _, _| {});
    }

    pub fn can_open_create(&self) -> bool {
        self.branch.is_some() && self.create.is_none() && matches!(self.pr, Fetch::Ready(None))
    }

    pub fn open_create(&mut self, cx: &mut Context<Self>) {
        if !self.can_open_create() {
            return;
        }
        let Some(head) = self.branch.clone() else { return };
        let title = cx.new(|cx| TextInput::new(t(cx, "w8.create.titleHint"), None, cx));
        let body = cx.new(|cx| TextInput::new(t(cx, "w8.create.bodyHint"), None, cx));
        title.update(cx, |i, cx| i.set_text(&ops::title_from_branch(&head), cx));
        let subs = [&title, &body].into_iter().map(|i| cx.subscribe(i, |_, _, _: &InputEvent, cx| cx.notify())).collect();
        self.create = Some(CreateForm { title, body, bases: Fetch::Loading, base: None, creating: false, error: None, _subs: subs });
        let (mine, repo) = (self.seq, self.repo.clone());
        git_remote::ask(cx, &repo, data::PR, ops::base_args(&repo), Access::Ask, move |v: &mut GitRemoteView, reply, cx| {
            if v.seq != mine {
                return;
            }
            if let Some(f) = v.create.as_mut() {
                match ops::parse_bases(reply) {
                    Ok(b) => {
                        f.base = f.base.take().or_else(|| b.first(&head));
                        f.bases = Fetch::Ready(b);
                    }
                    Err(e) => f.bases = Fetch::Failed(e),
                }
            }
            cx.notify();
        });
        cx.notify();
    }

    pub fn cancel_create(&mut self, cx: &mut Context<Self>) {
        if self.create.as_ref().is_some_and(|f| !f.creating) {
            self.create = None;
            cx.notify();
        }
    }

    pub fn pick_base(&mut self, base: &str, cx: &mut Context<Self>) {
        if let Some(f) = self.create.as_mut().filter(|f| !f.creating && f.bases.ready().is_some_and(|b| b.branches.iter().any(|x| x == base) || b.default == base)) {
            f.base = Some(base.to_owned());
            cx.notify();
        }
    }

    pub fn create_ready(&self, cx: &gpui::App) -> bool {
        let (Some(f), Some(head)) = (self.create.as_ref(), self.branch.as_deref()) else { return false };
        !f.creating && ops::can_create(f.title.read(cx).text(), f.base.as_deref(), head)
    }

    pub fn create_pr(&mut self, cx: &mut Context<Self>) {
        if !self.create_ready(cx) {
            return;
        }
        let Some(head) = self.branch.clone() else { return };
        let Some(f) = self.create.as_mut() else { return };
        let (title, body, base) = (f.title.read(cx).text().to_owned(), f.body.read(cx).text().to_owned(), f.base.clone().unwrap_or_default());
        f.creating = true;
        f.error = None;
        let (mine, repo) = (self.seq, self.repo.clone());
        let args = ops::create_args(&repo, &base, &head, &title, &body);
        git_remote::ask(cx, &repo, data::PR, args, Access::Ask, move |v: &mut GitRemoteView, reply, cx| {
            if v.seq != mine {
                return;
            }
            match ops::parse_created(reply) {
                Ok(pr) => {
                    let sha = Some(pr.head_sha.clone()).filter(|s| !s.is_empty());
                    v.create = None;
                    v.note = None;
                    v.pr = Fetch::Ready(Some(pr));
                    v.clock.mark(Instant::now());
                    match sha {
                        Some(sha) => v.load_ci(sha, cx),
                        None => v.ci = Fetch::Idle,
                    }
                }
                Err(e) => {
                    if let Some(f) = v.create.as_mut() {
                        f.creating = false;
                        f.error = Some(e).filter(|e| !e.cancelled());
                    }
                }
            }
            cx.notify();
        });
        cx.notify();
    }

    pub fn open_log(&mut self, ix: usize, cx: &mut Context<Self>) {
        let Some((name, id)) = self.ci().and_then(|c| c.runs.get(ix)).and_then(|r| Some((r.name.clone(), r.job_id?))) else { return };
        self.log = Some(LogState { name, job_id: id, log: Fetch::Loading });
        let (mine, repo) = (self.seq, self.repo.clone());
        git_remote::ask(cx, &repo, data::CI, ops::log_args(&repo, id), Access::Ask, move |v: &mut GitRemoteView, reply, cx| {
            if v.seq != mine {
                return;
            }
            if let Some(l) = v.log.as_mut().filter(|l| l.job_id == id) {
                l.log = Fetch::from_result(ops::parse_log(reply));
            }
            cx.notify();
        });
        cx.notify();
    }

    pub fn close_log(&mut self, cx: &mut Context<Self>) {
        self.log = None;
        cx.notify();
    }

    pub fn delete_branch(&mut self, cx: &mut Context<Self>) {
        let Some(pr) = self.closed_pr().filter(|_| self.can_delete_branch()).cloned() else { return };
        let (mine, repo) = (self.seq, self.repo.clone());
        self.merging = true;
        self.note = None;
        git_remote::ask(cx, &repo, data::PR, ops::delete_branch_args(&repo, &pr.head), Access::Ask, move |v: &mut GitRemoteView, reply, cx| {
            if v.seq != mine {
                return;
            }
            v.merging = false;
            match ops::parse_deleted(reply) {
                Ok(true) => {
                    v.closed = None;
                    v.note = Some(Note::BranchDeleted(pr.head));
                }
                Ok(false) => v.note = Some(Note::Failed(OpError::new("failed"))),
                Err(e) if e.cancelled() => {}
                Err(e) => v.note = Some(Note::Failed(e)),
            }
            cx.notify();
        });
        cx.notify();
    }

    pub(super) fn follow(&mut self, cx: &mut Context<Self>) {
        if self.events.is_some() {
            return;
        }
        let bus = install_bus(cx);
        self.events = Some(cx.subscribe(&bus, |v: &mut GitRemoteView, _, ev: &ChannelEvent, cx| {
            if ev.name == EVENT
                && let Some(done) = CiDone::parse(&ev.payload)
            {
                v.ci_done(done, cx);
            }
        }));
    }

    fn ci_done(&mut self, done: CiDone, cx: &mut Context<Self>) {
        if self.branch.as_deref() != Some(done.branch.as_str()) || repo_path(&done.root) != repo_path(&self.repo) {
            return;
        }
        let shown = self.ci().map(|c| c.sha.clone()).filter(|s| !s.is_empty()).or_else(|| self.pr().map(|p| p.head_sha.clone()).filter(|s| !s.is_empty()));
        let Some(sha) = shown.filter(|s| done.sha.is_empty() || *s == done.sha) else { return };
        self.watching = None;
        if !done.timed_out {
            if let Fetch::Ready(ci) = &mut self.ci {
                ci.state = match done.state {
                    Some(BoardCi::Success) => CiState::Success,
                    Some(BoardCi::Failure) => CiState::Failure,
                    Some(BoardCi::Pending) => CiState::Pending,
                    None => CiState::Neutral,
                };
            }
            self.load_ci(sha, cx);
        }
        cx.notify();
    }

    pub(super) fn sync_watch(&mut self, cx: &mut Context<Self>) {
        let (Some(ci), Some(branch)) = (self.ci(), self.branch.clone()) else { return };
        let (sha, pending, number) = (ci.sha.clone(), ci.state == CiState::Pending, self.pr().map(|p| p.number));
        let repo = self.repo.clone();
        if pending && !sha.is_empty() && self.watching.as_deref() != Some(sha.as_str()) {
            self.watching = Some(sha.clone());
            git_remote::ask(cx, &repo, data::CI, ops::watch_args(&repo, &branch, &sha, number), Access::Quiet, |_: &mut GitRemoteView, _, _| {});
        } else if !pending && self.watching.take().is_some() {
            git_remote::ask(cx, &repo, data::CI, ops::unwatch_args(&repo, &branch), Access::Quiet, |_: &mut GitRemoteView, _, _| {});
        }
    }

    pub fn watching(&self) -> Option<&str> {
        self.watching.as_deref()
    }
}
