use super::git_support;

use git_support::{Repo, confirm, mount, pick};
use gpui::TestAppContext;
use orrery_win::vm::git::{GitChangeKind, GitDiffSide, GitError, GitFileChange, GitPatchAction, GitSource};
use orrery_win::vm::git_flow::{CancelFlag, CommitReq};
use orrery_win::vm::git_patch::DiffPatch;
use orrery_win::vm::git_process::ProcessGitSource;
use std::sync::Arc;
use std::time::{Duration, Instant};

fn commit(git: &ProcessGitSource, repo: &str, message: &str) -> Result<String, GitError> {
    git.commit(repo, &CommitReq { message: message.into(), amend: false, seen: git.stamp(repo)? }, &CancelFlag::default())
}

#[gpui::test]
fn h1_discard_never_empties_a_file_added_with_intent(cx: &mut TestAppContext) {
    let r = Repo::new("h1");
    r.write("a.txt", "one\n");
    r.save("base");
    r.write("new.txt", "only copy\n");
    r.git(&["add", "-N", "new.txt"]);
    let (view, cx) = mount(cx, &r, Arc::new(ProcessGitSource::default()));
    view.update(cx, |v, cx| v.request_discard("new.txt", cx));
    cx.run_until_parked();
    confirm(&view, cx);
    assert_eq!(r.read("new.txt"), "only copy\n");
    view.read_with(cx, |v, _| assert!(v.state().note.is_some()));
    pick(&view, cx, "new.txt");
    view.update(cx, |v, cx| v.hunk_action(0, GitPatchAction::Discard, cx));
    confirm(&view, cx);
    assert_eq!(r.read("new.txt"), "only copy\n");
    view.update(cx, |v, cx| v.request_revert(0, cx));
    confirm(&view, cx);
    assert_eq!(r.read("new.txt"), "only copy\n");
}

#[gpui::test]
fn h1_discard_never_empties_a_renamed_file_added_with_intent(cx: &mut TestAppContext) {
    let r = Repo::new("h1r");
    r.write("old.txt", "one\ntwo\nthree\nfour\n");
    r.save("base");
    std::fs::rename(r.dir.join("old.txt"), r.dir.join("new.txt")).expect("rename");
    r.git(&["add", "-N", "new.txt"]);
    let (view, cx) = mount(cx, &r, Arc::new(ProcessGitSource::default()));
    view.read_with(cx, |v, _| assert_eq!(v.state().change("new.txt").map(|c| c.kind), Some(GitChangeKind::Renamed)));
    view.update(cx, |v, cx| v.request_discard("new.txt", cx));
    cx.run_until_parked();
    confirm(&view, cx);
    assert_eq!(r.read("new.txt"), "one\ntwo\nthree\nfour\n");
}

#[gpui::test]
fn h2_prefix_settings_never_send_a_hunk_to_another_file(cx: &mut TestAppContext) {
    for (i, key) in ["diff.noprefix", "diff.mnemonicPrefix"].into_iter().enumerate() {
        let r = Repo::new(&format!("h2-{i}"));
        for f in ["a.txt", "src/a.txt"] {
            r.write(f, "one\n");
        }
        r.save("base");
        for f in ["a.txt", "src/a.txt"] {
            r.write(f, "two\n");
        }
        r.git(&["config", key, "true"]);
        let (view, cx) = mount(cx, &r, Arc::new(ProcessGitSource::default()));
        pick(&view, cx, "src/a.txt");
        view.update(cx, |v, cx| v.hunk_action(0, GitPatchAction::Discard, cx));
        confirm(&view, cx);
        assert_eq!((r.read("a.txt").as_str(), r.read("src/a.txt").as_str()), ("two\n", "one\n"), "{key}");
    }
}

#[gpui::test]
fn h3_a_file_that_is_not_utf8_is_never_rewritten_through_a_patch(cx: &mut TestAppContext) {
    let r = Repo::new("h3");
    r.write_bytes("a.txt", b"caf\xe9\nsame\n");
    r.save("base");
    r.write_bytes("a.txt", b"cafe\nsame\n");
    let (view, cx) = mount(cx, &r, Arc::new(ProcessGitSource::default()));
    pick(&view, cx, "a.txt");
    view.update(cx, |v, cx| v.hunk_action(0, GitPatchAction::Discard, cx));
    confirm(&view, cx);
    assert_eq!(r.bytes("a.txt"), b"cafe\nsame\n");
    view.update(cx, |v, cx| v.request_revert(0, cx));
    confirm(&view, cx);
    assert_eq!(r.bytes("a.txt"), b"cafe\nsame\n");
    r.save("plain");
    r.write_bytes("a.txt", b"th\xe9\nsame\n");
    view.update(cx, |v, cx| v.refresh(cx));
    cx.run_until_parked();
    view.update(cx, |v, cx| v.hunk_action(0, GitPatchAction::Stage, cx));
    cx.run_until_parked();
    assert_eq!(r.git(&["diff", "--cached", "--name-only"]), "");
}

