use super::*;
use crate::features::changes::model::{EdgeJump, build_diff, build_diff_opts};
use crate::vm::git::{GitChangeKind, GitFileChange};
use crate::vm::git_sample::SAMPLE_DIFF;
use core_vm::diff::read_diff_opts;

fn base() -> DiffOpts {
    read_diff_opts(None, None)
}

fn split_opts() -> DiffOpts {
    DiffOpts { layout: DiffLayout::Split, ..base() }
}

fn change(p: &str) -> GitFileChange {
    GitFileChange::new(p, GitChangeKind::Modified, false)
}

fn loaded(opts: DiffOpts) -> ChangesState {
    let mut s = ChangesState { opts, ..Default::default() };
    s.set_files(Ok(vec![change("a.rs"), change("b.rs")]));
    s.begin_diff("a.rs");
    s.set_diff(build_diff_opts(SAMPLE_DIFF, "a.rs", &opts));
    s
}

fn items(rows: &[OptRow]) -> Vec<OptItem> {
    rows.iter().filter_map(|r| if let OptRow::Item(i) = r { Some(*i) } else { None }).collect()
}

#[test]
fn options_toggle_and_respect_their_guards() {
    let o = base();
    assert!(!apply_option(o, OptAction::Collapse).collapse);
    let off = apply_option(o, OptAction::Collapse);
    assert_eq!(apply_option(off, OptAction::Context(10)).context, o.context);
    assert_eq!(apply_option(o, OptAction::Context(10)).context, 10);
    assert_eq!(apply_option(o, OptAction::Context(4)).context, o.context);
    assert_eq!(apply_option(o, OptAction::Whitespace(DiffWhitespace::All)).whitespace, DiffWhitespace::All);
    assert_eq!(apply_option(o, OptAction::Highlight(DiffHighlight::Chars)).highlight, DiffHighlight::Chars);
    assert_eq!(apply_option(o, OptAction::Align), o);
    assert_eq!(apply_option(o, OptAction::Sync), o);
    let s = split_opts();
    assert!(apply_option(s, OptAction::Align).align);
    assert_eq!(apply_option(s, OptAction::Sync).sync, !s.sync);
    assert_eq!(apply_option(o, OptAction::PrevFile), o);
}

#[test]
fn menu_rows_mark_checked_and_disable_what_does_not_apply() {
    let inline = items(&option_rows(&base(), false));
    let find = |list: &[OptItem], a: OptAction| *list.iter().find(|i| i.action == a).expect("item");
    assert_eq!(find(&inline, OptAction::Collapse).checked, Some(true));
    assert_eq!(find(&inline, OptAction::Context(3)).checked, Some(true));
    assert!(find(&inline, OptAction::Context(5)).enabled);
    assert!(!find(&inline, OptAction::Align).enabled && !find(&inline, OptAction::Sync).enabled);
    assert!(!find(&inline, OptAction::OpenSource).enabled);
    assert_eq!(find(&inline, OptAction::Whitespace(DiffWhitespace::None)).checked, Some(true));
    assert_eq!(find(&inline, OptAction::Highlight(DiffHighlight::Words)).checked, Some(true));
    let no_collapse = items(&option_rows(&DiffOpts { collapse: false, ..split_opts() }, true));
    assert!(!find(&no_collapse, OptAction::Context(5)).enabled);
    assert!(find(&no_collapse, OptAction::Align).enabled && find(&no_collapse, OptAction::OpenSource).enabled);
    assert!(items(&option_rows(&base(), true)).iter().filter(|i| i.checked.is_none()).count() == 5);
    for a in [OptAction::Whitespace(DiffWhitespace::AllBlank), OptAction::Whitespace(DiffWhitespace::Imports)] {
        assert!(inline.iter().any(|i| i.action == a));
    }
}

#[test]
fn refetch_only_when_the_git_flags_change() {
    let none = base();
    let with = |w| DiffOpts { whitespace: w, ..none };
    assert!(!needs_refetch(&none, &with(DiffWhitespace::Imports)));
    assert!(needs_refetch(&none, &with(DiffWhitespace::All)));
    assert!(needs_refetch(&with(DiffWhitespace::Eol), &with(DiffWhitespace::All)));
    assert!(needs_refetch(&with(DiffWhitespace::All), &with(DiffWhitespace::AllBlank)));
    assert!(!needs_rebuild(&none, &DiffOpts { sync: !none.sync, ..none }));
    assert!(needs_rebuild(&none, &split_opts()));
    assert!(needs_rebuild(&none, &with(DiffWhitespace::Imports)));
}

