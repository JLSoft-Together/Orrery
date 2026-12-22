use super::git_support;

use git_support::{Repo, confirm, mount};
use gpui::{Entity, Focusable, IntoElement, Modifiers, TestAppContext, VisualTestContext, point, px, size};
use orrery_win::features::changes::ChangesView;
use orrery_win::features::changes::model::Confirm;
use orrery_win::features::gitlog::{LogDeps, LogView};
use orrery_win::vm::git_log_sample::{SampleGitLogSource, sample_hash};
use orrery_win::vm::git_process::ProcessGitSource;
use orrery_win::vm::prefs::Prefs;
use orrery_win::vm::prefs_store::PrefsStore;
use orrery_win::vm::watch::ManualWatcher;
use orrery_win::window::main_win::install_globals;
use std::sync::Arc;
use std::time::Duration;

fn bounds(cx: &mut VisualTestContext, selector: &'static str) -> gpui::Bounds<gpui::Pixels> {
    cx.debug_bounds(selector).unwrap_or_else(|| panic!("{selector} not drawn"))
}

fn click(cx: &mut VisualTestContext, selector: &'static str) {
    let at = bounds(cx, selector).center();
    cx.simulate_click(at, Modifiers::none());
    cx.run_until_parked();
}

fn draw(view: &Entity<LogView>, cx: &mut VisualTestContext) {
    let v = view.clone();
    cx.draw(point(px(0.0), px(0.0)), size(px(1100.0), px(760.0)), move |_, _| v.into_any_element());
}

fn settle(view: &Entity<LogView>, cx: &mut VisualTestContext) {
    cx.run_until_parked();
    cx.executor().advance_clock(Duration::from_millis(400));
    cx.run_until_parked();
    draw(view, cx);
    cx.run_until_parked();
}

fn log_mount(cx: &mut TestAppContext, ahead: usize) -> (Entity<LogView>, &mut VisualTestContext) {
    cx.update(|cx| {
        install_globals(&orrery_win::boot::args::StartOpts { prefs: false, ..Default::default() }, false, cx);
        cx.set_global(PrefsStore::memory(Prefs::default()));
    });
    let deps = LogDeps { src: Arc::new(SampleGitLogSource::with_ahead(60, ahead)), watcher: Arc::new(ManualWatcher::default()) };
    let (view, vcx) = cx.add_window_view(move |_, cx| LogView::new("/r/app".into(), deps, cx));
    settle(&view, vcx);
    view.update_in(vcx, |v, window, cx| {
        let h = v.focus_handle(cx);
        window.focus(&h, cx);
    });
    settle(&view, vcx);
    (view, vcx)
}

fn selected(view: &Entity<LogView>, cx: &mut VisualTestContext) -> Option<String> {
    view.read_with(cx, |v, _| v.state().selected.clone())
}

fn one_summary_row_sits_right_above_head(cx: &mut TestAppContext, ahead: usize) {
    let (view, cx) = log_mount(cx, ahead);
    assert_eq!(view.read_with(cx, |v, _| v.boundary_row_index()), Some(0));
    let (summary, head, next) = (bounds(cx, "log-row-outgoing"), bounds(cx, "log-row-0"), bounds(cx, "log-row-1"));
    assert_eq!(summary.bottom(), head.top(), "the summary row is the row right above HEAD");
    assert_eq!(f32::from(summary.size.height), 24.0);
    assert_eq!(f32::from(head.size.height), 24.0);
    assert_eq!(next.top(), head.bottom(), "commit rows below keep their own place");
}

#[gpui::test]
fn outgoing_changes_row_shows_above_head_for_three_commits_ahead(cx: &mut TestAppContext) {
    one_summary_row_sits_right_above_head(cx, 3);
}

#[gpui::test]
fn outgoing_changes_row_shows_even_when_only_one_commit_is_ahead(cx: &mut TestAppContext) {
    one_summary_row_sits_right_above_head(cx, 1);
}

