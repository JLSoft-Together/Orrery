use super::actions::WriteDone;
use super::flow::{is_conflict, stage_paths};
use super::model::Note;
use super::view::ChangesView;
use crate::vm::git::{GitChangeKind, GitDiffSide, GitFileChange};
use crate::vm::git_flow::CONFLICTS;
use gpui::Context;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ListRow {
    Head { side: GitDiffSide, count: usize },
    File { ix: usize, side: GitDiffSide },
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Collapsed {
    unstaged: bool,
    staged: bool,
}

impl Collapsed {
    pub fn is(self, side: GitDiffSide) -> bool {
        match side {
            GitDiffSide::Unstaged => self.unstaged,
            GitDiffSide::Staged => self.staged,
        }
    }

    pub fn toggle(&mut self, side: GitDiffSide) {
        match side {
            GitDiffSide::Unstaged => self.unstaged = !self.unstaged,
            GitDiffSide::Staged => self.staged = !self.staged,
        }
    }
}

pub const ORDER: [GitDiffSide; 2] = [GitDiffSide::Unstaged, GitDiffSide::Staged];

pub fn in_section(f: &GitFileChange, side: GitDiffSide) -> bool {
    match side {
        GitDiffSide::Unstaged => f.unstaged || f.kind == GitChangeKind::Conflicted,
        GitDiffSide::Staged => f.staged && f.kind != GitChangeKind::Conflicted,
    }
}

pub fn list_rows(files: &[GitFileChange], collapsed: Collapsed) -> Vec<ListRow> {
    let mut rows = Vec::with_capacity(files.len() + ORDER.len());
    for side in ORDER {
        let members: Vec<usize> = files.iter().enumerate().filter(|(_, f)| in_section(f, side)).map(|(ix, _)| ix).collect();
        if members.is_empty() {
            continue;
        }
        rows.push(ListRow::Head { side, count: members.len() });
        if !collapsed.is(side) {
            rows.extend(members.into_iter().map(|ix| ListRow::File { ix, side }));
        }
    }
    rows
}

pub fn row_selected(f: &GitFileChange, side: GitDiffSide, selected: Option<&str>, shown: GitDiffSide) -> bool {
    let other = match side {
        GitDiffSide::Unstaged => GitDiffSide::Staged,
        GitDiffSide::Staged => GitDiffSide::Unstaged,
    };
    selected == Some(f.path.as_str()) && (shown == side || !in_section(f, other))
}

impl ChangesView {
    pub fn numstat(&self) -> &crate::vm::git::GitNumstat {
        &self.numstat
    }

    pub fn section_collapsed(&self, side: GitDiffSide) -> bool {
        self.collapsed.is(side)
    }

    pub(super) fn toggle_section(&mut self, side: GitDiffSide, cx: &mut Context<Self>) {
        self.collapsed.toggle(side);
        cx.notify();
    }

    pub fn stage_file(&mut self, path: &str, stage: bool, cx: &mut Context<Self>) {
        let Some(f) = self.state.change(path).cloned() else { return };
        if is_conflict(&f) {
            self.state.note = Some(Note::Key(CONFLICTS));
            cx.notify();
            return;
        }
        let paths = stage_paths(&f, stage);
        self.write(cx, move |g, r| if stage { g.stage(r, &paths) } else { g.unstage(r, &paths) }.map(|_| WriteDone::Plain));
    }

    pub(super) fn pick_row(&mut self, path: &str, side: GitDiffSide, window: &mut gpui::Window, cx: &mut Context<Self>) {
        if self.compact.is_some() {
            self.state.side = side;
            self.pick_file(path, window, cx);
        } else if self.state.selected.as_deref() == Some(path) {
            self.set_side(side, cx);
        } else {
            self.state.side = side;
            self.select(path, true, cx);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn file(path: &str, kind: GitChangeKind, staged: bool, unstaged: bool) -> GitFileChange {
        GitFileChange { path: path.into(), old_path: None, kind, staged, unstaged }
    }

    fn sample() -> Vec<GitFileChange> {
        vec![
            file("a.rs", GitChangeKind::Modified, false, true),
            file("b.rs", GitChangeKind::Added, true, false),
            file("c.rs", GitChangeKind::Modified, true, true),
            file("d.md", GitChangeKind::Untracked, false, true),
        ]
    }

    #[test]
    fn changes_come_first_then_staged_and_a_partial_file_sits_in_both() {
        let rows = list_rows(&sample(), Collapsed::default());
        let want = [
            ListRow::Head { side: GitDiffSide::Unstaged, count: 3 },
            ListRow::File { ix: 0, side: GitDiffSide::Unstaged },
            ListRow::File { ix: 2, side: GitDiffSide::Unstaged },
            ListRow::File { ix: 3, side: GitDiffSide::Unstaged },
            ListRow::Head { side: GitDiffSide::Staged, count: 2 },
            ListRow::File { ix: 1, side: GitDiffSide::Staged },
            ListRow::File { ix: 2, side: GitDiffSide::Staged },
        ];
        assert_eq!(rows, want);
    }

    #[test]
    fn a_collapsed_section_keeps_its_header_and_count_only() {
        let mut c = Collapsed::default();
        c.toggle(GitDiffSide::Unstaged);
        let rows = list_rows(&sample(), c);
        assert_eq!(rows[0], ListRow::Head { side: GitDiffSide::Unstaged, count: 3 });
        assert_eq!(rows[1], ListRow::Head { side: GitDiffSide::Staged, count: 2 });
        assert_eq!(rows.len(), 4);
        c.toggle(GitDiffSide::Unstaged);
        assert_eq!(c, Collapsed::default());
    }

    #[test]
    fn a_section_without_files_has_no_header() {
        let only_staged = vec![file("x", GitChangeKind::Added, true, false)];
        assert_eq!(list_rows(&only_staged, Collapsed::default()).len(), 2);
        assert!(list_rows(&[], Collapsed::default()).is_empty());
    }

    #[test]
    fn a_conflicted_file_is_listed_once_under_changes() {
        let rows = list_rows(&[file("m.rs", GitChangeKind::Conflicted, true, true)], Collapsed::default());
        assert_eq!(rows, [ListRow::Head { side: GitDiffSide::Unstaged, count: 1 }, ListRow::File { ix: 0, side: GitDiffSide::Unstaged }]);
    }

    #[test]
    fn only_the_section_being_shown_is_highlighted_for_a_partial_file() {
        let partial = file("c.rs", GitChangeKind::Modified, true, true);
        assert!(row_selected(&partial, GitDiffSide::Unstaged, Some("c.rs"), GitDiffSide::Unstaged));
        assert!(!row_selected(&partial, GitDiffSide::Staged, Some("c.rs"), GitDiffSide::Unstaged));
        let staged_only = file("b.rs", GitChangeKind::Added, true, false);
        assert!(row_selected(&staged_only, GitDiffSide::Staged, Some("b.rs"), GitDiffSide::Unstaged), "a lone row stays marked whatever side the compact list holds");
        assert!(!row_selected(&partial, GitDiffSide::Unstaged, Some("x.rs"), GitDiffSide::Unstaged));
    }
}