#[test]
fn keyboard_focus_skips_sections_and_disabled_rows_and_wraps() {
    let rows = option_rows(&base(), false);
    let first = move_focus(&rows, None, 1).expect("first");
    assert!(matches!(rows[first], OptRow::Item(_)));
    assert_eq!(move_focus(&rows, None, -1).map(|i| matches!(rows[i], OptRow::Item(it) if it.action == OptAction::NextFile)), Some(true));
    let last = move_focus(&rows, Some(first), -1).expect("wrap");
    assert!(matches!(rows[last], OptRow::Item(it) if it.enabled));
    assert_eq!(move_focus(&rows, Some(last), 1), Some(first));
    assert_eq!(move_focus(&[OptRow::Section("x")], None, 1), None);
    let skip = move_focus(&rows, Some(2), 1).expect("skip");
    assert!(skip > 2 && matches!(rows[skip], OptRow::Item(it) if it.enabled));
}

#[test]
fn whitespace_other_than_none_locks_hunk_and_block_writes() {
    let mut s = loaded(base());
    assert!(s.can_apply_hunks() && s.can_revert_blocks() && !s.locked());
    s.opts.whitespace = DiffWhitespace::Eol;
    assert!(s.locked() && !s.can_apply_hunks() && !s.can_revert_blocks());
    s.opts.whitespace = DiffWhitespace::Imports;
    assert!(s.locked() && !s.can_revert_blocks());
}

#[test]
fn layout_switch_keeps_file_and_current_block_and_builds_split_only_when_asked() {
    let mut s = loaded(base());
    assert!(s.diff.split.frags.is_empty());
    s.focus_block(1);
    s.opts = split_opts();
    s.set_diff(build_diff_opts(SAMPLE_DIFF, "a.rs", &s.opts));
    assert_eq!((s.selected.as_deref(), s.current), (Some("a.rs"), Some(1)));
    assert_eq!(s.diff.split.frags.len(), s.diff.inline.block_count());
    assert_eq!(s.diff.split_marks.0.len(), s.diff.split.left.len());
    s.opts = base();
    s.set_diff(build_diff_opts(SAMPLE_DIFF, "a.rs", &s.opts));
    assert_eq!((s.selected.as_deref(), s.current), (Some("a.rs"), Some(1)));
    assert!(s.diff.split.left.is_empty());
}

#[test]
fn split_folds_expand_with_their_own_keys() {
    let long: String = (0..30).map(|i| format!(" c{i}\n")).collect();
    let text = format!("--- a/x.txt\n+++ b/x.txt\n@@ -1,31 +1,31 @@\n-a\n+b\n{long}");
    let opts = split_opts();
    let mut s = ChangesState { opts, ..Default::default() };
    s.set_files(Ok(vec![change("x.txt")]));
    s.begin_diff("x.txt");
    s.set_diff(build_diff_opts(&text, "x.txt", &opts));
    let key = s.diff.split.left.iter().find_map(|r| if let core_vm::diff::SplitRow::Fold { key, .. } = r { Some(key.clone()) } else { None }).expect("fold");
    let before = s.diff.split.left.len();
    s.expand_split(&key);
    assert!(s.diff.split.left.len() > before);
    assert!(!s.diff.split.left.iter().any(|r| matches!(r, core_vm::diff::SplitRow::Fold { .. })));
    s.expand_split(&key);
    assert_eq!(s.expanded_split.len(), 1);
    s.begin_diff("other");
    assert!(s.expanded_split.is_empty());
}

#[test]
fn stepping_past_the_last_block_warns_first_then_moves_to_the_next_file() {
    let mut s = loaded(base());
    assert_eq!((s.current, s.diff.inline.block_count()), (Some(0), 2));
    assert_eq!(s.step_change(1), StepResult::Scrolled);
    assert_eq!(s.current, Some(1));
    assert_eq!(s.step_change(1), StepResult::Armed);
    assert_eq!((s.current, s.edge, s.note.clone()), (Some(1), Some(1), Some(Note::Hint("diff.edge.next"))));
    assert_eq!(s.step_change(1), StepResult::File("b.rs".into()));
    assert_eq!((s.edge, s.jump, s.note.clone()), (None, Some(EdgeJump::First), None));
}

