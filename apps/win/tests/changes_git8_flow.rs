use super::git_support;

use git_support::{Failing, Repo, confirm, mount, pick};
use gpui::{Entity, TestAppContext, VisualTestContext};
use orrery_win::features::changes::ChangesView;
use orrery_win::features::changes::model::{Confirm, Note};
use orrery_win::vm::git::{GitError, GitSource};
use orrery_win::vm::git_flow::{CancelFlag, CommitReq, MOVED, STOPPED};
use orrery_win::vm::git_process::ProcessGitSource;
use orrery_win::vm::prefs::Prefs;
use orrery_win::vm::prefs_store::PrefsStore;
use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::time::{Duration, Instant};

fn say(view: &Entity<ChangesView>, cx: &mut VisualTestContext, text: &str) {
    view.update(cx, |v, cx| v.set_commit_message(text, cx));
}

fn real() -> Arc<ProcessGitSource> {
    Arc::new(ProcessGitSource::default())
}

fn two_commits(tag: &str) -> Repo {
    let r = Repo::new(tag);
    r.write("a.txt", "one\n");
    r.save("base");
    r.write("a.txt", "two\n");
    r.save("Second title\n\nWith a body");
    r
}

fn run_commit(r: &Repo, message: &str, stop_when: &str, amend: bool) -> (Result<String, GitError>, Duration) {
    let git = ProcessGitSource::default();
    let req = CommitReq { message: message.into(), amend, seen: git.stamp(&r.path()).expect("stamp") };
    let cancel = CancelFlag::default();
    let (repo, flag) = (r.path(), cancel.clone());
    let work = std::thread::spawn(move || git.commit(&repo, &req, &flag));
    let mark = r.dir.join(stop_when);
    let limit = Instant::now() + Duration::from_secs(20);
    while !mark.exists() && Instant::now() < limit {
        std::thread::sleep(Duration::from_millis(20));
    }
    assert!(mark.exists());
    let start = Instant::now();
    cancel.store(true, Ordering::SeqCst);
    (work.join().expect("join"), start.elapsed())
}

#[gpui::test]
fn amend_rewrites_only_the_last_commit(cx: &mut TestAppContext) {
    let r = two_commits("amend");
    let base = r.git(&["rev-parse", "HEAD~1"]);
    r.write("a.txt", "three\n");
    r.git(&["add", "-A"]);
    let (view, cx) = mount(cx, &r, real());
    say(&view, cx, "Typed first");
    view.update(cx, |v, cx| v.toggle_amend(cx));
    view.read_with(cx, |v, cx| assert_eq!(v.commit_message(cx), "Typed first"));
    view.update(cx, |v, cx| v.commit(cx));
    cx.run_until_parked();
    assert_eq!(r.git(&["log", "--format=%s"]), "Typed first\nbase");
    assert_eq!(r.git(&["rev-parse", "HEAD~1"]), base);
    assert_eq!(r.git(&["show", "HEAD:a.txt"]), "three");
    view.read_with(cx, |v, _| assert!(matches!(v.state().note, Some(Note::Committed(_))) && !v.state().flow.amend));
}

#[gpui::test]
fn l4_amend_loads_the_old_message_into_an_empty_box(cx: &mut TestAppContext) {
    let r = two_commits("l4");
    let (view, cx) = mount(cx, &r, real());
    view.update(cx, |v, cx| v.toggle_amend(cx));
    view.read_with(cx, |v, cx| assert_eq!(v.commit_message(cx), "Second title\n\nWith a body"));
    view.update(cx, |v, cx| v.toggle_amend(cx));
    view.read_with(cx, |v, cx| assert_eq!(v.commit_message(cx), ""));
}

#[gpui::test]
fn amend_is_refused_when_head_moved_after_the_list_was_read(cx: &mut TestAppContext) {
    let r = two_commits("amend-moved");
    let (view, cx) = mount(cx, &r, real());
    view.update(cx, |v, cx| v.toggle_amend(cx));
    view.read_with(cx, |v, _| assert!(v.state().flow.amending()));
    say(&view, cx, "Mine");
    r.write("b.txt", "other\n");
    r.save("Made elsewhere");
    let head = r.head();
    view.update(cx, |v, cx| v.commit(cx));
    cx.run_until_parked();
    assert_eq!(r.head(), head);
    view.read_with(cx, |v, cx| {
        assert_eq!(v.state().note, Some(Note::Key(MOVED)));
        assert!(!v.state().flow.amend);
        assert_eq!(v.commit_message(cx), "Mine");
    });
}

