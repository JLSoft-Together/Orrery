use super::git_support;

use git_support::{Repo, confirm, mount};
use gpui::{Entity, Modifiers, TestAppContext, VisualTestContext};
use orrery_win::features::changes::ChangesView;
use orrery_win::features::changes::model::Confirm;
use orrery_win::vm::git_process::ProcessGitSource;
use std::sync::Arc;

fn click(cx: &mut VisualTestContext, selector: &'static str) {
    let at = cx.debug_bounds(selector).unwrap_or_else(|| panic!("{selector} not drawn")).center();
    cx.simulate_click(at, Modifiers::none());
    cx.run_until_parked();
}

fn mixed(tag: &str) -> Repo {
    let r = Repo::new(tag);
    r.write("a.txt", "1\n2\n3\n");
    r.write("c.txt", "x\n");
    r.write("old.txt", "k1\nk2\n");
    r.save("base");
    r.write("a.txt", "1\n3\n4\n");
    r.git(&["add", "a.txt"]);
    r.write("b.txt", "n1\n");
    r.git(&["add", "b.txt"]);
    r.git(&["mv", "old.txt", "new.txt"]);
    r.write("c.txt", "x\ny\n");
    r
}

fn plan_of(view: &Entity<ChangesView>, cx: &mut VisualTestContext) -> Option<(usize, bool, bool)> {
    view.read_with(cx, |v, _| match v.state().confirm.clone() {
        Some(Confirm::DiscardAll(p)) => Some((p.changes.len(), p.staged, p.guards.is_some())),
        _ => None,
    })
}

#[cfg(feature = "host")]
#[gpui::test]
fn discard_all_staged_asks_once_with_the_file_count_then_returns_index_and_tree_to_head(cx: &mut TestAppContext) {
    let r = mixed("w2-staged");
    let (view, cx) = mount(cx, &r, Arc::new(ProcessGitSource::default()));
    click(cx, "chg-discard-staged");
    assert_eq!(plan_of(&view, cx), Some((3, true, true)), "3 staged files, staged plan, guards read before OK");
    assert_eq!(r.read("a.txt"), "1\n3\n4\n", "nothing is touched before OK");
    assert!(r.dir.join("b.txt").exists() && r.dir.join("new.txt").exists());
    confirm(&view, cx);
    assert_eq!(r.read("a.txt"), "1\n2\n3\n");
    assert!(!r.dir.join("b.txt").exists(), "a staged new file is removed");
    assert!(!r.dir.join("new.txt").exists(), "the rename target is removed");
    assert_eq!(r.read("old.txt"), "k1\nk2\n", "the rename source is back");
    assert_eq!(r.git(&["diff", "--cached", "--name-only"]), "");
    assert_eq!(r.read("c.txt"), "x\ny\n", "an unstaged-only file is not touched");
    assert_eq!(r.git(&["status", "--porcelain", "--", "*.txt"]), " M c.txt");
    assert!(cx.debug_bounds("chg-discard-staged").is_none(), "no staged file left");
}

#[gpui::test]
fn cancelling_discard_all_staged_changes_nothing(cx: &mut TestAppContext) {
    let r = mixed("w2-cancel");
    let (view, cx) = mount(cx, &r, Arc::new(ProcessGitSource::default()));
    click(cx, "chg-discard-staged");
    view.update(cx, |v, cx| v.cancel_pending(cx));
    cx.run_until_parked();
    assert_eq!(r.git(&["diff", "--cached", "--name-only"]), "a.txt\nb.txt\nnew.txt");
    assert!(view.read_with(cx, |v, _| v.state().confirm.is_none()));
}

#[cfg(feature = "host")]
#[gpui::test]
fn a_file_with_staged_and_unstaged_edits_is_only_unstaged_and_keeps_the_unstaged_edit(cx: &mut TestAppContext) {
    let r = Repo::new("w2-partial");
    r.write("p.txt", "1\n2\n");
    r.save("base");
    r.write("p.txt", "1\n2\n3\n");
    r.git(&["add", "p.txt"]);
    r.write("p.txt", "1\n2\n3\n4\n");
    let (view, cx) = mount(cx, &r, Arc::new(ProcessGitSource::default()));
    click(cx, "chg-discard-staged");
    assert_eq!(plan_of(&view, cx), Some((1, true, true)));
    confirm(&view, cx);
    assert_eq!(r.read("p.txt"), "1\n2\n3\n4\n", "the unstaged edit is not lost");
    assert_eq!(r.git(&["diff", "--cached", "--name-only"]), "");
    assert_eq!(r.git(&["status", "--porcelain", "--", "*.txt"]), " M p.txt");
}

#[cfg(feature = "host")]
#[gpui::test]
fn a_new_file_edited_after_staging_becomes_untracked_and_keeps_its_content(cx: &mut TestAppContext) {
    let r = Repo::new("w2-added-partial");
    r.write("base.txt", "x\n");
    r.save("base");
    r.write("n.txt", "one\n");
    r.git(&["add", "n.txt"]);
    r.write("n.txt", "one\ntwo\n");
    let (_view, cx) = mount(cx, &r, Arc::new(ProcessGitSource::default()));
    click(cx, "chg-discard-staged");
    confirm(&_view, cx);
    assert_eq!(r.read("n.txt"), "one\ntwo\n");
    assert_eq!(r.git(&["status", "--porcelain", "--", "*.txt"]), "?? n.txt");
}

#[cfg(all(target_os = "macos", feature = "host"))]
#[gpui::test]
fn when_the_trash_fails_the_index_is_left_alone(cx: &mut TestAppContext) {
    let flag = |f: &str, p: &std::path::Path| assert!(std::process::Command::new("chflags").arg(f).arg(p).status().expect("chflags").success());
    let r = Repo::new("w2-trashfail");
    r.write("base.txt", "x\n");
    r.save("base");
    r.write("d/n.txt", "new\n");
    r.git(&["add", "d/n.txt"]);
    let (view, cx) = mount(cx, &r, Arc::new(ProcessGitSource::default()));
    click(cx, "chg-discard-staged");
    let file = r.dir.join("d/n.txt");
    flag("uchg", &file);
    confirm(&view, cx);
    flag("nouchg", &file);
    assert!(file.exists(), "the file is still there");
    assert_eq!(r.git(&["diff", "--cached", "--name-only"]), "d/n.txt", "and still staged");
    assert!(view.read_with(cx, |v, _| v.state().note.is_some()), "the owner is told");
}

#[gpui::test]
fn a_file_changed_between_the_dialog_and_ok_is_kept(cx: &mut TestAppContext) {
    let r = mixed("w2-moved");
    let (view, cx) = mount(cx, &r, Arc::new(ProcessGitSource::default()));
    click(cx, "chg-discard-staged");
    r.write("a.txt", "edited meanwhile\n");
    confirm(&view, cx);
    assert_eq!(r.read("a.txt"), "edited meanwhile\n", "the guard saw the file move, so nothing is discarded");
}
