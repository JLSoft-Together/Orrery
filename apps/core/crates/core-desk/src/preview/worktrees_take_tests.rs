use super::*;
use std::fs;
use std::path::PathBuf;
use std::process::Command;

fn sh(dir: &Path, args: &[&str]) {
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

fn repo(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("orrery-take-{tag}-{}-{}", std::process::id(), crate::util::now_ms() as u64));
    fs::create_dir_all(&dir).unwrap();
    sh(&dir, &["init", "-q", "-b", "main"]);
    sh(&dir, &["config", "core.autocrlf", "false"]);
    fs::write(dir.join("f.txt"), "main\n").unwrap();
    sh(&dir, &["add", "-A"]);
    sh(&dir, &["commit", "-q", "-m", "base"]);
    sh(&dir, &["switch", "-q", "-c", "feature"]);
    fs::write(dir.join("f.txt"), "feature\n").unwrap();
    fs::write(dir.join("new.log"), "feature log\n").unwrap();
    sh(&dir, &["add", "-A"]);
    sh(&dir, &["commit", "-q", "-m", "feature"]);
    sh(&dir, &["switch", "-q", "main"]);
    dir
}

fn take(dir: &Path, rel: &str, during: &dyn Fn()) -> Value {
    take_file(&dir.to_string_lossy(), &json!("feature"), &json!(rel), &|_, _, _| {
        during();
        true
    })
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
