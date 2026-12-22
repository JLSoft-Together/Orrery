use super::git_support;

use git_support::{Failing, Repo, mount};
use gpui::{Entity, Modifiers, TestAppContext, VisualTestContext};
use orrery_win::features::changes::ChangesView;
use orrery_win::features::gitlog::{LogDeps, LogView};
use orrery_win::vm::git::{GitDiffSide, GitSource};
use orrery_win::vm::git_log_sample::{SampleGitLogSource, sample_hash};
use orrery_win::vm::git_process::ProcessGitSource;
use orrery_win::vm::watch::ManualWatcher;
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;

fn mixed_repo(tag: &str) -> Repo {
    let r = Repo::new(tag);
    r.write("a.txt", "1\n2\n3\n");
    r.write("c.txt", "x\n");
    r.write("old.txt", "k1\nk2\nk3\nk4\n");
    r.save("base");
    r.write("a.txt", "1\n3\n4\n5\n");
    r.write("b.txt", "n1\nn2\nn3\nn4\n");
    r.git(&["add", "b.txt"]);
    r.write("c.txt", "x\ny\n");
    r.git(&["add", "c.txt"]);
    r.write("c.txt", "x\ny\nz\nw\n");
    r
}

fn click(cx: &mut VisualTestContext, selector: &'static str) {
    let at = cx.debug_bounds(selector).unwrap_or_else(|| panic!("{selector} not drawn")).center();
    cx.simulate_click(at, Modifiers::none());
    cx.run_until_parked();
}

fn top(cx: &mut VisualTestContext, selector: &'static str) -> f32 {
    f32::from(cx.debug_bounds(selector).unwrap_or_else(|| panic!("{selector} not drawn")).top())
}

fn collapsed(view: &Entity<ChangesView>, side: GitDiffSide, cx: &mut VisualTestContext) -> bool {
    view.read_with(cx, |v, _| v.section_collapsed(side))
}

#[test]
fn numstat_reads_both_sides_from_real_git() {
    let r = mixed_repo("n1");
    r.write_bytes("bin.dat", &[0, 1, 2, 0, 3]);
    r.git(&["add", "bin.dat"]);
    r.git(&["mv", "old.txt", "new.txt"]);
    let n = ProcessGitSource::default().numstat(&r.path()).expect("numstat");
    assert_eq!(n.get(GitDiffSide::Unstaged, "a.txt"), Some((2, 1)));
    assert_eq!(n.get(GitDiffSide::Unstaged, "c.txt"), Some((2, 0)));
    assert_eq!(n.get(GitDiffSide::Unstaged, "b.txt"), None);
    assert_eq!(n.get(GitDiffSide::Staged, "b.txt"), Some((4, 0)));
    assert_eq!(n.get(GitDiffSide::Staged, "c.txt"), Some((1, 0)));
    assert_eq!(n.get(GitDiffSide::Staged, "new.txt"), Some((0, 0)), "a rename is keyed by its new path");
    assert_eq!(n.get(GitDiffSide::Staged, "old.txt"), None);
    assert_eq!(n.get(GitDiffSide::Staged, "bin.dat"), None, "binary files have no numbers");
}

