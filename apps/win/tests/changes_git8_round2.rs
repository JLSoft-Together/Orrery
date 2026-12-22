use super::git_support;

use git_support::{Repo, confirm, mount, pick};
use gpui::TestAppContext;
use orrery_win::vm::git::{GitDiffSide, GitPatchAction, GitSource};
use orrery_win::vm::git_process::ProcessGitSource;
use std::sync::Arc;
use std::time::{Duration, Instant};

const ADDED: usize = 9;

fn repeated() -> Vec<String> {
    let mut v: Vec<String> = (0..45).map(|i| ["a", "b", "c", "d", "e", "f", "g", "h", "i"][i % 9].to_owned()).collect();
    v[13] = "E".into();
    v
}

fn text(lines: &[String]) -> String {
    lines.iter().map(|l| format!("{l}\n")).collect()
}

fn edited() -> Vec<String> {
    let mut v: Vec<String> = (0..ADDED).map(|i| format!("new {i}")).collect();
    v.extend(repeated());
    v[ADDED + 22] = "E".into();
    v
}

fn repo(tag: &str) -> Repo {
    let r = Repo::new(tag);
    r.write("a.txt", &text(&repeated()));
    r.save("base");
    r.write("a.txt", &text(&edited()));
    r
}

#[gpui::test]
fn discarding_the_second_hunk_never_lands_on_a_lookalike(cx: &mut TestAppContext) {
    let r = repo("r2-discard");
    let (view, cx) = mount(cx, &r, Arc::new(ProcessGitSource::default()));
    pick(&view, cx, "a.txt");
    view.read_with(cx, |v, _| assert_eq!(v.state().diff.patch.hunks.len(), 2));
    view.update(cx, |v, cx| v.hunk_action(1, GitPatchAction::Discard, cx));
    confirm(&view, cx);
    let mut want = edited();
    want[ADDED + 22] = "e".into();
    assert_eq!(r.read("a.txt"), text(&want));
}

#[gpui::test]
fn staging_the_second_hunk_never_lands_on_a_lookalike(cx: &mut TestAppContext) {
    let r = repo("r2-stage");
    let (view, cx) = mount(cx, &r, Arc::new(ProcessGitSource::default()));
    pick(&view, cx, "a.txt");
    view.update(cx, |v, cx| v.hunk_action(1, GitPatchAction::Stage, cx));
    cx.run_until_parked();
    let mut want = repeated();
    want[22] = "E".into();
    assert_eq!(r.git(&["show", ":a.txt"]), text(&want).trim_end());
    assert_eq!(r.read("a.txt"), text(&edited()));
}

#[gpui::test]
fn unstaging_the_second_hunk_never_lands_on_a_lookalike(cx: &mut TestAppContext) {
    let r = repo("r2-unstage");
    r.git(&["add", "-A"]);
    let (view, cx) = mount(cx, &r, Arc::new(ProcessGitSource::default()));
    pick(&view, cx, "a.txt");
    view.read_with(cx, |v, _| assert_eq!((v.state().side, v.state().diff.patch.hunks.len()), (GitDiffSide::Staged, 2)));
    view.update(cx, |v, cx| v.hunk_action(1, GitPatchAction::Unstage, cx));
    cx.run_until_parked();
    let mut want = edited();
    want[ADDED + 22] = "e".into();
    assert_eq!(r.git(&["show", ":a.txt"]), text(&want).trim_end());
    assert_eq!(r.read("a.txt"), text(&edited()));
}

#[test]
fn a_new_then_edited_file_can_be_unstaged_before_the_first_commit() {
    let r = Repo::new("r2-am");
    r.write("a.txt", "one\n");
    r.git(&["add", "-A"]);
    r.write("a.txt", "two\n");
    ProcessGitSource::default().unstage(&r.path(), &["a.txt".into()]).expect("unstage");
    assert_eq!(r.git(&["status", "--porcelain"]), "?? a.txt");
    assert_eq!(r.read("a.txt"), "two\n");
}

#[test]
fn switch_hooks_see_their_own_globs_and_a_background_process_does_not_fail_it() {
    let r = Repo::new("r2-switch");
    r.write("a.txt", "one\n");
    r.save("base");
    r.git(&["branch", "side"]);
    r.hook("post-checkout", "git ls-files '*.txt' > \"$(git rev-parse --git-common-dir)/seen.txt\"\nsleep 12 &");
    let start = Instant::now();
    ProcessGitSource::default().switch_branch(&r.path(), "side").expect("switch");
    assert!(start.elapsed() < Duration::from_secs(9), "{:?}", start.elapsed());
    assert_eq!(r.read(".git/seen.txt").trim(), "a.txt");
    assert_eq!(r.git(&["branch", "--show-current"]), "side");
}

#[test]
fn unstaging_a_copy_leaves_its_source_staged() {
    let r = Repo::new("r2-copy");
    r.write("a.txt", "one\ntwo\nthree\nfour\nfive\n");
    r.save("base");
    r.git(&["config", "status.renames", "copies"]);
    r.write("b.txt", "one\ntwo\nthree\nfour\nfive\n");
    r.write("a.txt", "one\ntwo\nthree\nfour\nfive\nsix\n");
    r.git(&["add", "-A"]);
    let git = ProcessGitSource::default();
    let copy = git.status(&r.path()).expect("status").into_iter().find(|f| f.path == "b.txt").expect("copy");
    git.unstage(&r.path(), &copy.paths()).expect("unstage");
    assert_eq!(r.git(&["diff", "--cached", "--name-only"]), "a.txt");
}

#[gpui::test]
fn crlf_survives_a_hunk_discard_with_autocrlf_on(cx: &mut TestAppContext) {
    let r = Repo::new("r2-crlf");
    r.git(&["config", "core.autocrlf", "true"]);
    r.write_bytes("a.txt", b"one\r\ntwo\r\nthree\r\n");
    r.save("base");
    r.write_bytes("a.txt", b"one\r\n2\r\nthree\r\n");
    let (view, cx) = mount(cx, &r, Arc::new(ProcessGitSource::default()));
    pick(&view, cx, "a.txt");
    view.update(cx, |v, cx| v.hunk_action(0, GitPatchAction::Discard, cx));
    confirm(&view, cx);
    assert_eq!(r.bytes("a.txt"), b"one\r\ntwo\r\nthree\r\n");
}

#[gpui::test]
fn a_user_config_without_context_lines_cannot_move_a_hunk(cx: &mut TestAppContext) {
    let r = repo("r2-context");
    r.git(&["config", "diff.context", "0"]);
    let (view, cx) = mount(cx, &r, Arc::new(ProcessGitSource::default()));
    pick(&view, cx, "a.txt");
    view.read_with(cx, |v, _| assert!(v.state().diff.patch.hunks[1].iter().any(|l| l.starts_with(' '))));
    view.update(cx, |v, cx| v.hunk_action(1, GitPatchAction::Discard, cx));
    confirm(&view, cx);
    let mut want = edited();
    want[ADDED + 22] = "e".into();
    assert_eq!(r.read("a.txt"), text(&want));
}
