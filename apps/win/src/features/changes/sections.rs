use super::actions::WriteDone;
use super::flow::{is_conflict, stage_paths};
use super::model::Note;
use super::view::ChangesView;
use crate::ui::tokens::Size;
use crate::vm::git::{GitChangeKind, GitDiffSide, GitFileChange};
use crate::vm::git_flow::CONFLICTS;
use gpui::{Context, ListAlignment, ListState};
use std::cell::RefCell;
use std::ops::Range;
use std::rc::Rc;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sec {
    Conflicts,
    Changes,
    Staged,
}

impl Sec {
    pub fn side(self) -> GitDiffSide {
        match self {
            Sec::Staged => GitDiffSide::Staged,
            Sec::Conflicts | Sec::Changes => GitDiffSide::Unstaged,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ListRow {
    Head { sec: Sec, count: usize },
    File { ix: usize, side: GitDiffSide },
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Collapsed {
    conflicts: bool,
    unstaged: bool,
    staged: bool,
}

impl Collapsed {
    pub fn has(self, sec: Sec) -> bool {
        match sec {
            Sec::Conflicts => self.conflicts,
            Sec::Changes => self.unstaged,
            Sec::Staged => self.staged,
        }
    }

    pub fn flip(&mut self, sec: Sec) {
        match sec {
            Sec::Conflicts => self.conflicts = !self.conflicts,
            Sec::Changes => self.unstaged = !self.unstaged,
            Sec::Staged => self.staged = !self.staged,
        }
    }

    pub fn is(self, side: GitDiffSide) -> bool {
        self.has(if side == GitDiffSide::Staged { Sec::Staged } else { Sec::Changes })
    }
}

pub const ORDER: [Sec; 3] = [Sec::Conflicts, Sec::Changes, Sec::Staged];

pub fn in_sec(f: &GitFileChange, sec: Sec) -> bool {
    match sec {
        Sec::Conflicts => f.kind == GitChangeKind::Conflicted,
        Sec::Changes => f.unstaged && f.kind != GitChangeKind::Conflicted,
        Sec::Staged => f.staged && f.kind != GitChangeKind::Conflicted,
    }
}

pub fn in_section(f: &GitFileChange, side: GitDiffSide) -> bool {
    match side {
        GitDiffSide::Unstaged => in_sec(f, Sec::Changes) || in_sec(f, Sec::Conflicts),
        GitDiffSide::Staged => in_sec(f, Sec::Staged),
    }
}

pub fn list_rows(files: &[GitFileChange], collapsed: Collapsed) -> Vec<ListRow> {
    let mut rows = Vec::with_capacity(files.len() + ORDER.len());
    for sec in ORDER {
        let members: Vec<usize> = files.iter().enumerate().filter(|(_, f)| in_sec(f, sec)).map(|(ix, _)| ix).collect();
        if members.is_empty() {
            continue;
        }
        rows.push(ListRow::Head { sec, count: members.len() });
        if !collapsed.has(sec) {
            rows.extend(members.into_iter().map(|ix| ListRow::File { ix, side: sec.side() }));
        }
    }
    rows
}

pub fn ordered_paths(files: &[GitFileChange]) -> Vec<String> {
    let mut out: Vec<String> = Vec::with_capacity(files.len());
    for sec in ORDER {
        for f in files.iter().filter(|f| in_sec(f, sec)) {
            if !out.contains(&f.path) {
                out.push(f.path.clone());
            }
        }
    }
    out
}

pub fn splice_range(old: &[ListRow], new: &[ListRow]) -> Option<(Range<usize>, usize)> {
    if old == new {
        return None;
    }
    let prefix = old.iter().zip(new).take_while(|(a, b)| a == b).count();
    let room = old.len().min(new.len()) - prefix;
    let suffix = old.iter().rev().zip(new.iter().rev()).take(room).take_while(|(a, b)| a == b).count();
    Some((prefix..old.len() - suffix, new.len() - prefix - suffix))
}

pub struct FileList {
    pub state: ListState,
    rows: RefCell<Rc<Vec<ListRow>>>,
}

impl Default for FileList {
    fn default() -> Self {
        FileList { state: ListState::new(0, ListAlignment::Top, Size::LOG_ROW * 8.0), rows: RefCell::default() }
    }
}

impl FileList {
    pub fn sync(&self, next: Vec<ListRow>) -> Rc<Vec<ListRow>> {
        let mut cur = self.rows.borrow_mut();
        if let Some((old, count)) = splice_range(&cur, &next) {
            self.state.splice(old, count);
            *cur = Rc::new(next);
        }
        cur.clone()
    }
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

    pub fn conflicts_collapsed(&self) -> bool {
        self.collapsed.has(Sec::Conflicts)
    }

    pub(super) fn toggle_section(&mut self, sec: Sec, cx: &mut Context<Self>) {
        self.collapsed.flip(sec);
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
            ListRow::Head { sec: Sec::Changes, count: 3 },
            ListRow::File { ix: 0, side: GitDiffSide::Unstaged },
            ListRow::File { ix: 2, side: GitDiffSide::Unstaged },
            ListRow::File { ix: 3, side: GitDiffSide::Unstaged },
            ListRow::Head { sec: Sec::Staged, count: 2 },
            ListRow::File { ix: 1, side: GitDiffSide::Staged },
            ListRow::File { ix: 2, side: GitDiffSide::Staged },
        ];
        assert_eq!(rows, want);
    }

    #[test]
    fn a_collapsed_section_keeps_its_header_and_count_only() {
        let mut c = Collapsed::default();
        c.flip(Sec::Changes);
        let rows = list_rows(&sample(), c);
        assert_eq!(rows[0], ListRow::Head { sec: Sec::Changes, count: 3 });
        assert_eq!(rows[1], ListRow::Head { sec: Sec::Staged, count: 2 });
        assert_eq!(rows.len(), 4);
        c.flip(Sec::Changes);
        assert_eq!(c, Collapsed::default());
    }

    #[test]
    fn a_section_without_files_has_no_header() {
        let only_staged = vec![file("x", GitChangeKind::Added, true, false)];
        assert_eq!(list_rows(&only_staged, Collapsed::default()).len(), 2);
        assert!(list_rows(&[], Collapsed::default()).is_empty());
    }

    #[test]
    fn conflicts_get_their_own_section_above_changes_and_leave_the_other_two() {
        let mut files = sample();
        files.push(file("m.rs", GitChangeKind::Conflicted, true, true));
        let rows = list_rows(&files, Collapsed::default());
        assert_eq!(rows[0], ListRow::Head { sec: Sec::Conflicts, count: 1 });
        assert_eq!(rows[1], ListRow::File { ix: 4, side: GitDiffSide::Unstaged });
        assert_eq!(rows[2], ListRow::Head { sec: Sec::Changes, count: 3 });
        let staged = rows.iter().position(|r| matches!(r, ListRow::Head { sec: Sec::Staged, .. })).expect("staged header");
        assert_eq!(rows[staged], ListRow::Head { sec: Sec::Staged, count: 2 }, "the conflicted file is not counted as staged");
        assert_eq!(rows.iter().filter(|r| matches!(r, ListRow::File { ix: 4, .. })).count(), 1);
    }

    #[test]
    fn a_lone_conflict_is_listed_once_under_conflicts() {
        let rows = list_rows(&[file("m.rs", GitChangeKind::Conflicted, true, true)], Collapsed::default());
        assert_eq!(rows, [ListRow::Head { sec: Sec::Conflicts, count: 1 }, ListRow::File { ix: 0, side: GitDiffSide::Unstaged }]);
        let mut c = Collapsed::default();
        c.flip(Sec::Conflicts);
        assert_eq!(list_rows(&[file("m.rs", GitChangeKind::Conflicted, true, true)], c).len(), 1);
    }

    #[test]
    fn stepping_order_follows_the_sections_not_the_status_order() {
        let mut files = sample();
        files.push(file("m.rs", GitChangeKind::Conflicted, true, true));
        assert_eq!(ordered_paths(&files), ["m.rs", "a.rs", "c.rs", "d.md", "b.rs"]);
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

    fn f(ix: usize) -> ListRow {
        ListRow::File { ix, side: GitDiffSide::Unstaged }
    }

    #[test]
    fn splice_covers_only_the_rows_that_changed() {
        let old = [f(0), f(1), f(2), f(3)];
        assert_eq!(splice_range(&old, &old), None);
        assert_eq!(splice_range(&old, &[f(0), f(1), f(3)]), Some((2..3, 0)));
        assert_eq!(splice_range(&old, &[f(0), f(9), f(1), f(2), f(3)]), Some((1..1, 1)));
        assert_eq!(splice_range(&[], &old), Some((0..0, 4)));
        assert_eq!(splice_range(&old, &[]), Some((0..4, 0)));
        assert_eq!(splice_range(&[f(0)], &[f(0), f(0)]), Some((1..1, 1)));
    }
}
