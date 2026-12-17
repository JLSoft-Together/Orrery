use super::model::short_hash;
use crate::vm::git_remote::{GhState, OpError, PushOutcome, PushPreview, PushReq, SecretStop};
use core_vm::git_refs::{BranchNameProblem, check_branch_name};

pub const SPOTS_SHOWN: usize = 5;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PreviewAsk {
    pub seq: u64,
    pub remote: Option<String>,
    pub branch: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct PushForm {
    pub root: String,
    pub reference: String,
    pub remote: String,
    pub branch: String,
    pub preview: Option<Result<PushPreview, OpError>>,
    pub loading: bool,
    pub busy: bool,
    pub scanning: bool,
    pub saving: bool,
    pub set_upstream: bool,
    upstream_touched: bool,
    typed: bool,
    pub failure: Option<OpError>,
    pub blocked: Option<SecretStop>,
    pub gh: GhState,
    pub gh_seq: u64,
    seq: u64,
}

impl PushForm {
    pub fn open(root: &str, reference: &str, seq: u64) -> PushForm {
        PushForm { root: root.to_owned(), reference: reference.to_owned(), seq, gh_seq: seq, ..PushForm::default() }
    }

    pub fn shown(&self) -> Option<&PushPreview> {
        self.preview.as_ref().and_then(|p| p.as_ref().ok())
    }

    pub fn current(&self) -> Option<&PushPreview> {
        self.shown().filter(|p| !self.loading && p.remote == self.remote && p.branch == self.branch)
    }

    pub fn problem(&self) -> Option<BranchNameProblem> {
        if self.shown().is_none() && !self.typed {
            return None;
        }
        check_branch_name(Some(&self.branch)).err()
    }

    pub fn target(&self) -> String {
        format!("{}/{}", self.remote, self.branch)
    }

    fn ready(&self) -> bool {
        !self.busy && !self.saving && self.problem().is_none() && self.current().is_some_and(|p| !p.commits.is_empty() || !p.exists)
    }

    pub fn can_push(&self) -> bool {
        self.blocked.is_none() && self.ready()
    }

    pub fn can_push_anyway(&self) -> bool {
        self.blocked.is_some() && self.ready() && self.current().is_some_and(|p| !p.head.is_empty())
    }

    pub fn command(&self) -> Option<String> {
        let p = self.shown().filter(|_| self.problem().is_none())?;
        let from = if p.head.is_empty() { format!("refs/heads/{}", p.local) } else { short_hash(&p.head) };
        Some(format!("git push --porcelain {} {from}:refs/heads/{}", self.remote, self.branch))
    }

    pub fn first_ask(&mut self, seq: u64) -> PreviewAsk {
        self.loading = true;
        self.seq = seq;
        PreviewAsk { seq, remote: None, branch: self.typed_name() }
    }

    fn typed_name(&self) -> Option<String> {
        Some(self.branch.clone()).filter(|b| self.typed && check_branch_name(Some(b)).is_ok())
    }

    pub fn again(&mut self, seq: u64) -> PreviewAsk {
        if self.remote.is_empty() {
            return self.first_ask(seq);
        }
        self.loading = true;
        self.seq = seq;
        let branch = check_branch_name(Some(&self.branch)).is_ok().then(|| self.branch.clone());
        PreviewAsk { seq, remote: Some(self.remote.clone()), branch }
    }

    pub fn type_branch(&mut self, text: &str, seq: u64) -> bool {
        self.branch = text.to_owned();
        self.typed = true;
        self.failure = None;
        self.blocked = None;
        self.seq = seq;
        self.loading = check_branch_name(Some(text)).is_ok();
        self.loading
    }

    pub fn pick_remote(&mut self, remote: &str, seq: u64) -> PreviewAsk {
        self.remote = remote.to_owned();
        self.failure = None;
        self.blocked = None;
        self.again(seq)
    }

    pub fn toggle_upstream(&mut self) {
        if !self.busy {
            self.set_upstream = !self.set_upstream;
            self.upstream_touched = true;
        }
    }

    pub fn on_preview(&mut self, ask: &PreviewAsk, res: Result<PushPreview, OpError>) -> bool {
        if ask.seq != self.seq {
            return false;
        }
        self.loading = false;
        if let Ok(p) = &res {
            if ask.remote.is_none() {
                self.remote = p.remote.clone();
            }
            if ask.branch.is_none() && (self.branch.is_empty() || ask.remote.is_none()) {
                self.branch = p.branch.clone();
            }
            if !self.upstream_touched {
                self.set_upstream = !p.has_upstream;
            }
        }
        self.preview = Some(res);
        true
    }

    pub fn submit(&mut self, scan: bool) -> Option<PushReq> {
        if self.can_push() { self.request(scan) } else { None }
    }

    fn request(&mut self, scan: bool) -> Option<PushReq> {
        let p = self.current()?;
        let req = PushReq { root: self.root.clone(), reference: self.reference.clone(), remote: p.remote.clone(), branch: p.branch.clone(), set_upstream: self.set_upstream, scan, head: Some(p.head.clone()).filter(|h| !h.is_empty()) };
        self.busy = true;
        self.scanning = scan;
        self.failure = None;
        Some(req)
    }

    pub fn on_push(&mut self, out: PushOutcome) -> bool {
        self.busy = false;
        self.scanning = false;
        match out {
            PushOutcome::Done | PushOutcome::NoUpstream(_) => return true,
            PushOutcome::Blocked(stop) => self.blocked = Some(stop),
            PushOutcome::Failed(e) => self.failure = Some(e).filter(|e| !e.cancelled()),
        }
        false
    }

    pub fn submit_anyway(&mut self) -> Option<PushReq> {
        if !self.can_push_anyway() {
            return None;
        }
        self.blocked = None;
        self.request(false)
    }
}

pub fn problem_key(p: BranchNameProblem) -> &'static str {
    match p {
        BranchNameProblem::Empty => "log.branches.name.empty",
        BranchNameProblem::Space => "log.branches.name.space",
        BranchNameProblem::Dash => "log.branches.name.dash",
        BranchNameProblem::Dots => "log.branches.name.dots",
        BranchNameProblem::Char => "log.branches.name.char",
        BranchNameProblem::Slash => "log.branches.name.slash",
        BranchNameProblem::Lock => "log.branches.name.lock",
        BranchNameProblem::Long => "log.branches.name.long",
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AccountNote {
    pub key: &'static str,
    pub login: String,
    pub repo: String,
}

pub fn account_note(gh: &GhState) -> Option<AccountNote> {
    let g = gh.repo.as_ref().filter(|g| g.choice != "system")?;
    let note = |key, login: &str| Some(AccountNote { key, login: login.to_owned(), repo: format!("{}/{}", g.owner, g.repo) });
    match (&g.account, g.access.as_str()) {
        (None, "none") => note("log.push.noteNobody", ""),
        (Some(a), "none") => note("log.push.noteNone", a.label()),
        (Some(a), "read") => note("log.push.noteRead", a.label()),
        _ => None,
    }
}

#[cfg(test)]
#[path = "push_model_tests.rs"]
mod tests;