#[gpui::test]
fn amend_is_not_offered_once_the_commit_is_on_a_remote(cx: &mut TestAppContext) {
    let r = two_commits("amend-pushed");
    r.git(&["init", "-q", "--bare", ".git/far"]);
    r.git(&["remote", "add", "origin", ".git/far"]);
    r.git(&["push", "-q", "origin", "main"]);
    let (view, cx) = mount(cx, &r, real());
    view.update(cx, |v, cx| v.toggle_amend(cx));
    view.read_with(cx, |v, _| assert!(!v.state().flow.can_amend() && !v.state().flow.amend));
    let git = ProcessGitSource::default();
    let req = CommitReq { message: "x".into(), amend: true, seen: git.stamp(&r.path()).expect("stamp") };
    assert!(git.commit(&r.path(), &req, &CancelFlag::default()).is_err());
}

#[test]
fn cancel_kills_the_hook_and_leaves_the_repo_usable() {
    let r = two_commits("cancel");
    r.hook("pre-commit", "echo x > .git/started\nsleep 4\necho x > .git/survived");
    r.write("a.txt", "three\n");
    r.git(&["add", "-A"]);
    let head = r.head();
    let (res, took) = run_commit(&r, "Third", ".git/started", false);
    assert!(matches!(res, Err(GitError::Blocked(STOPPED))), "{res:?}");
    assert!(took < Duration::from_secs(3), "{took:?}");
    assert_eq!(r.head(), head);
    assert_eq!(r.git(&["status", "--porcelain"]), "M  a.txt");
    std::thread::sleep(Duration::from_secs(5));
    assert!(!r.dir.join(".git/survived").exists());
    std::fs::remove_file(r.dir.join(".git/hooks/pre-commit")).expect("hook");
    let git = ProcessGitSource::default();
    let req = CommitReq { message: "Third".into(), amend: false, seen: git.stamp(&r.path()).expect("stamp") };
    git.commit(&r.path(), &req, &CancelFlag::default()).expect("commit after cancel");
}

#[test]
fn l2_a_commit_that_landed_is_reported_even_if_a_hook_changed_the_message() {
    for amend in [false, true] {
        let r = two_commits(&format!("l2-{amend}"));
        r.hook("commit-msg", "echo 'Changed by hook' > \"$1\"");
        r.hook("post-commit", "echo x > .git/started\nsleep 6");
        r.write("a.txt", "three\n");
        r.git(&["add", "-A"]);
        let (res, _) = run_commit(&r, "Third", ".git/started", amend);
        assert!(res.as_ref().is_ok_and(|s| s.ends_with("Changed by hook")), "{res:?}");
    }
}

#[gpui::test]
fn l1_cancel_during_the_scan_stops_it(cx: &mut TestAppContext) {
    let r = two_commits("l1");
    r.write("a.txt", "three\n");
    r.git(&["add", "-A"]);
    let head = r.head();
    let git = Arc::new(Failing::default());
    let (view, cx) = mount(cx, &r, git.clone());
    let before = git.diffs.load(Ordering::SeqCst);
    say(&view, cx, "Third");
    view.update(cx, |v, cx| {
        v.commit(cx);
        v.cancel_commit(cx);
    });
    cx.run_until_parked();
    assert_eq!(r.head(), head);
    assert_eq!(git.diffs.load(Ordering::SeqCst), before);
    view.read_with(cx, |v, cx| {
        assert!(!v.state().busy && !v.state().flow.committing && v.state().note.is_some());
        assert_eq!(v.commit_message(cx), "Third");
    });
}

#[gpui::test]
fn l3_closing_the_pane_during_a_commit_still_drops_the_draft(cx: &mut TestAppContext) {
    let r = two_commits("l3");
    r.write("a.txt", "three\n");
    r.git(&["add", "-A"]);
    {
        let (view, cx) = mount(cx, &r, real());
        cx.update(|_, cx| cx.set_global(PrefsStore::memory(Prefs { secret_guard: false, ..Default::default() })));
        say(&view, cx, "Third");
        view.update(cx, |v, cx| v.commit(cx));
        drop(view);
        cx.update(|window, _| window.remove_window());
        cx.run_until_parked();
    }
    assert_eq!(r.git(&["log", "-1", "--format=%s"]), "Third");
    let (view, cx) = mount(cx, &r, real());
    view.read_with(cx, |v, cx| assert_eq!(v.commit_message(cx), ""));
}