#[gpui::test]
fn a_branch_level_with_its_upstream_has_no_summary_row(cx: &mut TestAppContext) {
    let (view, cx) = log_mount(cx, 0);
    assert_eq!(view.read_with(cx, |v, _| v.boundary_row_index()), None);
    assert!(cx.debug_bounds("log-row-outgoing").is_none());
    assert!(cx.debug_bounds("log-row-0").is_some());
}

#[gpui::test]
fn clicks_and_keys_still_pick_the_right_commit_below_the_summary_row(cx: &mut TestAppContext) {
    let (view, cx) = log_mount(cx, 3);
    click(cx, "log-row-2");
    settle(&view, cx);
    assert_eq!(selected(&view, cx), Some(sample_hash(2)));
    cx.simulate_keystrokes("down");
    settle(&view, cx);
    assert_eq!(selected(&view, cx), Some(sample_hash(3)));
    click(cx, "log-row-outgoing");
    assert_eq!(selected(&view, cx), Some(sample_hash(3)), "the summary row is not a commit");
}

#[gpui::test]
fn filtering_the_log_removes_the_summary_row(cx: &mut TestAppContext) {
    let (view, cx) = log_mount(cx, 3);
    assert!(view.read_with(cx, |v, _| v.boundary_row_index()).is_some());
    view.update(cx, |v, cx| v.filter_text("Commit number 1", cx));
    settle(&view, cx);
    assert_eq!(view.read_with(cx, |v, _| v.boundary_row_index()), None);
    assert!(cx.debug_bounds("log-row-outgoing").is_none());
}

fn mixed_repo(tag: &str) -> Repo {
    let r = Repo::new(tag);
    r.write("a.txt", "1\n2\n3\n");
    r.write("c.txt", "x\n");
    r.write("old.txt", "k1\nk2\n");
    r.save("base");
    r.write("a.txt", "1\n3\n4\n5\n");
    r.write("b.txt", "n1\nn2\n");
    r.git(&["add", "b.txt"]);
    r.write("c.txt", "x\ny\n");
    r.git(&["add", "c.txt"]);
    r.write("c.txt", "x\ny\nz\n");
    r
}

#[gpui::test]
fn group_titles_are_forty_tall_with_a_twenty_four_row_inside_and_files_follow_directly(cx: &mut TestAppContext) {
    let r = mixed_repo("hdr");
    let (_view, cx) = mount(cx, &r, Arc::new(ProcessGitSource::default()));
    let (changes, staged) = (bounds(cx, "chg-sec-u-box"), bounds(cx, "chg-sec-s-box"));
    assert_eq!(f32::from(changes.size.height), 40.0);
    assert_eq!(f32::from(staged.size.height), 40.0);
    assert_eq!(f32::from(bounds(cx, "chg-sec-u").size.height), 24.0);
    let (first, last) = (bounds(cx, "chg-file-0"), bounds(cx, "chg-file-2"));
    assert_eq!(first.top(), changes.bottom(), "the first file starts where the title ends");
    assert_eq!(f32::from(first.size.height), 24.0, "file rows keep their own height");
    assert_eq!(staged.top(), last.bottom(), "the next title starts where the last file ends");
}

#[gpui::test]
fn folding_a_group_pulls_the_next_title_up_by_exactly_the_files_that_left(cx: &mut TestAppContext) {
    let r = mixed_repo("fold");
    let (_view, cx) = mount(cx, &r, Arc::new(ProcessGitSource::default()));
    let before = bounds(cx, "chg-sec-s-box").top();
    click(cx, "chg-sec-u");
    let after = bounds(cx, "chg-sec-s-box").top();
    assert_eq!(f32::from(before - after), 2.0 * 24.0 + 0.0, "two file rows left Changes");
    assert_eq!(f32::from(bounds(cx, "chg-sec-u-box").size.height), 40.0);
}

