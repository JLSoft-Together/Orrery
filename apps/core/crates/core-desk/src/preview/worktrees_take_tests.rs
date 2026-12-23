use super::*;
use std::fs;
use std::path::PathBuf;
use std::process::Command;

pub(crate) fn sh(dir: &Path, args: &[&str]) {
    let out = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(args)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_AUTHOR_NAME", "t")
        .env("GIT_AUTHOR_EMAIL", "t@t")
        .env("GIT_COMMITTER_NAME", "t")
        .env("GIT_COMMITTER_EMAIL", "t@t")
        .output()
        .unwrap();
    assert!(out.status.success(), "{args:?}: {}", String::from_utf8_lossy(&out.stderr));
}

pub(crate) fn repo(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("orrery-take-{tag}-{}-{}", std::process::id(), crate::util::now_ms() as u64));
    fs::create_dir_all(&dir).unwrap();
    sh(&dir, &["init", "-q", "-b", "main"]);
    sh(&dir, &["config", "core.autocrlf", "false"]);
    fs::write(dir.join("f.txt"), "main\n").unwrap();
    fs::write(dir.join("old.txt"), "only on main\n").unwrap();
    fs::write(dir.join("crlf.txt"), "one\r\ntwo\r\n").unwrap();
    sh(&dir, &["add", "-A"]);
    sh(&dir, &["commit", "-q", "-m", "base"]);
    sh(&dir, &["switch", "-q", "-c", "feature"]);
    fs::write(dir.join("f.txt"), "feature\n").unwrap();
    fs::write(dir.join("new.log"), "feature log\n").unwrap();
    fs::create_dir_all(dir.join("deep").join("er")).unwrap();
    fs::write(dir.join("deep").join("er").join("n.txt"), "nested\n").unwrap();
    fs::write(dir.join("crlf.txt"), "one\r\nTWO\r\n").unwrap();
    fs::remove_file(dir.join("old.txt")).unwrap();
    sh(&dir, &["add", "-A"]);
    sh(&dir, &["commit", "-q", "-m", "feature"]);
    sh(&dir, &["switch", "-q", "main"]);
    dir
}

pub(crate) fn take_full(dir: &Path, rel: &str, delete: bool, during: &dyn Fn()) -> (Value, Option<Taken>) {
    super::take(&dir.to_string_lossy(), &json!("feature"), &json!(rel), delete, &|_, _, _, _| {
        during();
        true
    })
}

fn take(dir: &Path, rel: &str, during: &dyn Fn()) -> Value {
    take_full(dir, rel, false, during).0
}

fn read(dir: &Path, rel: &str) -> String {
    fs::read_to_string(dir.join(rel)).unwrap()
}

