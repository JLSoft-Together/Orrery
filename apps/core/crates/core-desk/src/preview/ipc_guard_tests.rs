use super::*;
use crate::DeskIo;
use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};

static NEXT: AtomicUsize = AtomicUsize::new(0);
const GH: &str = concat!("gh", "p_A1b2C3d4E5f6G7h8I9j0K1l2M3n4O5p6");
const MAIN: &str = "refs/heads/main";

struct Io;

impl DeskIo for Io {
    fn emit(&self, _: &str, _: Value) {}
    fn host(&self, _: u64, method: &str, p: Value) -> Result<Value, DeskError> {
        Ok(match method {
            "preview.repoOf" => p["root"].clone(),
            "preview.caps" => json!({"github": false}),
            "preview.confirm" => json!(true),
            _ => Value::Null,
        })
    }
}

struct Rig {
    base: PathBuf,
    desk: Desk,
}

impl Drop for Rig {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.base);
    }
}

fn sh(dir: &Path, args: &[&str]) -> String {
    let out = Command::new("git").arg("-C").arg(dir).args(args).output().unwrap();
    assert!(out.status.success(), "{args:?}: {}", String::from_utf8_lossy(&out.stderr));
    String::from_utf8_lossy(&out.stdout).trim().to_owned()
}

impl Rig {
    fn new() -> Rig {
        let base = std::env::temp_dir().join(format!("orrery-guard-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::SeqCst)));
        for (dir, args) in [("work", vec!["init", "-q", "-b", "main"]), ("bare.git", vec!["init", "-q", "--bare", "-b", "main"])] {
            std::fs::create_dir_all(base.join(dir)).unwrap();
            sh(&base.join(dir), &args);
        }
        let mut desk = Desk::new();
        super::super::ipc_git::register(&mut desk);
        desk.on("test", "desk:gh-ci-push", |_, _| Ok(json!(true)));
        let rig = Rig { base, desk };
        for (k, v) in [("user.name", "t"), ("user.email", "t@t"), ("core.autocrlf", "false"), ("commit.gpgsign", "false")] {
            sh(&rig.work(), &["config", k, v]);
        }
        let bare = rig.base.join("bare.git").to_string_lossy().into_owned();
        sh(&rig.work(), &["remote", "add", "origin", &bare]);
        rig.commit("a.txt", "one\n");
        rig
    }

    fn work(&self) -> PathBuf {
        self.base.join("work")
    }

    fn stage(&self, name: &str, body: &str) {
        std::fs::write(self.work().join(name), body).unwrap();
        sh(&self.work(), &["add", "-A"]);
    }

    fn commit(&self, name: &str, body: &str) {
        self.stage(name, body);
        sh(&self.work(), &["commit", "-q", "-m", name]);
    }

    fn head(&self) -> String {
        sh(&self.work(), &["rev-parse", "HEAD"])
    }

    fn call(&self, channel: &str, more: Value) -> Value {
        let mut req = json!({"root": self.work().to_string_lossy(), "ref": MAIN, "remote": "origin", "branch": "main", "scan": true});
        req.as_object_mut().unwrap().extend(more.as_object().unwrap().clone());
        self.desk.dispatch_with(&Ctx::new(&Io, 1), channel, json!([req])).unwrap()
    }

    fn push_check(&self) -> Value {
        self.call(PUSH_CHECK, json!({"head": self.head()}))
    }

    fn bare(&self) -> String {
        sh(&self.base.join("bare.git"), &["for-each-ref", "--format=%(objectname)"])
    }
}

#[test]
fn files_staged_while_the_scan_runs_make_it_scan_again() {
    let rig = Rig::new();
    let root = rig.work().to_string_lossy().into_owned();
    rig.stage("b.txt", "b\n");
    let mut runs = 0;
    let out = check_staged(&root, || {
        runs += 1;
        if runs == 1 {
            rig.stage("late.ts", "late\n");
            return None;
        }
        Some(json!({"ok": false, "error": "secrets"}))
    });
    assert_eq!((runs, out["error"].as_str(), out["tree"].as_str().map(str::to_owned)), (2, Some("secrets"), commit::staged_print(&root)));
    let mut n = 0;
    let out = check_staged(&root, || {
        n += 1;
        rig.stage("busy.txt", &n.to_string());
        None
    });
    assert_eq!((n, out), (TRIES, stale()));
}

#[test]
fn a_commit_runs_only_for_the_staged_files_and_head_that_were_checked() {
    let rig = Rig::new();
    rig.stage("b.txt", "b\n");
    let tree = rig.call(COMMIT_CHECK, json!({}))["tree"].clone();
    let before = rig.head();
    rig.stage("late.txt", "late\n");
    assert_eq!(rig.call(COMMIT_PINNED, json!({"message": "m", "tree": tree})), stale());
    assert_eq!(rig.call(COMMIT_PINNED, json!({"message": "m"})), stale());
    assert_eq!(rig.head(), before);
    let tree = rig.call(COMMIT_CHECK, json!({}))["tree"].clone();
    let done = rig.call(COMMIT_PINNED, json!({"message": "m", "tree": tree}));
    assert_eq!((done["ok"].clone(), done["hash"].clone()), (json!(true), json!(rig.head())));
    assert_eq!(done["next"], rig.call(COMMIT_CHECK, json!({}))["tree"]);

    let amend = rig.call(COMMIT_CHECK, json!({}))["tree"].clone();
    sh(&rig.work(), &["commit", "-q", "--allow-empty", "-m", "other"]);
    let other = rig.head();
    assert_eq!(rig.call(COMMIT_PINNED, json!({"message": "x", "amend": true, "tree": amend})), stale());
    assert_eq!(rig.head(), other);
}

#[test]
fn a_push_runs_only_for_the_hash_and_the_remote_url_that_were_checked() {
    let rig = Rig::new();
    let (head, target) = (rig.head(), rig.push_check()["target"].clone());
    assert!(target.is_string() && !target.as_str().unwrap().contains("bare"));
    let other = rig.base.join("other.git").to_string_lossy().into_owned();
    sh(&rig.work(), &["remote", "set-url", "--push", "origin", &other]);
    assert_eq!(rig.call(PUSH_PINNED, json!({"head": head, "target": target})), stale());
    sh(&rig.work(), &["remote", "set-url", "--delete", "--push", "origin", "other"]);
    assert_eq!(rig.call(PUSH_PINNED, json!({"target": target})), stale());
    assert_eq!(rig.call(PUSH_PINNED, json!({"head": head})), stale());
    assert_eq!(rig.bare(), "");
    assert_eq!(rig.call(PUSH_PINNED, json!({"head": head, "target": target}))["ok"], true);
    assert_eq!(rig.bare(), head);
}

#[test]
fn only_allow_rules_that_are_already_shared_count() {
    let rig = Rig::new();
    let line = format!("k = '{GH}'");
    rig.commit(secrets::ALLOW_FILE, &format!("{GH}\n"));
    rig.commit("k.ts", &format!("{line}\n"));
    rig.commit("m.ts", &format!("{line} // orrery-secret-allow\n"));
    let paths = |v: &Value| v["hits"].as_array().map(|h| h.iter().map(|x| x["path"].as_str().unwrap().to_owned()).collect::<std::collections::BTreeSet<_>>().into_iter().collect::<Vec<_>>()).unwrap_or_default();
    assert_eq!(paths(&rig.push_check()), [secrets::ALLOW_FILE, "k.ts", "m.ts"]);
    let loose = secrets::scan_push(&rig.work().to_string_lossy(), branches::push_head(&rig.work().to_string_lossy(), &json!(MAIN)).as_ref(), &json!("origin"), &json!("main"));
    assert!(secrets::blocked(&loose).is_none());

    rig.stage("s.ts", &format!("{line}\n"));
    assert_eq!(paths(&rig.call(COMMIT_CHECK, json!({}))), ["s.ts"]);
    sh(&rig.work(), &["push", "-q", "origin", "main"]);
    assert_eq!(rig.call(COMMIT_CHECK, json!({}))["ok"], true);
    sh(&rig.work(), &["commit", "-q", "-m", "s"]);
    assert_eq!(rig.push_check()["ok"], true);
    sh(&rig.work(), &["branch", "-q", "fresh"]);
    assert_eq!(rig.call(PUSH_CHECK, json!({"ref": "refs/heads/fresh", "branch": "fresh", "head": rig.head()}))["ok"], true);
}

#[test]
fn a_new_allow_list_is_itself_asked_about() {
    let rig = Rig::new();
    rig.commit(secrets::ALLOW_FILE, "path:*\n");
    let out = rig.push_check();
    assert_eq!((out["error"].as_str(), out["hits"][0]["kind"].as_str()), (Some("secrets"), Some("allow-list")));
    assert_eq!(out["hits"].as_array().unwrap().len(), 1);
}

#[test]
fn files_staged_right_after_a_commit_do_not_count_as_that_commit() {
    let rig = Rig::new();
    let root = rig.work().to_string_lossy().into_owned();
    rig.stage("b.txt", "b\n");
    let tree = rig.call(COMMIT_CHECK, json!({}))["tree"].clone();
    let done = rig.call(COMMIT_PINNED, json!({"message": "m", "tree": tree}));
    assert_eq!(done["next"].as_str().map(str::to_owned), commit::staged_print(&root));
    rig.stage("late.txt", "late\n");
    assert_ne!(done["next"].as_str().map(str::to_owned), commit::staged_print(&root));
}
