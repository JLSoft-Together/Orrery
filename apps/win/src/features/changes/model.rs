use crate::ui::kit::{LineTone, Tone};
use crate::vm::diff::{DiffRow, DiffRowKind, diff_counts, parse_diff};
use crate::vm::git::{GitChangeKind, GitError, GitFileChange};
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
pub struct ChangesState {
    pub phase: Phase,
    pub files: Vec<GitFileChange>,
    pub selected: Option<String>,
    pub rows: Rc<Vec<DiffRow>>,
    pub added: usize,
    pub removed: usize,
    pub diff_loading: bool,
}

impl Default for ChangesState {
    fn default() -> Self {
        ChangesState { phase: Phase::Loading, files: Vec::new(), selected: None, rows: Rc::new(Vec::new()), added: 0, removed: 0, diff_loading: false }
    }
}

impl ChangesState {
    pub fn set_files(&mut self, result: Result<Vec<GitFileChange>, GitError>) -> Option<GitFileChange> {
        match result {
            Ok(files) => {
                self.phase = if files.is_empty() { Phase::Empty } else { Phase::Ready };
                let keep = files.iter().find(|f| Some(&f.path) == self.selected.as_ref()).or(files.first()).cloned();
                self.files = files;
                if keep.is_none() {
                    self.clear_diff();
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

    pub fn begin_diff(&mut self, path: &str) {
        self.selected = Some(path.to_owned());
        self.diff_loading = true;
    }

    pub fn set_diff(&mut self, rows: Vec<DiffRow>) {
        let (a, r) = diff_counts(&rows);
        self.rows = Rc::new(rows);
        self.added = a;
        self.removed = r;
        self.diff_loading = false;
    }

    fn clear_diff(&mut self) {
        self.selected = None;
        self.rows = Rc::new(Vec::new());
        self.added = 0;
        self.removed = 0;
        self.diff_loading = false;
    }
}

pub fn parse(text: &str) -> Vec<DiffRow> {
    parse_diff(text)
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
        GitError::Failed(_) => "changes.err.failed",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::vm::git_process::SAMPLE_DIFF;

    fn change(p: &str) -> GitFileChange {
        GitFileChange { path: p.into(), old_path: None, kind: GitChangeKind::Modified, staged: false }
    }

    #[test]
    fn keeps_selection_and_counts_diff() {
        let mut s = ChangesState::default();
        assert_eq!(s.set_files(Ok(vec![change("a"), change("b")])).map(|c| c.path), Some("a".into()));
        s.begin_diff("b");
        s.set_diff(parse(SAMPLE_DIFF));
        assert_eq!((s.added, s.removed), (4, 2));
        assert_eq!(s.set_files(Ok(vec![change("a"), change("b")])).map(|c| c.path), Some("b".into()));
        assert_eq!(s.set_files(Ok(vec![])), None);
        assert_eq!(s.phase, Phase::Empty);
        assert!(s.rows.is_empty());
        s.set_files(Err(GitError::NotRepository));
        assert_eq!(
            error_key(match &s.phase {
                Phase::Failed(e) => e,
                _ => unreachable!(),
            }),
            "changes.err.notRepo"
        );
    }
}