#[test]
fn h3_the_write_layer_refuses_a_patch_with_lost_bytes() {
    let r = Repo::new("h3w");
    r.write("a.txt", "cafe\n");
    r.save("base");
    r.write_bytes("a.txt", b"caf\xe9\n");
    let git = ProcessGitSource::default();
    let change = GitFileChange::new("a.txt", GitChangeKind::Modified, false);
    let diff = git.diff_side(&r.path(), &change, GitDiffSide::Unstaged).expect("diff");
    let patch = DiffPatch::parse(&diff).patch(0, GitPatchAction::Stage).expect("hunk");
    assert!(git.apply(&r.path(), &patch, GitPatchAction::Stage).is_err());
    assert_eq!(r.git(&["diff", "--cached", "--name-only"]), "");
}

fn blocks(changed: usize) -> String {
    (0..6).map(|i| format!("start\na\nb\nc\n{}\nd\ne\nf\nend\n", if i == changed { "new" } else { "old" })).collect()
}

#[gpui::test]
fn h4_a_hunk_never_slides_to_a_twin_after_the_file_changed(cx: &mut TestAppContext) {
    for (i, revert) in [false, true].into_iter().enumerate() {
        let r = Repo::new(&format!("h4-{i}"));
        r.write("a.txt", &blocks(99));
        r.save("base");
        r.write("a.txt", &blocks(3));
        let (view, cx) = mount(cx, &r, Arc::new(ProcessGitSource::default()));
        pick(&view, cx, "a.txt");
        view.update(cx, |v, cx| if revert { v.request_revert(0, cx) } else { v.hunk_action(0, GitPatchAction::Discard, cx) });
        cx.run_until_parked();
        r.write("a.txt", &blocks(1));
        confirm(&view, cx);
        assert_eq!(r.read("a.txt"), blocks(1));
        view.read_with(cx, |v, _| assert!(v.state().note.is_some() && !v.state().busy));
    }
}

#[test]
fn h5_a_failed_unstage_never_becomes_a_staged_deletion() {
    let r = Repo::new("h5");
    r.write("a.txt", "one\n");
    r.save("base");
    r.write("a.txt", "two\n");
    r.git(&["add", "-A"]);
    r.git(&["config", "submodule.recurse", "notabool"]);
    assert!(ProcessGitSource::default().unstage(&r.path(), &["a.txt".into()]).is_err());
    r.git(&["config", "--unset", "submodule.recurse"]);
    assert_eq!(r.git(&["status", "--porcelain"]), "M  a.txt");
}

#[test]
fn h5_unstage_still_works_before_the_first_commit() {
    let r = Repo::new("h5u");
    r.write("a.txt", "one\n");
    r.git(&["add", "-A"]);
    ProcessGitSource::default().unstage(&r.path(), &["a.txt".into()]).expect("unstage");
    assert_eq!(r.git(&["status", "--porcelain"]), "?? a.txt");
    assert_eq!(r.read("a.txt"), "one\n");
}

#[test]
fn h8_commit_hooks_see_their_own_globs() {
    let r = Repo::new("h8");
    r.hook("pre-commit", "git ls-files '*.txt' > .git/seen.txt");
    r.write("a.txt", "one\n");
    r.git(&["add", "-A"]);
    commit(&ProcessGitSource::default(), &r.path(), "base").expect("commit");
    assert_eq!(r.read(".git/seen.txt").trim(), "a.txt");
}

#[test]
fn m1_a_background_process_left_by_a_hook_does_not_hold_the_commit() {
    let r = Repo::new("m1");
    r.hook("post-commit", "sleep 12 &");
    r.write("a.txt", "one\n");
    r.git(&["add", "-A"]);
    let start = Instant::now();
    commit(&ProcessGitSource::default(), &r.path(), "base").expect("commit");
    assert!(start.elapsed() < Duration::from_secs(9), "{:?}", start.elapsed());
}

