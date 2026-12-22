use super::data::{self, COMPARE_MAX, Compare, MergeMode, Removal, WtRow};
use super::ops::{Between, Config};
use crate::ui::kit::TextInput;
use crate::vm::fetch::Fetch;
use crate::vm::git::GitSource;
use crate::vm::channels::hub;
use crate::vm::git_remote::{self, Access, OpError};
use gpui::{App, AppContext, Context, Entity, FocusHandle, Subscription};
use std::sync::Arc;
use std::collections::HashMap;
use std::rc::Rc;

pub type ActivityFn = Rc<dyn Fn(&App) -> data::Activity>;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Busy {
    Merge(String),
    Remove(String),
    Sweep,
    Config,
    Create,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Note {
    Merged { branch: String, hash: String },
    Removed(usize),
    Skipped(Vec<String>),
    Created { branch: String },
    Suggested { path: String, existed: bool },
    Approved(usize),
    Failed(OpError),
}

pub struct WorktreeView {
    pub(super) repo: String,
    pub(super) rows: Fetch<Vec<WtRow>>,
    pub(super) compare: HashMap<String, Compare>,
    pub(super) open: bool,
    pub(super) busy: Option<Busy>,
    pub(super) note: Option<Note>,
    activity: Option<ActivityFn>,
    pub(super) seq: u64,
    pub(super) expanded: Option<String>,
    pub(super) diff: Fetch<Between>,
    pub(super) config: Option<Fetch<Config>>,
    pub(super) branch_input: Option<(Entity<TextInput>, Subscription)>,
    pub(super) git: Option<Arc<dyn GitSource>>,
    pub(super) focus: FocusHandle,
    pub(super) focus_pending: bool,
}

impl WorktreeView {
    pub fn new(repo: String, cx: &mut Context<Self>) -> WorktreeView {
        let focus = cx.focus_handle();
        let mut v = WorktreeView {
            repo,
            rows: Fetch::Idle,
            compare: HashMap::new(),
            open: false,
            busy: None,
            note: None,
            activity: None,
            seq: 0,
            expanded: None,
            diff: Fetch::Idle,
            config: None,
            branch_input: None,
            git: None,
            focus,
            focus_pending: false,
        };
        v.scan(Access::Quiet, cx);
        v
    }

    pub fn set_activity(&mut self, f: ActivityFn, cx: &mut Context<Self>) {
        self.activity = Some(f);
        self.scan(Access::Quiet, cx);
    }

    fn current_activity(&self, cx: &App) -> data::Activity {
        self.activity.as_ref().map(|f| f(cx)).unwrap_or_default()
    }

    pub fn rows(&self) -> &[WtRow] {
        self.rows.ready().map(Vec::as_slice).unwrap_or_default()
    }

    pub fn compare_of(&self, path: &str) -> Option<&Compare> {
        self.compare.get(path)
    }

    pub fn is_open(&self) -> bool {
        self.open
    }

    pub fn note(&self) -> Option<&Note> {
        self.note.as_ref()
    }

    pub fn busy(&self) -> Option<&Busy> {
        self.busy.as_ref()
    }

    pub fn hidden(&self) -> bool {
        match &self.rows {
            Fetch::Ready(r) => r.is_empty(),
            Fetch::Failed(_) => true,
            _ => true,
        }
    }

    pub fn toggle(&mut self, cx: &mut Context<Self>) {
        self.open = !self.open;
        if self.open {
            self.focus_pending = true;
            self.note = None;
            self.scan(Access::Ask, cx);
        }
        cx.notify();
    }

    pub fn close(&mut self, cx: &mut Context<Self>) {
        self.open = false;
        self.expanded = None;
        self.config = None;
        self.branch_input = None;
        cx.notify();
    }

    pub fn scan(&mut self, access: Access, cx: &mut Context<Self>) {
        if self.rows.ready().is_none() {
            self.rows = Fetch::Loading;
        }
        let (mine, repo, act) = (self.seq, self.repo.clone(), self.current_activity(cx));
        git_remote::ask(cx, &repo, data::SWEEP, data::scan_args(&repo, &act), access, move |v: &mut WorktreeView, reply, cx| {
            if v.seq != mine {
                return;
            }
            let parsed = data::parse_scan(reply);
            if let Ok(rows) = &parsed {
                v.load_compares(rows, cx);
            }
            v.rows = Fetch::from_result(parsed);
            cx.notify();
        });
    }

    fn load_compares(&mut self, rows: &[WtRow], cx: &mut Context<Self>) {
        let items: Vec<(String, String, String)> = rows.iter().filter_map(|r| Some((r.path.clone(), r.root.clone(), r.branch.clone()?))).take(COMPARE_MAX).collect();
        if items.is_empty() {
            return;
        }
        let (hub, repo, mine) = (hub(cx), self.repo.clone(), self.seq);
        let task = cx.background_spawn(async move {
            items.into_iter().filter_map(|(path, root, branch)| data::parse_compare(git_remote::call_repo(hub.as_ref(), &repo, data::COMPARE, &data::compare_args(&root, &branch), Access::Quiet)).ok().map(|c| (path, c))).collect::<Vec<_>>()
        });
        cx.spawn(async move |this, cx| {
            let found = task.await;
            let _ = this.update(cx, |v, cx| {
                if v.seq == mine {
                    v.compare = found.into_iter().collect();
                    cx.notify();
                }
            });
        })
        .detach();
    }

    pub(super) fn row(&self, path: &str) -> Option<WtRow> {
        self.rows().iter().find(|r| r.path == path).cloned()
    }

    pub(super) fn settle(&mut self, note: Option<Note>, cx: &mut Context<Self>) {
        self.busy = None;
        self.note = note;
        self.scan(Access::Quiet, cx);
        cx.notify();
    }

    pub fn merge(&mut self, path: &str, mode: MergeMode, cx: &mut Context<Self>) {
        let Some(row) = self.row(path).filter(|r| self.busy.is_none() && r.can_merge(self.compare.get(&r.path))) else { return };
        let Some(branch) = row.branch.clone() else { return };
        self.busy = Some(Busy::Merge(row.path.clone()));
        self.note = None;
        let repo = self.repo.clone();
        git_remote::ask(cx, &repo, data::MERGE, data::merge_args(&row.root, &branch, mode), Access::Ask, move |v: &mut WorktreeView, reply, cx| match data::parse_merge(reply) {
            Ok(hash) => v.settle(Some(Note::Merged { branch, hash }), cx),
            Err(e) if e.cancelled() => v.settle(None, cx),
            Err(e) => v.settle(Some(Note::Failed(e)), cx),
        });
        cx.notify();
    }

    pub fn remove(&mut self, path: &str, cx: &mut Context<Self>) {
        let Some(row) = self.row(path).filter(|r| self.busy.is_none() && r.can_remove()) else { return };
        self.busy = Some(Busy::Remove(row.path.clone()));
        self.note = None;
        self.remove_paths(vec![row.path], cx);
        cx.notify();
    }

    pub fn sweep(&mut self, cx: &mut Context<Self>) {
        let paths = data::eligible_paths(self.rows());
        if paths.is_empty() || self.busy.is_some() {
            return;
        }
        self.busy = Some(Busy::Sweep);
        self.note = None;
        self.remove_paths(paths, cx);
        cx.notify();
    }

    fn remove_paths(&mut self, paths: Vec<String>, cx: &mut Context<Self>) {
        let (repo, act, hub) = (self.repo.clone(), self.current_activity(cx), hub(cx));
        let items: Vec<(String, String)> = paths.iter().filter_map(|p| self.row(p)).filter_map(|r| Some((r.root, r.branch?))).collect();
        let task = cx.background_spawn(async move {
            data::run_cleanups(hub.as_ref(), &repo, &items)?;
            data::parse_remove(git_remote::call_repo(hub.as_ref(), &repo, data::SWEEP, &data::remove_args(&paths, &act), Access::Ask))
        });
        cx.spawn(async move |this, cx| {
            let result = task.await;
            let _ = this.update(cx, |v, cx| match result {
                Ok(done) => v.settle(removal_note(done), cx),
                Err(e) if e.cancelled() => v.settle(None, cx),
                Err(e) => v.settle(Some(Note::Failed(e)), cx),
            });
        })
        .detach();
    }

    pub fn dismiss_note(&mut self, cx: &mut Context<Self>) {
        self.note = None;
        cx.notify();
    }
}

pub fn removal_note(done: Removal) -> Option<Note> {
    let blocked: Vec<String> = done.skipped.iter().flat_map(|(_, why)| why.clone()).chain(done.failed.iter().map(|(_, e)| e.clone())).collect();
    match (done.removed, blocked.is_empty()) {
        (0, true) => None,
        (0, false) => Some(Note::Skipped(blocked)),
        (n, _) => Some(Note::Removed(n)),
    }
}