#[test]
fn numstat_outside_a_repository_is_an_error_not_an_empty_answer() {
    let dir = std::env::temp_dir().join(format!("orrery-win-fix13a-none-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("dir");
    assert!(ProcessGitSource::default().numstat(&dir.to_string_lossy()).is_err());
    let _ = std::fs::remove_dir_all(&dir);
}

#[gpui::test]
fn every_row_carries_its_own_numbers_per_section(cx: &mut TestAppContext) {
    let r = mixed_repo("rows");
    let (view, cx) = mount(cx, &r, Arc::new(ProcessGitSource::default()));
    let n = view.read_with(cx, |v, _| v.numstat().clone());
    assert_eq!(n.get(GitDiffSide::Unstaged, "a.txt"), Some((2, 1)));
    for sel in ["chg-counts-0", "chg-counts-2", "chg-counts-s1", "chg-counts-s2"] {
        assert!(cx.debug_bounds(sel).is_some(), "{sel} is drawn");
    }
    assert!(cx.debug_bounds("chg-counts-1").is_none(), "b.txt is not in Changes");
    assert!(cx.debug_bounds("chg-file-1").is_none(), "b.txt is only in Staged");
}

#[gpui::test]
fn a_source_without_numstat_draws_no_numbers_on_rows_it_has_no_data_for(cx: &mut TestAppContext) {
    let r = mixed_repo("nodata");
    let (view, cx) = mount(cx, &r, Arc::new(Failing::default()));
    assert!(view.read_with(cx, |v, _| v.numstat().is_empty()));
    assert!(cx.debug_bounds("chg-file-2").is_some());
    for sel in ["chg-counts-2", "chg-counts-s1", "chg-counts-s2"] {
        assert!(cx.debug_bounds(sel).is_none(), "{sel}: nothing is invented");
    }
}

#[gpui::test]
fn files_are_split_under_changes_and_staged_headers_and_a_partial_file_sits_in_both(cx: &mut TestAppContext) {
    let r = mixed_repo("split");
    let (_view, cx) = mount(cx, &r, Arc::new(ProcessGitSource::default()));
    let order = ["chg-sec-u", "chg-file-0", "chg-file-2", "chg-sec-s", "chg-file-s1", "chg-file-s2"];
    let ys: Vec<f32> = order.iter().map(|s| top(cx, s)).collect();
    assert!(ys.windows(2).all(|w| w[0] < w[1]), "{order:?} run top to bottom: {ys:?}");
    assert!(cx.debug_bounds("chg-sec-u").is_some_and(|b| f32::from(b.size.height) == 24.0), "header is one row tall");
}

#[gpui::test]
fn a_header_folds_its_section_and_its_stage_all_button_does_not(cx: &mut TestAppContext) {
    let r = mixed_repo("fold");
    let (view, cx) = mount(cx, &r, Arc::new(ProcessGitSource::default()));
    let staged_head = top(cx, "chg-sec-s");
    click(cx, "chg-sec-u");
    assert!(collapsed(&view, GitDiffSide::Unstaged, cx));
    assert!(cx.debug_bounds("chg-file-0").is_none(), "folded section hides its rows");
    assert!(top(cx, "chg-sec-s") < staged_head, "Staged header moves up");
    assert!(cx.debug_bounds("chg-sec-u").is_some(), "the header stays");
    click(cx, "chg-sec-u");
    assert!(!collapsed(&view, GitDiffSide::Unstaged, cx));
    assert!(cx.debug_bounds("chg-file-0").is_some());
    click(cx, "chg-unstage-all");
    assert!(!collapsed(&view, GitDiffSide::Staged, cx), "the button did not fold the section behind it");
    assert!(cx.debug_bounds("chg-sec-s").is_none(), "everything is unstaged now, so no Staged header");
    assert!(r.git(&["diff", "--cached", "--name-only"]).is_empty());
}

#[gpui::test]
fn a_row_opens_the_side_of_its_own_section(cx: &mut TestAppContext) {
    let r = mixed_repo("side");
    let (view, cx) = mount(cx, &r, Arc::new(ProcessGitSource::default()));
    click(cx, "chg-file-s2");
    let (side, sel, rows) = view.read_with(cx, |v, _| (v.state().side, v.state().selected.clone(), v.state().diff.rows.len()));
    assert_eq!((side, sel.as_deref()), (GitDiffSide::Staged, Some("c.txt")));
    assert!(rows > 0, "the staged diff loaded");
    click(cx, "chg-file-2");
    assert_eq!(view.read_with(cx, |v, _| (v.state().side, v.state().selected.clone())), (GitDiffSide::Unstaged, Some("c.txt".into())));
    click(cx, "chg-file-s1");
    assert_eq!(view.read_with(cx, |v, _| (v.state().side, v.state().selected.clone())), (GitDiffSide::Staged, Some("b.txt".into())));
}

#[gpui::test]
fn staging_a_file_moves_its_row_and_its_numbers_to_the_staged_section(cx: &mut TestAppContext) {
    let r = mixed_repo("move");
    let (view, cx) = mount(cx, &r, Arc::new(ProcessGitSource::default()));
    view.update(cx, |v, cx| v.stage_file("a.txt", true, cx));
    cx.run_until_parked();
    assert!(cx.debug_bounds("chg-file-0").is_none(), "a.txt left Changes");
    assert!(cx.debug_bounds("chg-file-s0").is_some(), "a.txt is in Staged");
    assert!(cx.debug_bounds("chg-counts-s0").is_some());
    assert_eq!(view.read_with(cx, |v, _| v.numstat().get(GitDiffSide::Staged, "a.txt")), Some((2, 1)));
    view.update(cx, |v, cx| v.stage_file("a.txt", false, cx));
    cx.run_until_parked();
    assert!(cx.debug_bounds("chg-file-0").is_some() && cx.debug_bounds("chg-file-s0").is_none());
}

#[gpui::test]
fn the_compact_list_has_the_same_headers_and_hands_the_clicked_file_to_the_tab(cx: &mut TestAppContext) {
    let r = mixed_repo("compact");
    let (view, cx) = mount(cx, &r, Arc::new(ProcessGitSource::default()));
    let seen: Rc<RefCell<Vec<String>>> = Rc::default();
    let log = seen.clone();
    view.update(cx, |v, cx| v.set_compact(Rc::new(move |_, path, _, _| log.borrow_mut().push(path.to_owned())), cx));
    cx.run_until_parked();
    assert!(cx.debug_bounds("chg-sec-u").is_some() && cx.debug_bounds("chg-sec-s").is_some());
    assert!(cx.debug_bounds("chg-counts-s1").is_some(), "the compact rows carry numbers too");
    click(cx, "chg-file-s1");
    assert_eq!(*seen.borrow(), ["b.txt"]);
    assert_eq!(view.read_with(cx, |v, _| v.state().selected.clone()).as_deref(), Some("b.txt"), "the row is marked");
    click(cx, "chg-sec-s");
    assert!(collapsed(&view, GitDiffSide::Staged, cx));
}

fn log_view(cx: &mut TestAppContext, ahead: usize) -> (Entity<LogView>, &mut VisualTestContext) {
    cx.update(|cx| orrery_win::window::main_win::install_globals(&orrery_win::boot::args::StartOpts { prefs: false, ..Default::default() }, false, cx));
    let deps = LogDeps { src: Arc::new(SampleGitLogSource::with_ahead(60, ahead)), watcher: Arc::new(ManualWatcher::default()) };
    let (view, vcx) = cx.add_window_view(|_, cx| LogView::new("/r/app".into(), deps, cx));
    vcx.run_until_parked();
    (view, vcx)
}

#[gpui::test]
fn commits_ahead_of_the_upstream_are_marked_outgoing(cx: &mut TestAppContext) {
    let (view, cx) = log_view(cx, 3);
    let out: Vec<bool> = (0..5).map(|i| view.read_with(cx, |v, _| v.is_outgoing(&sample_hash(i)))).collect();
    assert_eq!(out, [true, true, true, false, false]);
}

#[gpui::test]
fn a_branch_level_with_its_upstream_marks_nothing(cx: &mut TestAppContext) {
    let (view, cx) = log_view(cx, 0);
    assert!((0..5).all(|i| !view.read_with(cx, |v, _| v.is_outgoing(&sample_hash(i)))));
}