#[gpui::test]
fn m2_stage_all_takes_a_renamed_then_edited_file(cx: &mut TestAppContext) {
    let r = Repo::new("m2");
    r.write("old.txt", "one\ntwo\nthree\nfour\n");
    r.write("b.txt", "b\n");
    r.save("base");
    r.git(&["mv", "old.txt", "new.txt"]);
    r.write("new.txt", "one\ntwo\nthree\nfour\nfive\n");
    r.write("b.txt", "bb\n");
    let (view, cx) = mount(cx, &r, Arc::new(ProcessGitSource::default()));
    view.update(cx, |v, cx| v.stage_all(true, cx));
    cx.run_until_parked();
    view.read_with(cx, |v, _| assert_eq!(v.state().note, None));
    assert_eq!(r.git(&["diff", "--name-only"]), "");
    r.write("new.txt", "one\ntwo\nthree\nfour\nsix\n");
    view.update(cx, |v, cx| v.refresh(cx));
    cx.run_until_parked();
    view.update(cx, |v, cx| v.toggle_stage("new.txt", cx));
    cx.run_until_parked();
    assert_eq!(r.git(&["diff", "--name-only"]), "");
}

#[test]
fn m6_many_paths_fit_in_one_stage_and_unstage() {
    let r = Repo::new("m6");
    r.write("base", "x\n");
    r.save("base");
    let names: Vec<String> = (0..900).map(|i| format!("file-with-a-long-name-{i:04}-{}.txt", "x".repeat(30))).collect();
    for n in &names {
        r.write(n, "x\n");
    }
    let git = ProcessGitSource::default();
    git.stage(&r.path(), &names).expect("stage");
    assert_eq!(r.git(&["diff", "--cached", "--name-only"]).lines().count(), 900);
    git.unstage(&r.path(), &names).expect("unstage");
    assert_eq!(r.git(&["diff", "--cached", "--name-only"]), "");
}

#[test]
fn l7_a_new_repo_inside_the_folder_is_seen() {
    let r = Repo::new("l7");
    r.write("sub/a.txt", "one\n");
    let git = ProcessGitSource::default();
    let sub = r.dir.join("sub").to_string_lossy().into_owned();
    assert!(!git.top_level(&sub).expect("outer").ends_with("/sub"));
    r.git(&["init", "-q", "sub"]);
    assert!(git.top_level(&sub).expect("inner").ends_with("/sub"));
}

#[test]
fn h4_discarding_a_staged_rename_keeps_a_file_recreated_at_the_old_name() {
    let r = Repo::new("h4");
    r.write("old.txt", "one\ntwo\nthree\nfour\n");
    r.save("base");
    r.git(&["mv", "old.txt", "new.txt"]);
    r.write("old.txt", "recreated\n");
    let git = ProcessGitSource::default();
    let repo = r.path();
    let change = git.status(&repo).expect("status").into_iter().find(|c| c.path == "new.txt").expect("renamed");
    assert_eq!((change.kind, change.old_path.as_deref()), (GitChangeKind::Renamed, Some("old.txt")));
    let seen = git.file_guard(&repo, &change).expect("guard");
    git.discard_staged(&repo, &change, seen).expect("discard");
    assert_eq!(r.read("old.txt"), "recreated\n");
    assert!(!r.dir.join("new.txt").exists());
    assert_eq!(r.git(&["show", "HEAD:old.txt"]).trim_end(), "one\ntwo\nthree\nfour");
    assert!(r.git(&["diff", "--cached", "--name-only"]).trim().is_empty());
}

#[test]
fn h4_discarding_a_staged_rename_still_restores_the_old_name_when_it_is_gone() {
    let r = Repo::new("h4b");
    r.write("old.txt", "one\ntwo\nthree\nfour\n");
    r.save("base");
    r.git(&["mv", "old.txt", "new.txt"]);
    let git = ProcessGitSource::default();
    let repo = r.path();
    let change = git.status(&repo).expect("status").into_iter().find(|c| c.path == "new.txt").expect("renamed");
    let seen = git.file_guard(&repo, &change).expect("guard");
    git.discard_staged(&repo, &change, seen).expect("discard");
    assert_eq!(r.read("old.txt"), "one\ntwo\nthree\nfour\n");
    assert!(!r.dir.join("new.txt").exists());
    assert!(r.git(&["status", "--porcelain"]).trim().is_empty());
}