#[gpui::test]
fn conflicts_get_their_own_group_above_changes(cx: &mut TestAppContext) {
    let r = Repo::conflict("c13", "\n");
    r.write("other.txt", "two\n");
    let (_view, cx) = mount(cx, &r, Arc::new(ProcessGitSource::default()));
    let (c, u) = (bounds(cx, "chg-sec-c-box"), bounds(cx, "chg-sec-u-box"));
    assert!(c.top() < u.top(), "Conflicts sit above Changes");
    assert_eq!(f32::from(c.size.height), 40.0);
    assert!(cx.debug_bounds("chg-sec-s").is_none());
    assert!(cx.debug_bounds("chg-stage-all").is_some(), "Changes keeps its Stage all");
    assert!(cx.debug_bounds("chg-discard-all").is_some());
}

#[gpui::test]
fn discard_all_asks_first_then_restores_every_unstaged_file_and_keeps_the_index(cx: &mut TestAppContext) {
    let r = mixed_repo("dall");
    let (view, cx) = mount(cx, &r, Arc::new(ProcessGitSource::default()));
    click(cx, "chg-discard-all");
    let plan = view.read_with(cx, |v, _| v.state().confirm.clone());
    let Some(Confirm::DiscardAll(plan)) = plan else { panic!("a confirm dialog opens first") };
    let paths: Vec<&str> = plan.changes.iter().map(|f| f.path.as_str()).collect();
    assert_eq!(paths, ["a.txt", "c.txt"]);
    assert!(plan.guards.as_ref().is_some_and(|g| g.len() == 2), "guards are read before the dialog can be accepted");
    assert_eq!(r.read("a.txt"), "1\n3\n4\n5\n", "nothing is touched before the click on OK");
    confirm(&view, cx);
    assert_eq!(r.read("a.txt"), "1\n2\n3\n");
    assert_eq!(r.read("c.txt"), "x\ny\n", "the staged half of c.txt survives");
    assert_eq!(r.git(&["diff", "--cached", "--name-only"]), "b.txt\nc.txt");
    assert!(cx.debug_bounds("chg-discard-all").is_none(), "no unstaged file left");
}

#[gpui::test]
fn cancelling_discard_all_changes_nothing(cx: &mut TestAppContext) {
    let r = mixed_repo("dcan");
    let (view, cx) = mount(cx, &r, Arc::new(ProcessGitSource::default()));
    click(cx, "chg-discard-all");
    view.update(cx, |v, cx| v.cancel_pending(cx));
    cx.run_until_parked();
    assert_eq!(r.read("a.txt"), "1\n3\n4\n5\n");
    assert!(view.read_with(cx, |v, _| v.state().confirm.is_none()));
}

#[gpui::test]
fn the_staged_group_has_its_own_discard_all_and_changes_keeps_the_old_one(cx: &mut TestAppContext) {
    let r = Repo::new("only-staged");
    r.write("a.txt", "1\n");
    r.save("base");
    r.write("b.txt", "n\n");
    r.git(&["add", "b.txt"]);
    let (_view, cx) = mount(cx, &r, Arc::new(ProcessGitSource::default()));
    assert!(cx.debug_bounds("chg-sec-s").is_some());
    assert!(cx.debug_bounds("chg-discard-all").is_none(), "nothing unstaged to discard");
    assert!(cx.debug_bounds("chg-discard-staged").is_some());
    assert!(cx.debug_bounds("chg-unstage-all").is_some());
}

#[gpui::test]
fn f7_style_file_stepping_follows_the_group_order(cx: &mut TestAppContext) {
    let r = mixed_repo("step");
    let (view, cx) = mount(cx, &r, Arc::new(ProcessGitSource::default()));
    git_support::pick(&view, cx, "a.txt");
    let next = |view: &Entity<ChangesView>, cx: &mut VisualTestContext, d: i32| view.read_with(cx, |v, _| v.state().neighbor_file(d));
    assert_eq!(next(&view, cx, 1).as_deref(), Some("c.txt"), "status order would say b.txt, the list says c.txt");
    view.update(cx, |v, cx| v.step_file(1, cx));
    cx.run_until_parked();
    assert_eq!(view.read_with(cx, |v, _| v.state().selected.clone()).as_deref(), Some("c.txt"));
    assert_eq!(next(&view, cx, 1).as_deref(), Some("b.txt"));
    assert_eq!(next(&view, cx, -1).as_deref(), Some("a.txt"));
}