fn stash_with(cx: &mut TestAppContext, tag: &str, untracked: bool) -> Repo {
    let r = two_commits(tag);
    r.write("a.txt", "three\n");
    r.write("new.txt", "new\n");
    let (view, cx) = mount(cx, &r, real());
    view.update_in(cx, |v, window, cx| v.open_stash(window, cx));
    cx.run_until_parked();
    view.update(cx, |v, cx| {
        assert!(v.state().flow.stash.as_ref().is_some_and(|f| f.has_untracked && !f.untracked));
        if untracked {
            v.toggle_stash_untracked(cx);
        }
        v.submit_stash(cx);
    });
    cx.run_until_parked();
    view.read_with(cx, |v, _| assert!(matches!(v.state().note, Some(Note::Stashed(_))), "{:?}", v.state().note));
    assert_eq!(r.read("a.txt"), "two\n");
    assert_eq!(r.git(&["stash", "list"]).lines().count(), 1);
    r
}

#[gpui::test]
fn stash_leaves_untracked_files_unless_asked(cx: &mut TestAppContext) {
    let r = stash_with(cx, "stash-no", false);
    assert_eq!(r.read("new.txt"), "new\n");
    let r = stash_with(cx, "stash-yes", true);
    assert!(!r.dir.join("new.txt").exists());
    r.git(&["stash", "pop", "-q"]);
    assert_eq!((r.read("a.txt").as_str(), r.read("new.txt").as_str()), ("three\n", "new\n"));
}

#[gpui::test]
fn stash_is_refused_when_a_file_changed_under_the_dialog(cx: &mut TestAppContext) {
    let r = two_commits("stash-moved");
    r.write("a.txt", "three\n");
    let (view, cx) = mount(cx, &r, real());
    view.update_in(cx, |v, window, cx| v.open_stash(window, cx));
    cx.run_until_parked();
    r.write("a.txt", "three and more\n");
    view.update(cx, |v, cx| v.submit_stash(cx));
    cx.run_until_parked();
    assert_eq!(r.read("a.txt"), "three and more\n");
    assert_eq!(r.git(&["stash", "list"]), "");
    view.read_with(cx, |v, _| assert_eq!(v.state().note, Some(Note::Key(MOVED))));
}

#[gpui::test]
fn abort_merge_needs_a_confirm_and_the_same_tree(cx: &mut TestAppContext) {
    let r = Repo::conflict("abort", "\n");
    let (view, cx) = mount(cx, &r, real());
    view.update(cx, |v, cx| v.request_abort(cx));
    cx.run_until_parked();
    assert!(r.dir.join(".git/MERGE_HEAD").exists());
    r.write("a.txt", "half resolved by hand\n");
    confirm(&view, cx);
    assert!(r.dir.join(".git/MERGE_HEAD").exists());
    assert_eq!(r.read("a.txt"), "half resolved by hand\n");
    view.read_with(cx, |v, _| assert_eq!(v.state().note, Some(Note::Key(MOVED))));
    view.update(cx, |v, cx| v.request_abort(cx));
    cx.run_until_parked();
    view.read_with(cx, |v, _| assert!(matches!(v.state().confirm, Some(Confirm::AbortMerge { guard: Some(_), .. }))));
    confirm(&view, cx);
    assert!(!r.dir.join(".git/MERGE_HEAD").exists());
    assert_eq!(r.read("a.txt"), "top\nmine\nend\n");
    pick(&view, cx, "a.txt");
    view.read_with(cx, |v, _| assert_eq!(v.state().flow.merge, None));
}

#[gpui::test]
fn the_old_message_leaves_the_box_when_head_moves_and_amend_turns_off(cx: &mut TestAppContext) {
    let r = two_commits("amend-stale");
    let (view, cx) = mount(cx, &r, real());
    view.update(cx, |v, cx| v.toggle_amend(cx));
    r.write("b.txt", "other\n");
    r.save("Made elsewhere");
    view.update(cx, |v, cx| v.refresh(cx));
    cx.run_until_parked();
    view.read_with(cx, |v, cx| assert_eq!((v.state().flow.amend, v.commit_message(cx)), (false, "")));
}

#[gpui::test]
fn the_old_message_leaves_the_box_when_the_commit_gets_pushed(cx: &mut TestAppContext) {
    let r = two_commits("amend-then-push");
    r.git(&["init", "-q", "--bare", ".git/far"]);
    r.git(&["remote", "add", "origin", ".git/far"]);
    let (view, cx) = mount(cx, &r, real());
    view.update(cx, |v, cx| v.toggle_amend(cx));
    view.read_with(cx, |v, cx| assert!(!v.commit_message(cx).is_empty()));
    r.git(&["push", "-q", "origin", "main"]);
    view.update(cx, |v, cx| v.refresh(cx));
    cx.run_until_parked();
    view.read_with(cx, |v, cx| assert_eq!((v.state().flow.amend, v.commit_message(cx)), (false, "")));
}
