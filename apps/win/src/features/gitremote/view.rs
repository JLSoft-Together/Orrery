use super::data::{self, CI_MIN, Ci, Fetch, Issue, IssueDetail, MergeGate, MergeMethod, Pr, Tab, Throttle};
use super::view_ops::{CreateForm, LogState};
use crate::vm::channels::Reply;
use crate::vm::git_remote::{self, Access, OpError};
use gpui::{Context, FocusHandle, Subscription};
use std::time::Instant;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Note {
    Merged { sha: Option<String>, branch_kept: bool },
    BranchDeleted(String),
    Failed(OpError),
}

pub struct GitRemoteView {
    pub(super) repo: String,
    pub(super) branch: Option<String>,
    pub(super) pr: Fetch<Option<Pr>>,
    pub(super) ci: Fetch<Ci>,
    pub(super) issues: Fetch<Vec<Issue>>,
    pub(super) detail: Option<Fetch<IssueDetail>>,
    pub(super) tab: Option<Tab>,
    pub(super) method: MergeMethod,
    pub(super) delete_branch: bool,
    pub(super) merging: bool,
    pub(super) note: Option<Note>,
    pub(super) clock: Throttle,
    pub(super) drawn: bool,
    pub(super) seq: u64,
    pub(super) ci_seq: u64,
    pub(super) create: Option<CreateForm>,
    pub(super) log: Option<LogState>,
    pub(super) watching: Option<String>,
    pub(super) closed: Option<Pr>,
    pub(super) focus: Option<FocusHandle>,
    pub(super) focus_pending: bool,
    pub(super) events: Option<Subscription>,
}

impl GitRemoteView {
    pub fn new(repo: String) -> GitRemoteView {
        GitRemoteView {
            repo,
            branch: None,
            pr: Fetch::Idle,
            ci: Fetch::Idle,
            issues: Fetch::Idle,
            detail: None,
            tab: None,
            method: MergeMethod::default(),
            delete_branch: true,
            merging: false,
            note: None,
            clock: Throttle::default(),
            drawn: false,
            seq: 0,
            ci_seq: 0,
            create: None,
            log: None,
            watching: None,
            closed: None,
            focus: None,
            focus_pending: false,
            events: None,
        }
    }

    pub fn pr(&self) -> Option<&Pr> {
        self.pr.ready().and_then(Option::as_ref)
    }

    pub fn ci(&self) -> Option<&Ci> {
        self.ci.ready()
    }

    pub fn open_tab(&self) -> Option<Tab> {
        self.tab
    }

    pub fn note(&self) -> Option<&Note> {
        self.note.as_ref()
    }

    pub fn can_merge(&self) -> bool {
        !self.merging && self.pr().is_some_and(|p| data::merge_gate(p) == MergeGate::Ready)
    }

    pub fn set_branch(&mut self, branch: Option<String>, cx: &mut Context<Self>) {
        self.follow(cx);
        if self.branch != branch {
            let old = std::mem::replace(&mut self.branch, branch);
            self.seq += 1;
            self.ci_seq += 1;
            self.pr = Fetch::Idle;
            self.ci = Fetch::Idle;
            self.note = None;
            self.merging = false;
            self.create = None;
            self.log = None;
            self.closed = None;
            self.release_watch(old, cx);
            self.clock.reset();
            if self.branch.is_some() {
                self.load_pr(Access::Quiet, cx);
            }
            cx.notify();
            return;
        }
        self.refresh_if_due(cx);
    }

    pub fn expire(&mut self) {
        self.clock.reset();
    }

    pub fn refresh_if_due(&mut self, cx: &mut Context<Self>) {
        let seen = std::mem::take(&mut self.drawn);
        cx.notify();
        if seen && self.branch.is_some() && self.clock.due(Instant::now(), CI_MIN) {
            self.load_pr(Access::Quiet, cx);
        }
    }

    pub fn reload(&mut self, cx: &mut Context<Self>) {
        self.clock.reset();
        self.load_pr(Access::Ask, cx);
    }

    fn load_pr(&mut self, access: Access, cx: &mut Context<Self>) {
        let Some(branch) = self.branch.clone() else { return };
        self.clock.mark(Instant::now());
        if self.pr.ready().is_none() {
            self.pr = Fetch::Loading;
        }
        let (mine, repo) = (self.seq, self.repo.clone());
        git_remote::ask(cx, &repo, data::PR, data::find_args(&repo, &branch), access, move |v: &mut GitRemoteView, reply, cx| {
            if v.seq != mine {
                return;
            }
            let parsed = data::parse_pr(reply);
            let sha = parsed.as_ref().ok().and_then(Option::as_ref).map(|p| p.head_sha.clone()).filter(|s| !s.is_empty());
            let none = matches!(parsed, Ok(None));
            v.pr = Fetch::from_result(parsed);
            if !none {
                v.closed = None;
            }
            match sha {
                Some(sha) => v.load_ci(sha, cx),
                None => v.ci = Fetch::Idle,
            }
            if none {
                v.load_closed(cx);
            }
            cx.notify();
        });
    }

