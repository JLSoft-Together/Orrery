use crate::ui::kit::{DiffModel, LineTone, Tone, step_block};
use crate::ui::syntax::{Lang, LineState, line_states};
use crate::vm::comments::{DiffComment, is_stale};
use crate::vm::diff::{DiffRow, DiffRowKind, diff_counts, parse_diff};
use crate::vm::git::{GitBranch, GitChangeKind, GitDiffSide, GitError, GitFileChange};
use crate::vm::git_patch::DiffPatch;
use crate::vm::status::Status;
use std::rc::Rc;

#[derive(Clone, Debug, PartialEq)]
pub enum Phase {
    Loading,
    Empty,
    Ready,
    Failed(GitError),
}

#[derive(Clone, Debug, PartialEq)]
pub enum Confirm {
    DiscardFile(GitFileChange),
    DiscardHunk { path: String, hunk: usize, preview: Vec<String> },
    RevertBlock { path: String, block: usize, side: GitDiffSide, patch: String, preview: Vec<String> },
    SwitchBranch(String),
    Secrets { message: String, hits: Vec<crate::vm::secret_guard::SecretHit> },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Note {
    Key(&'static str),
    Committed(String),
    Failed(String),
    Sent(usize),
    Sending,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct DiffBuild {
    pub rows: Vec<DiffRow>,
    pub hunk_of_row: Vec<Option<usize>>,
    pub patch: DiffPatch,
    pub states: Vec<LineState>,
    pub widest: usize,
    pub text: std::sync::Arc<str>,
    pub hunk_row: Vec<usize>,
    pub inline: DiffModel,
    pub file: std::sync::Arc<core_vm::diff::DiffFile>,
    pub base: std::sync::Arc<core_vm::diff::InlineBase>,
}

pub fn build_diff(text: &str, path: &str) -> DiffBuild {
    let rows = parse_diff(text);
    let mut hunk = None;
    let hunk_of_row = rows
        .iter()
        .map(|r| {
            if r.kind == DiffRowKind::Hunk {
                hunk = Some(hunk.map_or(0, |h| h + 1));
                return hunk;
            }
            None
        })
        .collect();
    let hunk_row = rows.iter().enumerate().filter(|(_, r)| r.kind == DiffRowKind::Hunk).map(|(i, _)| i).collect::<Vec<_>>();
    let states = Lang::detect(path).map(|l| line_states(l, rows.iter().map(|r| r.text.as_str()))).unwrap_or_default();
    let mut build = DiffBuild { rows, hunk_of_row, patch: DiffPatch::parse(text), states, widest: 0, text: std::sync::Arc::from(text), hunk_row, inline: DiffModel::default(), file: Default::default(), base: Default::default() };
    build.parse_inline();
    build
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
    pub comments: Vec<DiffComment>,
    pub next_id: u64,
    pub current: Option<usize>,
    pub expanded: Vec<String>,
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
            comments: Vec::new(),
            next_id: 1,
            current: None,
            expanded: Vec::new(),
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
        self.diff = Rc::new(build);
        self.current = self.current.filter(|c| *c < blocks).or((blocks > 0).then_some(0));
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
        let texts: Vec<&str> = self.diff.rows.iter().filter(|r| is_code(r.kind)).map(|r| r.text.as_str()).collect();
        for c in self.comments.iter_mut().filter(|c| c.path == path) {
            c.stale = is_stale(c, &texts);
        }
    }

    pub fn staged_count(&self) -> usize {
        self.files.iter().filter(|f| f.staged).count()
    }

    pub fn can_commit(&self, message: &str) -> bool {
        !self.busy && self.staged_count() > 0 && !message.trim().is_empty()
    }

    pub fn can_apply_hunks(&self) -> bool {
        self.diff.patch.can_apply() && self.current().is_some_and(|c| !matches!(c.kind, GitChangeKind::Untracked | GitChangeKind::Conflicted | GitChangeKind::Renamed))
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
        }
    }

    pub fn can_revert_blocks(&self) -> bool {
        self.side == GitDiffSide::Unstaged && self.can_apply_hunks() && !self.diff.inline.binary
    }

    fn clear_diff(&mut self) {
        self.current = None;
        self.expanded.clear();
        self.selected = None;
        self.diff = Rc::new(DiffBuild::default());
        self.added = 0;
        self.removed = 0;
        self.diff_loading = false;
        self.sel = None;
    }
}

pub fn is_code(kind: DiffRowKind) -> bool {
    matches!(kind, DiffRowKind::Added | DiffRowKind::Removed | DiffRowKind::Context)
}

pub fn line_tone(kind: DiffRowKind) -> LineTone {
    match kind {
        DiffRowKind::Added => LineTone::Added,
        DiffRowKind::Removed => LineTone::Removed,
        DiffRowKind::Hunk => LineTone::Hunk,
        DiffRowKind::Meta | DiffRowKind::Note => LineTone::Meta,
        DiffRowKind::Context => LineTone::Plain,
    }
}

pub fn kind_tone(kind: GitChangeKind) -> Tone {
    match kind {
        GitChangeKind::Added | GitChangeKind::Untracked => Tone::Status(Status::Done),
        GitChangeKind::Deleted | GitChangeKind::Conflicted => Tone::Status(Status::Error),
        GitChangeKind::Renamed | GitChangeKind::TypeChanged => Tone::Accent,
        GitChangeKind::Modified => Tone::Status(Status::Waiting),
    }
}

pub fn error_key(e: &GitError) -> &'static str {
    match e {
        GitError::Unavailable => "changes.err.unavailable",
        GitError::NotRepository => "changes.err.notRepo",
        GitError::TimedOut => "changes.err.timeout",
        GitError::Failed(_) | GitError::Rejected(_) => "changes.err.failed",
        GitError::InvalidName => "changes.err.invalid",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::vm::git_sample::SAMPLE_DIFF;

    fn change(p: &str) -> GitFileChange {
        GitFileChange::new(p, GitChangeKind::Modified, false)
    }

    #[test]
    fn keeps_selection_and_counts_diff() {
        let mut s = ChangesState::default();
        assert_eq!(s.set_files(Ok(vec![change("a"), change("b")])).map(|c| c.path), Some("a".into()));
        s.begin_diff("b");
        s.set_diff(build_diff(SAMPLE_DIFF, "b.rs"));
        assert_eq!((s.added, s.removed), (5, 2));
        assert_eq!(s.diff.hunk_of_row.iter().flatten().count(), 2);
        assert!(!s.diff.states.is_empty());
        assert_eq!(s.set_files(Ok(vec![change("a"), change("b")])).map(|c| c.path), Some("b".into()));
        assert_eq!(s.set_files(Ok(vec![])), None);
        assert_eq!(s.phase, Phase::Empty);
        assert!(s.diff.rows.is_empty());
        s.set_files(Err(GitError::NotRepository));
        assert_eq!(error_key(&GitError::Rejected("x".into())), "changes.err.failed");
    }

    #[test]
    fn restored_notes_merge_and_mark_missing_files_stale() {
        let mut s = ChangesState::default();
        let n = |id: u64, path: &str| DiffComment { id, path: path.into(), start_line: Some(1), end_line: None, snippet: Vec::new(), text: "t".into(), stale: false };
        s.comments.push(n(1, "a"));
        s.restore_comments(vec![n(1, "a"), n(7, "gone")]);
        assert_eq!(s.comments.iter().map(|c| c.id).collect::<Vec<_>>(), [7, 1]);
        assert_eq!(s.next_id, 8);
        assert!(!s.comments.iter().any(|c| c.stale));
        s.set_files(Ok(vec![change("a")]));
        assert!(s.comments.iter().find(|c| c.id == 7).is_some_and(|c| c.stale));
        assert!(s.comments.iter().find(|c| c.id == 1).is_some_and(|c| !c.stale));
    }

    #[test]
    fn side_follows_stage_state() {
        let mut s = ChangesState::default();
        let mut staged = change("a");
        (staged.staged, staged.unstaged) = (true, false);
        s.set_files(Ok(vec![staged.clone()]));
        assert_eq!(s.side, GitDiffSide::Staged);
        assert_eq!(s.staged_count(), 1);
        assert!(s.can_commit("msg") && !s.can_commit("  "));
        s.busy = true;
        assert!(!s.can_commit("msg"));
    }

    #[test]
    fn row_selection_extends_and_skips_meta() {
        let mut s = ChangesState::default();
        s.set_files(Ok(vec![change("a")]));
        s.begin_diff("a");
        s.set_diff(build_diff(SAMPLE_DIFF, "a.rs"));
        s.select_row(0, false);
        assert_eq!(s.sel, None);
        let first = s.diff.rows.iter().position(|r| is_code(r.kind)).expect("code row");
        s.select_row(first + 3, false);
        s.select_row(first, true);
        assert_eq!(s.sel_range(), Some((first, first + 3)));
        assert!(s.is_selected(first + 1));
        assert!(s.can_apply_hunks());
    }
}
