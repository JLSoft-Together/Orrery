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
    let n = |id: u64, path: &str| DiffComment { id, path: path.into(), start_line: Some(1), end_line: None, snippet: Vec::new(), text: "t".into(), side: None, stale: false };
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

#[test]
fn a_note_goes_stale_when_a_line_inside_it_changes() {
    let mut s = ChangesState { selected: Some("f".into()), ..ChangesState::default() };
    let note = |id: u64, side| DiffComment {
        id,
        path: "f".into(),
        start_line: Some(1),
        end_line: Some(3),
        snippet: vec!["one".into(), "two".into(), "three".into()],
        text: "t".into(),
        side,
        stale: false,
    };
    s.comments = vec![note(1, None), note(2, Some(core_vm::diff::Side::Left)), note(3, Some(core_vm::diff::Side::Right))];
    s.set_diff(build_diff("--- a/f\n+++ b/f\n@@ -1,3 +1,3 @@\n one\n-two\n+TWO\n three\n", "f"));
    let stale: Vec<bool> = s.comments.iter().map(|c| c.stale).collect();
    assert_eq!(stale, [true, false, true]);
}