    pub(super) fn load_ci(&mut self, sha: String, cx: &mut Context<Self>) {
        if self.ci.ready().is_none() {
            self.ci = Fetch::Loading;
        }
        let mine = self.begin_ci();
        let repo = self.repo.clone();
        git_remote::ask(cx, &repo, data::CI, data::status_args(&repo, &sha), Access::Quiet, move |v: &mut GitRemoteView, reply, cx| v.settle_ci(mine, reply, cx));
    }

    pub fn begin_ci(&mut self) -> u64 {
        self.ci_seq += 1;
        self.ci_seq
    }

    pub fn settle_ci(&mut self, seq: u64, reply: Reply, cx: &mut Context<Self>) {
        if seq != self.ci_seq {
            return;
        }
        match data::parse_ci(reply) {
            Ok(ci) => {
                if let Some(branch) = self.branch.clone() {
                    crate::vm::ci_board::record(cx, &self.repo, &branch, board_state(ci.state));
                }
                self.ci = Fetch::Ready(ci);
                self.sync_watch(cx);
            }
            Err(e) if self.ci.ready().is_none() => self.ci = Fetch::Failed(e),
            Err(_) => {}
        }
        cx.notify();
    }

    pub fn toggle(&mut self, tab: Tab, cx: &mut Context<Self>) {
        if self.tab == Some(tab) {
            self.tab = None;
            cx.notify();
            return;
        }
        self.tab = Some(tab);
        self.focus_pending = true;
        match tab {
            Tab::Pr if self.pr.ready().is_none() && self.branch.is_some() => {
                self.clock.reset();
                self.load_pr(Access::Ask, cx);
            }
            Tab::Issues if self.issues.ready().is_none() => self.load_issues(cx),
            _ => {}
        }
        cx.notify();
    }

    pub fn close(&mut self, cx: &mut Context<Self>) {
        self.tab = None;
        self.detail = None;
        self.create = None;
        self.log = None;
        cx.notify();
    }

    pub fn load_issues(&mut self, cx: &mut Context<Self>) {
        self.issues = Fetch::Loading;
        let (mine, repo) = (self.seq, self.repo.clone());
        git_remote::ask(cx, &repo, data::ISSUES, data::issues_args(&repo), Access::Ask, move |v: &mut GitRemoteView, reply, cx| {
            if v.seq == mine {
                v.issues = Fetch::from_result(data::parse_issues(reply));
                cx.notify();
            }
        });
        cx.notify();
    }

    pub fn open_issue(&mut self, number: u64, cx: &mut Context<Self>) {
        self.detail = Some(Fetch::Loading);
        let (mine, repo) = (self.seq, self.repo.clone());
        git_remote::ask(cx, &repo, data::ISSUES, data::issue_args(&repo, number), Access::Ask, move |v: &mut GitRemoteView, reply, cx| {
            if v.seq == mine && v.detail.is_some() {
                v.detail = Some(Fetch::from_result(data::parse_issue(reply)));
                cx.notify();
            }
        });
        cx.notify();
    }

    pub fn back_to_issues(&mut self, cx: &mut Context<Self>) {
        self.detail = None;
        cx.notify();
    }

    pub fn set_method(&mut self, method: MergeMethod, cx: &mut Context<Self>) {
        self.method = method;
        cx.notify();
    }

    pub fn toggle_delete_branch(&mut self, cx: &mut Context<Self>) {
        self.delete_branch = !self.delete_branch;
        cx.notify();
    }

    pub fn merge(&mut self, cx: &mut Context<Self>) {
        let Some(pr) = self.pr().filter(|_| self.can_merge()).cloned() else { return };
        let (mine, repo) = (self.seq, self.repo.clone());
        let args = data::merge_args(&repo, &pr, self.method, self.delete_branch);
        self.merging = true;
        self.note = None;
        git_remote::ask(cx, &repo, data::PR, args, Access::Ask, move |v: &mut GitRemoteView, reply, cx| {
            if v.seq != mine {
                return;
            }
            v.merging = false;
            match data::parse_merge(reply) {
                Ok(o) if o.merged => {
                    v.note = Some(Note::Merged { sha: o.sha, branch_kept: o.delete_error.is_some() });
                    v.clock.reset();
                    v.load_pr(Access::Quiet, cx);
                }
                Ok(_) => v.note = Some(Note::Failed(OpError::new("gh.notMergeable"))),
                Err(e) if e.cancelled() => {}
                Err(e) => v.note = Some(Note::Failed(e)),
            }
            cx.notify();
        });
        cx.notify();
    }

    pub fn dismiss_note(&mut self, cx: &mut Context<Self>) {
        self.note = None;
        cx.notify();
    }
}

fn board_state(s: data::CiState) -> Option<crate::vm::ci_board::BoardCi> {
    use crate::vm::ci_board::BoardCi;
    match s {
        data::CiState::Success => Some(BoardCi::Success),
        data::CiState::Failure => Some(BoardCi::Failure),
        data::CiState::Pending => Some(BoardCi::Pending),
        _ => None,
    }
}
