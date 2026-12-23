use super::super::wt_take::tests::{repo, sh, take_full};
use super::*;
use std::fs;
use std::process::Command;

fn out(dir: &Path, args: &[&str]) -> String {
    let o = Command::new("git").arg("-C").arg(dir).args(args).env("GIT_CONFIG_GLOBAL", "/dev/null").output().unwrap();
    String::from_utf8_lossy(&o.stdout).to_string()
}

fn status(dir: &Path) -> String {
    out(dir, &["status", "--porcelain", "--untracked-files=all"])
}

fn stage(dir: &Path, rel: &str) -> String {
    out(dir, &["ls-files", "-s", "--", rel])
}

fn taken(store: &TakeUndo, dir: &Path, rel: &str, delete: bool) -> String {
    let (res, t) = take_full(dir, rel, delete, &|| ());
    assert_eq!(res, json!({"ok": true}));
    store.remember(t.expect("undo record")).expect("token")
}

fn undo(store: &TakeUndo, dir: &Path, token: &str) -> Value {
    store.undo(&dir.to_string_lossy(), &json!(token), &|p| fs::remove_file(p).map_err(|e| e.to_string()))
}

#[test]
fn undo_of_a_modified_file_brings_back_the_bytes_and_the_clean_index() {
    let dir = repo("undomod");
    let staged = stage(&dir, "f.txt");
    let store = TakeUndo::default();
    let token = taken(&store, &dir, "f.txt", false);
    assert_eq!(fs::read(dir.join("f.txt")).unwrap(), b"feature\n");
    assert!(status(&dir).contains("M  f.txt"), "{}", status(&dir));
    assert_eq!(undo(&store, &dir, &token), json!({"ok": true}));
    assert_eq!(fs::read(dir.join("f.txt")).unwrap(), b"main\n");
    assert_eq!(stage(&dir, "f.txt"), staged);
    assert_eq!(status(&dir), "");
    assert!(store.is_empty());
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn undo_keeps_crlf_line_endings_byte_for_byte() {
    let dir = repo("undocrlf");
    let store = TakeUndo::default();
    let token = taken(&store, &dir, "crlf.txt", false);
    assert_eq!(fs::read(dir.join("crlf.txt")).unwrap(), b"one\r\nTWO\r\n");
    assert_eq!(undo(&store, &dir, &token), json!({"ok": true}));
    assert_eq!(fs::read(dir.join("crlf.txt")).unwrap(), b"one\r\ntwo\r\n");
    assert_eq!(status(&dir), "");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn undo_of_a_new_file_removes_only_that_file_and_the_folders_take_made() {
    let dir = repo("undonew");
    fs::create_dir_all(dir.join("keep")).unwrap();
    let store = TakeUndo::default();
    let token = taken(&store, &dir, "deep/er/n.txt", false);
    assert_eq!(fs::read(dir.join("deep/er/n.txt")).unwrap(), b"nested\n");
    assert_eq!(undo(&store, &dir, &token), json!({"ok": true}));
    assert!(!dir.join("deep").exists());
    assert!(dir.join("keep").is_dir());
    assert_eq!(stage(&dir, "deep/er/n.txt"), "");
    assert_eq!(status(&dir), "");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn undo_of_a_taken_deletion_brings_the_file_back() {
    let dir = repo("undodel");
    let staged = stage(&dir, "old.txt");
    let store = TakeUndo::default();
    let token = taken(&store, &dir, "old.txt", true);
    assert!(!dir.join("old.txt").exists());
    assert!(status(&dir).contains("D  old.txt"), "{}", status(&dir));
    assert_eq!(undo(&store, &dir, &token), json!({"ok": true}));
    assert_eq!(fs::read(dir.join("old.txt")).unwrap(), b"only on main\n");
    assert_eq!(stage(&dir, "old.txt"), staged);
    assert_eq!(status(&dir), "");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn undo_is_refused_when_the_file_was_edited_after_the_take() {
    let dir = repo("undoedit");
    let store = TakeUndo::default();
    let token = taken(&store, &dir, "f.txt", false);
    fs::write(dir.join("f.txt"), "feature\nmy edit\n").unwrap();
    assert_eq!(undo(&store, &dir, &token), json!({"ok": false, "error": "changed"}));
    assert_eq!(fs::read(dir.join("f.txt")).unwrap(), b"feature\nmy edit\n");
    assert!(status(&dir).contains("MM f.txt"), "{}", status(&dir));
    assert_eq!(store.len(), 1);
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn undo_is_refused_when_a_deleted_file_was_made_again_or_a_new_one_restaged() {
    let dir = repo("undoagain");
    let store = TakeUndo::default();
    let gone = taken(&store, &dir, "old.txt", true);
    fs::write(dir.join("old.txt"), "written again\n").unwrap();
    assert_eq!(undo(&store, &dir, &gone)["error"], "changed");
    assert_eq!(fs::read(dir.join("old.txt")).unwrap(), b"written again\n");
    let fresh = taken(&store, &dir, "deep/er/n.txt", false);
    fs::write(dir.join("deep/er/n.txt"), "nested\nmore\n").unwrap();
    sh(&dir, &["add", "deep/er/n.txt"]);
    fs::write(dir.join("deep/er/n.txt"), "nested\n").unwrap();
    assert_eq!(undo(&store, &dir, &fresh)["error"], "changed");
    assert!(dir.join("deep/er/n.txt").exists());
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn undo_is_refused_after_a_commit_and_writes_nothing() {
    let dir = repo("undocommit");
    let store = TakeUndo::default();
    let token = taken(&store, &dir, "f.txt", false);
    sh(&dir, &["commit", "-q", "-m", "took it"]);
    assert_eq!(undo(&store, &dir, &token)["error"], "stale");
    assert_eq!(fs::read(dir.join("f.txt")).unwrap(), b"feature\n");
    assert_eq!(status(&dir), "");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn tokens_are_single_use_per_repo_and_only_the_last_take_of_a_path_is_kept() {
    let dir = repo("undotoken");
    let store = TakeUndo::default();
    let first = taken(&store, &dir, "f.txt", false);
    assert_eq!(store.undo("/elsewhere", &json!(first), &|_| Ok(()))["error"], "expired");
    assert_eq!(store.undo(&dir.to_string_lossy(), &json!(5), &|_| Ok(()))["error"], "denied");
    assert_eq!(undo(&store, &dir, &first), json!({"ok": true}));
    assert_eq!(undo(&store, &dir, &first)["error"], "expired");
    let older = taken(&store, &dir, "f.txt", false);
    sh(&dir, &["reset", "-q", "--hard"]);
    let newer = taken(&store, &dir, "f.txt", false);
    assert_ne!(older, newer);
    assert!(newer.len() >= 32 && newer.bytes().all(|b| b.is_ascii_hexdigit()), "{newer}");
    assert_eq!(store.len(), 1);
    assert_eq!(undo(&store, &dir, &older)["error"], "expired");
    assert_eq!(undo(&store, &dir, &newer), json!({"ok": true}));
    assert_eq!(fs::read(dir.join("f.txt")).unwrap(), b"main\n");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn a_held_index_lock_fails_the_undo_cleanly_and_a_retry_after_the_lock_goes_works() {
    let dir = repo("undolock");
    let staged = stage(&dir, "f.txt");
    let store = TakeUndo::default();
    let token = taken(&store, &dir, "f.txt", false);
    let lock = dir.join(".git").join("index.lock");
    fs::write(&lock, "").unwrap();
    assert_eq!(undo(&store, &dir, &token)["error"], "failed");
    assert_eq!(fs::read(dir.join("f.txt")).unwrap(), b"main\n");
    assert_eq!(store.len(), 1);
    fs::remove_file(&lock).unwrap();
    assert_eq!(undo(&store, &dir, &token), json!({"ok": true}));
    assert_eq!(fs::read(dir.join("f.txt")).unwrap(), b"main\n");
    assert_eq!(stage(&dir, "f.txt"), staged);
    assert_eq!(status(&dir), "");
    assert!(store.is_empty());
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn a_held_index_lock_during_the_undo_of_a_new_file_is_recoverable_too() {
    let dir = repo("undolocknew");
    let store = TakeUndo::default();
    let token = taken(&store, &dir, "deep/er/n.txt", false);
    let lock = dir.join(".git").join("index.lock");
    fs::write(&lock, "").unwrap();
    assert_eq!(undo(&store, &dir, &token)["error"], "failed");
    assert!(!dir.join("deep/er/n.txt").exists());
    fs::remove_file(&lock).unwrap();
    assert_eq!(undo(&store, &dir, &token), json!({"ok": true}));
    assert_eq!(stage(&dir, "deep/er/n.txt"), "");
    assert_eq!(status(&dir), "");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn a_file_edited_after_a_failed_index_step_is_still_refused() {
    let dir = repo("undolockedit");
    let store = TakeUndo::default();
    let token = taken(&store, &dir, "f.txt", false);
    let lock = dir.join(".git").join("index.lock");
    fs::write(&lock, "").unwrap();
    assert_eq!(undo(&store, &dir, &token)["error"], "failed");
    fs::remove_file(&lock).unwrap();
    fs::write(dir.join("f.txt"), "someone else\n").unwrap();
    assert_eq!(undo(&store, &dir, &token)["error"], "changed");
    assert_eq!(fs::read(dir.join("f.txt")).unwrap(), b"someone else\n");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn a_flag_set_after_the_take_refuses_the_undo_and_keeps_the_flag() {
    let dir = repo("undoflag");
    let store = TakeUndo::default();
    let token = taken(&store, &dir, "f.txt", false);
    sh(&dir, &["update-index", "--skip-worktree", "f.txt"]);
    assert_eq!(undo(&store, &dir, &token), json!({"ok": false, "error": "skip-worktree"}));
    assert_eq!(fs::read(dir.join("f.txt")).unwrap(), b"feature\n");
    assert!(out(&dir, &["ls-files", "-v", "--", "f.txt"]).starts_with('S'));
    assert_eq!(store.len(), 1);
    sh(&dir, &["update-index", "--no-skip-worktree", "f.txt"]);
    sh(&dir, &["update-index", "--assume-unchanged", "f.txt"]);
    assert_eq!(undo(&store, &dir, &token)["error"], "assume-unchanged");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn a_refused_undo_keeps_the_record_and_a_later_retry_works() {
    let dir = repo("undounlocked");
    let store = TakeUndo::default();
    let token = taken(&store, &dir, "f.txt", false);
    fs::write(dir.join("f.txt"), "edit\n").unwrap();
    assert_eq!(undo(&store, &dir, &token)["error"], "changed");
    assert_eq!(store.len(), 1);
    fs::write(dir.join("f.txt"), "feature\n").unwrap();
    assert_eq!(undo(&store, &dir, &token), json!({"ok": true}));
    let _ = fs::remove_dir_all(&dir);
}
