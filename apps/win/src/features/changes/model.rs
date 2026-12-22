use crate::ui::kit::{LineTone, Tone, step_block};
use crate::vm::comments::{DiffComment, is_stale};
use crate::vm::diff::{DiffRowKind, diff_counts};
use crate::vm::git::{GitBranch, GitChangeKind, GitDiffSide, GitError, GitFileChange};
use crate::vm::status::Status;
use core_vm::diff::Side;
use std::rc::Rc;

mod tones;
pub use super::model_inline::{DiffBuild, SplitSources, build_diff, build_diff_opts, build_fetched, side_number, split_sources};
pub use tones::*;

#[derive(Clone, Debug, PartialEq)]
pub enum Phase {
    Loading,
    Empty,
    Ready,
    Failed(GitError),
}

#[derive(Clone, Debug, PartialEq)]
pub enum Confirm {
    DiscardFile(super::flow::DiscardPlan),
    DiscardAll(super::flow::DiscardAllPlan),
    AbortMerge { kind: String, guard: Option<crate::vm::git_flow::TreeGuard> },
    DiscardHunk { path: String, hunk: usize, side: GitDiffSide, patch: String, preview: Vec<String> },
    RevertBlock { path: String, block: usize, side: GitDiffSide, patch: String, preview: Vec<String> },
    SwitchBranch(String),
    Secrets { req: crate::vm::git_flow::CommitReq, hits: Vec<crate::vm::secret_guard::SecretHit> },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Note {
    Key(&'static str),
    Committed(String),
    Stashed(String),
    Failed(String),
    Sent(usize),
    Sending,
    Hint(&'static str),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EdgeJump {
    First,
    Last,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ChangesState {
    pub phase: Phase,
    pub files: Vec<GitFileChange>,
    pub selected: Option<String>,
    pub side: GitDiffSide,
    pub diff: Rc<DiffBuild>,
    pub added: usize,
    pub removed: usize,
    pub diff_loading: bool,
    pub branches: Vec<GitBranch>,
    pub busy: bool,
    pub note: Option<Note>,
    pub confirm: Option<Confirm>,
    pub sel: Option<(usize, usize)>,
    pub sel_side: Option<Side>,
    pub comments: Vec<DiffComment>,
    pub next_id: u64,
    pub current: Option<usize>,
    pub expanded: Vec<String>,
    pub opts: core_vm::diff::DiffOpts,
    pub expanded_split: Vec<String>,
    pub edge: Option<i32>,
    pub jump: Option<EdgeJump>,
    pub flow: super::flow::FlowState,
}

impl Default for ChangesState {
    fn default() -> Self {
        ChangesState {
            phase: Phase::Loading,
            files: Vec::new(),
            selected: None,
            side: GitDiffSide::Unstaged,
            diff: Rc::new(DiffBuild::default()),
            added: 0,
            removed: 0,
            diff_loading: false,
            branches: Vec::new(),
            busy: false,
            note: None,
            confirm: None,
            sel: None,
            sel_side: None,
            comments: Vec::new(),
            next_id: 1,
            current: None,
            expanded: Vec::new(),
            opts: core_vm::diff::read_diff_opts(None, None),
            expanded_split: Vec::new(),
            edge: None,
            jump: None,
            flow: Default::default(),
        }
    }
}

pub fn side_for(change: &GitFileChange) -> GitDiffSide {
    if change.unstaged { GitDiffSide::Unstaged } else { GitDiffSide::Staged }
}

impl ChangesState {
    pub fn set_files(&mut self, result: Result<Vec<GitFileChange>, GitError>) -> Option<GitFileChange> {
        match result {
            Ok(files) => {
                self.phase = if files.is_empty() { Phase::Empty } else { Phase::Ready };
                let keep = files.iter().find(|f| Some(&f.path) == self.selected.as_ref()).or(files.first()).cloned();
                self.files = files;
                for c in &mut self.comments {
                    if !self.files.iter().any(|f| f.path == c.path) {
                        c.stale = true;
                    }
                }
                match &keep {
                    None => self.clear_diff(),
                    Some(k) if Some(&k.path) != self.selected.as_ref() => self.side = side_for(k),
                    Some(k) if self.side == GitDiffSide::Unstaged && !k.unstaged => self.side = GitDiffSide::Staged,
                    Some(k) if self.side == GitDiffSide::Staged && !k.staged => self.side = GitDiffSide::Unstaged,
                    _ => {}
                }
                keep
            }
            Err(e) => {
                self.files.clear();
                self.clear_diff();
                self.phase = Phase::Failed(e);
                None
            }
        }
    }

    pub fn change(&self, path: &str) -> Option<&GitFileChange> {
        self.files.iter().find(|f| f.path == path)
    }

    pub fn current(&self) -> Option<&GitFileChange> {
        self.selected.as_deref().and_then(|p| self.change(p))
    }

    pub fn begin_diff(&mut self, path: &str) {
        if self.selected.as_deref() != Some(path) {
            self.sel = None;
            self.current = None;
            self.expanded.clear();
            self.expanded_split.clear();
            self.edge = None;
        }
        self.selected = Some(path.to_owned());
        self.diff_loading = true;
    }

    pub fn set_diff(&mut self, build: DiffBuild) {
        let (a, r) = diff_counts(&build.rows);
        self.sel = self.sel.filter(|(_, e)| *e < build.rows.len());
        let blocks = build.inline.block_count();
        let mut build = build;
        if !self.expanded.is_empty() {
            build.set_expanded(&self.expanded);
        }
        if !self.expanded_split.is_empty() {
            build.build_split(&self.expanded_split);
        }
        self.diff = Rc::new(build);
        self.current = self.current.filter(|c| *c < blocks).or((blocks > 0).then_some(0));
        match self.jump.take() {
            Some(EdgeJump::First) => self.current = (blocks > 0).then_some(0),
            Some(EdgeJump::Last) => self.current = blocks.checked_sub(1),
            None => {}
        }
        self.added = a;
        self.removed = r;
        self.diff_loading = false;
        self.reconcile();
    }

    pub fn restore_comments(&mut self, saved: Vec<DiffComment>) {
        let known: std::collections::HashSet<u64> = self.comments.iter().map(|c| c.id).collect();
        let mut merged: Vec<DiffComment> = saved.into_iter().filter(|c| !known.contains(&c.id)).collect();
        merged.append(&mut self.comments);
        let keep = merged.len().saturating_sub(crate::vm::comments::COMMENTS_MAX);
        self.comments = merged.split_off(keep);
        self.next_id = self.comments.iter().map(|c| c.id).max().unwrap_or(0).max(self.next_id.saturating_sub(1)) + 1;
        let files: std::collections::HashSet<&str> = self.files.iter().map(|f| f.path.as_str()).collect();
        let loaded = !matches!(self.phase, Phase::Loading);
        for c in &mut self.comments {
            c.stale = loaded && !files.contains(c.path.as_str());
        }
        self.reconcile();
    }

    fn reconcile(&mut self) {
        let Some(path) = self.selected.clone() else { return };
        let rows = &self.diff.rows;
        let texts = |side: Option<Side>| rows.iter().filter(|r| is_code(r.kind) && side.is_none_or(|s| side_number(r, s).is_some())).map(|r| r.text.as_str()).collect::<Vec<_>>();
        let (all, old, new) = (texts(None), texts(Some(Side::Left)), texts(Some(Side::Right)));
        for c in self.comments.iter_mut().filter(|c| c.path == path) {
            let shown = match c.side {
                None => &all,
                Some(Side::Left) => &old,
                Some(Side::Right) => &new,
            };
            c.stale = is_stale(c, shown);
        }
    }

    pub fn staged_count(&self) -> usize {
        self.files.iter().filter(|f| f.staged && f.kind != GitChangeKind::Conflicted).count()
    }

    pub fn can_apply_hunks(&self) -> bool {
        !self.locked()
            && !self.diff.lossy
            && self.diff.patch.can_apply()
            && self.current().is_some_and(|c| !matches!(c.kind, GitChangeKind::Untracked | GitChangeKind::Conflicted | GitChangeKind::Renamed))
    }

    pub fn current_branch(&self) -> Option<&str> {
        self.branches.iter().find(|b| b.current).map(|b| b.name.as_str())
    }

    pub fn select_row(&mut self, ix: usize, extend: bool) {
        if !self.diff.rows.get(ix).is_some_and(|r| is_code(r.kind)) {
            return;
        }
        self.sel = match (self.sel, extend) {
            (Some((a, _)), true) => Some((a, ix)),
            _ => Some((ix, ix)),
        };
        self.sel_side = None;
    }

    pub fn select_side_row(&mut self, side: Side, ix: usize, extend: bool) {
        let same = self.sel_side == Some(side);
        self.select_row(ix, extend && same);
        self.sel_side = self.sel.map(|_| side);
    }

    pub fn is_side_selected(&self, side: Side, ix: usize) -> bool {
        self.sel_side.is_none_or(|s| s == side) && self.is_selected(ix)
    }

    pub fn sel_range(&self) -> Option<(usize, usize)> {
        self.sel.map(|(a, b)| (a.min(b), a.max(b)))
    }

    pub fn is_selected(&self, ix: usize) -> bool {
        self.sel_range().is_some_and(|(a, b)| (a..=b).contains(&ix))
    }

    pub fn expand(&mut self, key: &str) {
        if self.expanded.iter().any(|k| k == key) {
            return;
        }
        self.expanded.push(key.to_owned());
        let keys = self.expanded.clone();
        Rc::make_mut(&mut self.diff).set_expanded(&keys);
    }

    pub fn step_block(&mut self, delta: i32) -> Option<usize> {
        self.current = step_block(self.current, self.diff.inline.block_count(), delta);
        self.current.and_then(|b| self.diff.inline.scroll_target(b))
    }

    pub fn focus_block(&mut self, block: usize) {
        if block < self.diff.inline.block_count() {
            self.current = Some(block);
            self.edge = None;
        }
    }

    pub fn can_revert_blocks(&self) -> bool {
        self.side == GitDiffSide::Unstaged && self.can_apply_hunks() && !self.diff.inline.binary
    }

    fn clear_diff(&mut self) {
        self.current = None;
        self.expanded.clear();
        self.expanded_split.clear();
        self.edge = None;
        self.selected = None;
        self.diff = Rc::new(DiffBuild::default());
        self.added = 0;
        self.removed = 0;
        self.diff_loading = false;
        self.sel = None;
    }
}

#[cfg(test)]
mod tests;