#[test]
fn stepping_back_before_the_first_block_goes_to_the_previous_file_last_block() {
    let mut s = loaded(base());
    s.begin_diff("b.rs");
    s.set_diff(build_diff(SAMPLE_DIFF, "b.rs"));
    s.current = Some(0);
    assert_eq!(s.step_change(-1), StepResult::Armed);
    assert_eq!(s.step_change(-1), StepResult::File("a.rs".into()));
    assert_eq!(s.jump, Some(EdgeJump::Last));
    s.begin_diff("a.rs");
    s.set_diff(build_diff(SAMPLE_DIFF, "a.rs"));
    assert_eq!(s.current, Some(1));
}

#[test]
fn edge_warning_resets_when_the_user_moves_elsewhere_and_ends_without_a_neighbor() {
    let mut s = loaded(base());
    s.focus_block(1);
    assert_eq!(s.step_change(1), StepResult::Armed);
    s.focus_block(0);
    assert_eq!(s.edge, None);
    s.focus_block(1);
    assert_eq!(s.step_change(1), StepResult::Armed);
    s.begin_diff("b.rs");
    s.set_diff(build_diff(SAMPLE_DIFF, "b.rs"));
    s.focus_block(1);
    assert_eq!(s.step_change(1), StepResult::Armed);
    assert_eq!(s.step_change(1), StepResult::Blocked);
    assert_eq!(s.note, Some(Note::Hint("diff.edge.none")));
    assert_eq!(s.jump, None);
}

#[test]
fn empty_binary_and_new_file_diffs_step_straight_to_the_neighbor() {
    for text in ["", "diff --git a/x.bin b/x.bin\nBinary files a/x.bin and b/x.bin differ\n", "--- /dev/null\n+++ b/n.txt\n@@ -0,0 +1,2 @@\n+a\n+b\n"] {
        let mut s = loaded(split_opts());
        s.set_diff(build_diff_opts(text, "a.rs", &split_opts()));
        let blocks = s.diff.inline.block_count();
        assert!(blocks <= 1, "{text}");
        let first = s.step_change(1);
        if blocks == 0 {
            assert_eq!(first, StepResult::Armed);
            assert_eq!(s.step_change(1), StepResult::File("b.rs".into()));
        }
    }
    let deleted = build_diff_opts("--- a/d.txt\n+++ /dev/null\n@@ -1,2 +0,0 @@\n-a\n-b\n", "d.txt", &split_opts());
    assert!(deleted.split.right.iter().all(|r| !matches!(r, core_vm::diff::SplitRow::Line { .. })));
    assert_eq!(deleted.split.left.len(), 2);
}

#[test]
fn imports_mode_hides_import_only_blocks_and_reports_the_count() {
    let text = "--- a/m.py\n+++ b/m.py\n@@ -1,5 +1,5 @@\n-import os\n+import sys\n x = 1\n y = 2\n z = 3\n-w = 4\n+w = 5\n";
    let plain = build_diff_opts(text, "m.py", &base());
    assert_eq!((plain.hidden_imports, plain.inline.block_count()), (0, 2));
    let hidden = build_diff_opts(text, "m.py", &DiffOpts { whitespace: DiffWhitespace::Imports, ..base() });
    assert_eq!((hidden.hidden_imports, hidden.inline.block_count()), (1, 1));
    assert!(hidden.inline.rows().all(|r| r.src.is_none()));
    let none = build_diff_opts(SAMPLE_DIFF, "rows.rs", &DiffOpts { whitespace: DiffWhitespace::Imports, ..base() });
    assert_eq!(none.hidden_imports, 0);
}

#[test]
fn wrapped_split_disables_align_and_sync_and_says_why() {
    let rows = lock_wrapped(option_rows(&split_opts(), true));
    assert!(items(&rows).iter().filter(|i| matches!(i.action, OptAction::Align | OptAction::Sync)).all(|i| !i.enabled));
    let at = rows.iter().position(|r| *r == OptRow::Note("diff.opt.wrapLocked")).expect("reason");
    assert!(matches!(rows[at - 1], OptRow::Item(i) if i.action == OptAction::Sync));
    assert_eq!(items(&rows).iter().filter(|i| i.enabled).count(), items(&option_rows(&split_opts(), true)).iter().filter(|i| i.enabled).count() - 2);
}
