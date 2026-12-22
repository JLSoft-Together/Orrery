use super::super::worktrees::take_file;
use super::*;
use std::fs;
use std::path::PathBuf;
use std::process::Command;

struct Lab {
    dir: PathBuf,
    log: TakeLog,
}

impl Drop for Lab {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.dir);
    }
}

impl Lab {
    fn new(tag: &str) -> Lab {
        let dir = std::env::temp_dir().join(format!("orrery-untake-{tag}-{}-{}", std::process::id(), crate::util::now_ms() as u64));
        fs::create_dir_all(dir.join("sub")).unwrap();
        let lab = Lab { dir, log: TakeLog::default() };
        lab.sh(&["init", "-q", "-b", "main"]);
        lab.write("f.txt", "main\n");
        lab.write("sub/keep.txt", "keep\n");
        lab.write("dropped.txt", "dropped\n");
        lab.commit("base");
        lab.sh(&["switch", "-q", "-c", "feature"]);
        lab.write("f.txt", "feature\n");
        lab.write("dropped.txt", "feature kept it\n");
        lab.write("deep.txt", "new\n");
        lab.commit("feature");
        lab.sh(&["switch", "-q", "main"]);
        lab.sh(&["rm", "-q", "dropped.txt"]);
        lab.commit("drop");
        lab
    }

    fn sh(&self, args: &[&str]) -> String {
        let out = Command::new("git")
            .arg("-C")
            .arg(&self.dir)
            .args(["-c", "user.name=t", "-c", "user.email=t@t", "-c", "commit.gpgsign=false"])
            .args(args)
            .output()
            .unwrap();
        assert!(out.status.success(), "{args:?}: {}", String::from_utf8_lossy(&out.stderr));
        String::from_utf8_lossy(&out.stdout).to_string()
    }

    fn commit(&self, m: &str) {
        self.sh(&["add", "-A"]);
        self.sh(&["commit", "-q", "-m", m]);
    }

    fn root(&self) -> String {
        self.dir.to_string_lossy().to_string()
    }

    fn write(&self, rel: &str, text: &str) {
        fs::write(self.dir.join(rel), text).unwrap();
    }

    fn read(&self, rel: &str) -> String {
        fs::read_to_string(self.dir.join(rel)).unwrap()
    }

    fn take(&self, rel: &str) -> Value {
        take_file(&self.log, &self.root(), &json!("feature"), &json!(rel), &|_, _, _| true)
    }

    fn undo(&self, rel: &str) -> Value {
        self.log.undo(&self.root(), &json!(rel), &|_| true)
    }

    fn status(&self) -> String {
        self.sh(&["status", "--porcelain"])
    }
}

#[test]
fn an_overwritten_file_gets_its_old_text_back_once() {
    let lab = Lab::new("edit");
    assert_eq!(lab.take("f.txt"), json!({"ok": true}));
    assert_eq!(lab.read("f.txt"), "feature\n");
    assert_eq!(lab.undo("f.txt"), json!({"ok": true}));
    assert_eq!(lab.read("f.txt"), "main\n");
    assert_eq!(lab.status(), "");
    assert_eq!(lab.undo("f.txt")["error"], "unknown");
}

#[test]
fn a_file_the_target_did_not_have_is_gone_again() {
    let lab = Lab::new("new");
    for rel in ["deep.txt", "dropped.txt"] {
        assert_eq!(lab.take(rel), json!({"ok": true}));
        assert!(lab.dir.join(rel).exists());
        assert_eq!(lab.undo(rel), json!({"ok": true}));
        assert!(!lab.dir.join(rel).exists());
    }
    assert_eq!(lab.status(), "");
}

#[test]
fn bytes_on_disk_come_back_even_when_git_would_write_other_line_ends() {
    let lab = Lab::new("eol");
    lab.write(".gitattributes", "f.txt text eol=crlf\n");
    lab.commit("attributes");
    lab.write("f.txt", "main\n");
    assert_eq!(lab.status(), "");
    assert_eq!(lab.take("f.txt"), json!({"ok": true}));
    assert_eq!(lab.read("f.txt"), "feature\r\n");
    assert_eq!(lab.undo("f.txt"), json!({"ok": true}));
    assert_eq!(lab.read("f.txt"), "main\n");
    assert_eq!(lab.status(), "");
}

#[test]
fn work_done_after_the_take_is_never_lost() {
    let lab = Lab::new("later");
    lab.take("f.txt");
    lab.write("f.txt", "feature\nmine\n");
    assert_eq!(lab.undo("f.txt")["error"], "changed");
    assert_eq!(lab.read("f.txt"), "feature\nmine\n");
    lab.write("f.txt", "feature\n");
    let res = lab.log.undo(&lab.root(), &json!("f.txt"), &|_| {
        lab.write("f.txt", "typed while asked\n");
        true
    });
    assert_eq!(res["error"], "changed");
    assert_eq!(lab.read("f.txt"), "typed while asked\n");
    lab.write("f.txt", "feature\n");
    fs::remove_file(lab.dir.join("f.txt")).unwrap();
    assert_eq!(lab.undo("f.txt")["error"], "changed");
    assert!(!lab.dir.join("f.txt").exists());
}

#[test]
fn a_committed_take_or_another_branch_is_left_alone() {
    let lab = Lab::new("commit");
    lab.take("f.txt");
    lab.sh(&["switch", "-q", "-c", "side"]);
    assert_eq!(lab.undo("f.txt")["error"], "changed");
    lab.sh(&["switch", "-q", "main"]);
    lab.commit("took it");
    assert_eq!(lab.undo("f.txt")["error"], "changed");
    assert_eq!(lab.read("f.txt"), "feature\n");
}

#[test]
fn a_no_keeps_the_file_and_the_undo() {
    let lab = Lab::new("no");
    lab.take("f.txt");
    assert_eq!(lab.log.undo(&lab.root(), &json!("f.txt"), &|_| false)["error"], "cancelled");
    assert_eq!(lab.read("f.txt"), "feature\n");
    assert_eq!(lab.undo("f.txt"), json!({"ok": true}));
}

#[test]
fn files_git_was_told_not_to_look_at_are_reported_and_not_written() {
    for (tag, on, off) in [("skip", "--skip-worktree", "--no-skip-worktree"), ("assume", "--assume-unchanged", "--no-assume-unchanged")] {
        let lab = Lab::new(tag);
        lab.sh(&["update-index", on, "f.txt"]);
        lab.write("f.txt", "local only\n");
        assert_eq!(lab.status(), "");
        let res = take_file(&lab.log, &lab.root(), &json!("feature"), &json!("f.txt"), &|_, _, _| panic!("must not ask"));
        assert_eq!(res["error"], "flagged");
        assert_eq!(lab.read("f.txt"), "local only\n");
        lab.sh(&["update-index", off, "f.txt"]);
        lab.write("f.txt", "main\n");
        assert_eq!(lab.take("f.txt"), json!({"ok": true}));
        lab.sh(&["update-index", on, "f.txt"]);
        assert_eq!(lab.undo("f.txt")["error"], "changed");
    }
}

#[test]
fn unknown_and_outside_paths_are_refused() {
    let lab = Lab::new("bad");
    assert_eq!(lab.undo("f.txt")["error"], "unknown");
    assert_eq!(lab.undo("../f.txt")["error"], "denied");
}