#[test]
fn a_clean_target_file_is_replaced() {
    let dir = repo("clean");
    assert_eq!(take(&dir, "f.txt", &|| ()), json!({"ok": true}));
    assert_eq!(read(&dir, "f.txt"), "feature\n");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn an_edit_made_while_the_question_is_open_is_kept() {
    let dir = repo("edit");
    let res = take(&dir, "f.txt", &|| fs::write(dir.join("f.txt"), "typing\n").unwrap());
    assert_eq!(res["error"], "dirty");
    assert_eq!(read(&dir, "f.txt"), "typing\n");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn a_commit_made_while_the_question_is_open_is_kept() {
    let dir = repo("commit");
    let res = take(&dir, "f.txt", &|| {
        fs::write(dir.join("f.txt"), "agent\n").unwrap();
        sh(&dir, &["commit", "-q", "-am", "agent"]);
    });
    assert_eq!(res["error"], "stale");
    assert_eq!(read(&dir, "f.txt"), "agent\n");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn a_branch_switch_while_the_question_is_open_is_refused() {
    let dir = repo("switch");
    let res = take(&dir, "f.txt", &|| sh(&dir, &["switch", "-q", "-c", "other"]));
    assert_eq!(res["error"], "stale");
    assert_eq!(read(&dir, "f.txt"), "main\n");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn an_ignored_file_in_the_target_is_never_overwritten() {
    let dir = repo("ignored");
    fs::write(dir.join(".git").join("info").join("exclude"), "*.log\n").unwrap();
    fs::write(dir.join("new.log"), "mine\n").unwrap();
    let res = take(&dir, "new.log", &|| panic!("must not ask"));
    assert_eq!(res["error"], "dirty");
    assert_eq!(read(&dir, "new.log"), "mine\n");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn a_skip_worktree_file_is_refused_before_asking_and_kept() {
    let dir = repo("skipwt");
    sh(&dir, &["update-index", "--skip-worktree", "f.txt"]);
    fs::write(dir.join("f.txt"), "hidden local edit\n").unwrap();
    let res = take(&dir, "f.txt", &|| panic!("must not ask"));
    assert_eq!(res, json!({"ok": false, "error": "skip-worktree"}));
    assert_eq!(read(&dir, "f.txt"), "hidden local edit\n");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn an_assume_unchanged_file_is_refused_before_asking_and_kept() {
    let dir = repo("assume");
    sh(&dir, &["update-index", "--assume-unchanged", "f.txt"]);
    fs::write(dir.join("f.txt"), "hidden local edit\n").unwrap();
    let res = take(&dir, "f.txt", &|| panic!("must not ask"));
    assert_eq!(res, json!({"ok": false, "error": "assume-unchanged"}));
    assert_eq!(read(&dir, "f.txt"), "hidden local edit\n");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn a_flag_set_while_the_question_is_open_is_refused() {
    let dir = repo("flaglate");
    let res = take(&dir, "f.txt", &|| sh(&dir, &["update-index", "--skip-worktree", "f.txt"]));
    assert_eq!(res["error"], "skip-worktree");
    assert_eq!(read(&dir, "f.txt"), "main\n");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn a_deletion_is_only_taken_when_asked() {
    let dir = repo("delete");
    assert_eq!(take(&dir, "old.txt", &|| panic!("must not ask"))["error"], "missing");
    assert!(dir.join("old.txt").exists());
    let (res, undo) = take_full(&dir, "old.txt", true, &|| ());
    assert_eq!(res, json!({"ok": true}));
    assert!(!dir.join("old.txt").exists());
    assert!(undo.is_some());
    let _ = fs::remove_dir_all(&dir);
}

fn flagged_nested(tag: &str, flag: &str) -> PathBuf {
    let dir = repo(tag);
    sh(&dir, &["switch", "-q", "feature"]);
    fs::create_dir_all(dir.join("a")).unwrap();
    fs::write(dir.join("a").join("b.txt"), "feature b\n").unwrap();
    sh(&dir, &["add", "-A"]);
    sh(&dir, &["commit", "-q", "-m", "b"]);
    sh(&dir, &["switch", "-q", "main"]);
    fs::create_dir_all(dir.join("a")).unwrap();
    fs::write(dir.join("a").join("b.txt"), "main b\n").unwrap();
    sh(&dir, &["add", "-A"]);
    sh(&dir, &["commit", "-q", "-m", "b main"]);
    sh(&dir, &["update-index", flag, "a/b.txt", "f.txt"]);
    fs::write(dir.join("a").join("b.txt"), "hidden b\n").unwrap();
    fs::write(dir.join("f.txt"), "hidden f\n").unwrap();
    dir
}

#[test]
fn paths_git_would_normalise_are_refused_so_a_flagged_file_cannot_slip_through() {
    for flag in ["--skip-worktree", "--assume-unchanged"] {
        let dir = flagged_nested("plainpath", flag);
        for rel in ["a//b.txt", "./f.txt", "a/./b.txt", "a/b.txt/", "a\\\\b.txt", ".\\f.txt"] {
            let (res, undo) = take_full(&dir, rel, false, &|| panic!("must not ask"));
            assert_eq!(res, json!({"ok": false, "error": "unknown"}), "{rel}");
            assert!(undo.is_none());
        }
        let (res, _) = take_full(&dir, "a/b.txt", false, &|| panic!("must not ask"));
        assert_eq!(res["ok"], false);
        assert_eq!(read(&dir, "a/b.txt"), "hidden b\n");
        assert_eq!(read(&dir, "f.txt"), "hidden f\n");
        let _ = fs::remove_dir_all(&dir);
    }
}

#[test]
fn a_change_between_the_last_check_and_the_checkout_is_noticed() {
    let dir = repo("seen");
    let root = dir.to_string_lossy().to_string();
    let abs = dir.join("f.txt").to_string_lossy().to_string();
    let seen = Seen::of(&root, "f.txt", &abs);
    assert!(seen.holds(&root, "f.txt", &abs));
    fs::write(dir.join("f.txt"), "typed in between\n").unwrap();
    assert!(!seen.holds(&root, "f.txt", &abs));
    fs::write(dir.join("f.txt"), "main\n").unwrap();
    assert!(seen.holds(&root, "f.txt", &abs));
    sh(&dir, &["rm", "-q", "--cached", "f.txt"]);
    assert!(!seen.holds(&root, "f.txt", &abs));
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn a_file_over_the_undo_limit_is_still_taken_but_has_no_undo() {
    let dir = repo("big");
    fs::write(dir.join("f.txt"), vec![b'x'; (MAX_UNDO_BYTES + 1) as usize]).unwrap();
    sh(&dir, &["add", "f.txt"]);
    sh(&dir, &["commit", "-q", "-m", "big"]);
    let (res, undo) = take_full(&dir, "f.txt", false, &|| ());
    assert_eq!(res, json!({"ok": true}));
    assert!(undo.is_none());
    assert_eq!(read(&dir, "f.txt"), "feature\n");
    let _ = fs::remove_dir_all(&dir);
}
