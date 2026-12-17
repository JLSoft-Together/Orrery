use crate::preview::{ipc_git, secrets};
use crate::{Ctx, Desk, DeskError, DeskIo};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

static NEXT: AtomicUsize = AtomicUsize::new(0);
const MAIN: &str = "refs/heads/main";

fn sh(dir: &Path, args: &[&str]) -> String {
    let out = Command::new("git").arg("-C").arg(dir).args(args).output().unwrap();
    assert!(out.status.success(), "{args:?}: {}", String::from_utf8_lossy(&out.stderr));
    String::from_utf8_lossy(&out.stdout).trim().to_string()
}

fn try_sh(dir: &Path, args: &[&str]) -> Option<String> {
    let out = Command::new("git").arg("-C").arg(dir).args(args).output().unwrap();
    out.status.success().then(|| String::from_utf8_lossy(&out.stdout).trim().to_string())
}

fn commit(dir: &Path, name: &str, body: &str) -> String {
    std::fs::write(dir.join(name), body).unwrap();
    sh(dir, &["add", "-A"]);
    sh(dir, &["commit", "-q", "-m", name]);
    sh(dir, &["rev-parse", "HEAD"])
}

fn init(dir: &Path) {
    std::fs::create_dir_all(dir).unwrap();
    sh(dir, &["init", "-q", "-b", "main"]);
    for (k, v) in [("user.name", "t"), ("user.email", "t@t"), ("core.autocrlf", "false"), ("commit.gpgsign", "false")] {
        sh(dir, &["config", k, v]);
    }
}

struct Io {
    root: PathBuf,
    late: Mutex<Option<(&'static str, String)>>,
}

impl DeskIo for Io {
    fn emit(&self, _: &str, _: Value) {}
    fn host(&self, _: u64, method: &str, params: Value) -> Result<Value, DeskError> {
        Ok(match method {
            "preview.repoOf" => params["root"].clone(),
            "preview.caps" => {
                if let Some((name, body)) = self.late.lock().unwrap().take() {
                    commit(&self.root, name, &body);
                }
                json!({"github": false})
            }
            _ => Value::Null,
        })
    }
}

struct Rig {
    base: PathBuf,
    io: Io,
    desk: Desk,
    hooks: Arc<Mutex<Vec<Value>>>,
}

impl Drop for Rig {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.base);
    }
}

impl Rig {
    fn new() -> Rig {
        let base = std::env::temp_dir().join(format!("orrery-push-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::SeqCst)));
        let (root, bare) = (base.join("work"), base.join("bare.git"));
        init(&root);
        std::fs::create_dir_all(&bare).unwrap();
        sh(&bare, &["init", "-q", "--bare", "-b", "main"]);
        commit(&root, "a.txt", "one\n");
        sh(&root, &["remote", "add", "origin", &bare.to_string_lossy()]);
        let mut desk = Desk::new();
        ipc_git::register(&mut desk);
        let hooks: Arc<Mutex<Vec<Value>>> = Arc::default();
        let seen = hooks.clone();
        desk.on("test", "desk:gh-ci-push", move |_, args| {
            seen.lock().unwrap().push(args[0].clone());
            Ok(json!(true))
        });
        Rig { base, io: Io { root, late: Mutex::default() }, desk, hooks }
    }

    fn root(&self) -> &Path {
        &self.io.root
    }

    fn head(&self) -> String {
        sh(self.root(), &["rev-parse", MAIN])
    }

    fn remote(&self, branch: &str) -> Option<String> {
        try_sh(&self.base.join("bare.git"), &["rev-parse", "-q", "--verify", &format!("refs/heads/{branch}")])
    }

    fn upstream(&self) -> Option<String> {
        let up = sh(self.root(), &["for-each-ref", "--format=%(upstream)", MAIN]);
        Some(up).filter(|u| !u.is_empty())
    }

    fn config(&self, key: &str) -> Option<String> {
        try_sh(self.root(), &["config", "--get", key])
    }

    fn call(&self, channel: &str, more: Value) -> Value {
        let mut req = json!({"root": self.root().to_string_lossy(), "ref": MAIN});
        req.as_object_mut().unwrap().extend(more.as_object().unwrap().clone());
        self.desk.dispatch_with(&Ctx::new(&self.io, 1), channel, json!([req])).unwrap()
    }

    fn preview(&self) -> Value {
        self.call("ccm:git-push-preview", json!({}))
    }

    fn push(&self, more: Value) -> Value {
        let mut req = json!({"remote": "origin", "branch": "main", "setUpstream": false, "scan": true});
        req.as_object_mut().unwrap().extend(more.as_object().unwrap().clone());
        self.call("ccm:git-push", req)
    }
}

fn secret() -> String {
    format!("const k = '{}{}'\n", "AKIA", "Q7RZ2LMN8VXKTPWD")
}

#[test]
fn the_preview_names_the_full_head_it_lists() {
    let rig = Rig::new();
    let p = rig.preview();
    assert_eq!(p["head"], json!(rig.head()));
    assert_eq!(p["commits"][0]["hash"], p["head"]);
}

#[test]
fn a_commit_after_the_preview_is_stale_and_nothing_is_pushed() {
    let rig = Rig::new();
    let seen = rig.preview()["head"].clone();
    commit(rig.root(), "b.txt", "two\n");
    for scan in [true, false] {
        let out = rig.push(json!({"head": seen, "scan": scan, "setUpstream": true}));
        assert_eq!(out, json!({"ok": false, "error": "stale"}));
    }
    assert_eq!(rig.remote("main"), None);
    assert_eq!(rig.upstream(), None);
    assert!(rig.hooks.lock().unwrap().is_empty());
    let out = rig.push(json!({"head": rig.preview()["head"]}));
    assert_eq!(out, json!({"ok": true}));
    assert_eq!(rig.remote("main"), Some(rig.head()));
}

#[test]
fn a_commit_between_the_scan_and_the_push_stays_local() {
    for with_head in [false, true] {
        let rig = Rig::new();
        let scanned = rig.head();
        *rig.io.late.lock().unwrap() = Some(("late.ts", secret()));
        let req = if with_head { json!({"head": scanned}) } else { json!({}) };
        assert_eq!(rig.push(req), json!({"ok": true}));
        assert_ne!(rig.head(), scanned);
        assert_eq!(rig.remote("main"), Some(scanned));
        assert_eq!(rig.push(json!({}))["error"], "secrets");
    }
}

#[test]
fn an_odd_head_is_stale_and_a_null_head_counts_as_absent() {
    let rig = Rig::new();
    for odd in [json!(""), json!(7), json!(&rig.head()[..8]), json!("main")] {
        assert_eq!(rig.push(json!({"head": odd}))["error"], "stale", "{odd}");
    }
    assert_eq!(rig.remote("main"), None);
    assert_eq!(rig.push(json!({"head": null})), json!({"ok": true}));
}

#[test]
fn upstream_is_set_only_when_asked_and_only_after_a_push() {
    let rig = Rig::new();
    assert_eq!(rig.push(json!({})), json!({"ok": true}));
    assert_eq!(rig.upstream(), None);
    sh(rig.root(), &["config", "branch.autoSetupRebase", "always"]);
    assert_eq!(rig.push(json!({"branch": "other/name.x", "setUpstream": true})), json!({"ok": true}));
    assert_eq!(rig.upstream().as_deref(), Some("refs/remotes/origin/other/name.x"));
    assert_eq!(rig.config("branch.main.remote").as_deref(), Some("origin"));
    assert_eq!(rig.config("branch.main.merge").as_deref(), Some("refs/heads/other/name.x"));
    assert_eq!(rig.config("branch.main.rebase").as_deref(), Some("true"));
    let p = rig.preview();
    assert_eq!((&p["hasUpstream"], &p["branch"]), (&json!(true), &json!("other/name.x")));
}

#[test]
fn a_failed_upstream_write_still_reports_the_push_as_done() {
    let rig = Rig::new();
    let lock = rig.root().join(".git/config.lock");
    std::fs::write(&lock, "").unwrap();
    let out = rig.push(json!({"setUpstream": true}));
    std::fs::remove_file(&lock).unwrap();
    assert_eq!(out["ok"], json!(true), "{out}");
    assert!(out["detail"].as_str().is_some_and(|d| d.contains("config")), "{out}");
    assert_eq!(rig.remote("main"), Some(rig.head()));
    assert_eq!(rig.upstream(), None);
}

#[test]
fn a_half_written_upstream_goes_back_to_what_it_was() {
    let rig = Rig::new();
    let root = rig.root().to_string_lossy().to_string();
    let run = |args: &[&str]| {
        if args.contains(&"refs/heads/new") {
            return super::ExecResult { code: Some(255), stderr: "could not lock config file".into(), ..Default::default() };
        }
        super::git(&root, args, &super::local())
    };
    assert!(!super::write_upstream(&run, "main", "fork", "new").ok());
    assert_eq!((rig.config("branch.main.remote"), rig.config("branch.main.merge")), (None, None));
    sh(rig.root(), &["config", "branch.main.remote", "origin"]);
    sh(rig.root(), &["config", "branch.main.merge", "refs/heads/old"]);
    sh(rig.root(), &["config", "--add", "branch.main.merge", "refs/heads/older"]);
    assert!(!super::write_upstream(&run, "main", "fork", "new").ok());
    assert_eq!(rig.config("branch.main.remote").as_deref(), Some("origin"));
    assert_eq!(sh(rig.root(), &["config", "--get-all", "branch.main.merge"]), "refs/heads/old\nrefs/heads/older");
}

#[test]
fn rejections_and_the_ci_hook_keep_their_shape() {
    let rig = Rig::new();
    assert_eq!(rig.push(json!({})), json!({"ok": true}));
    let root = rig.root().to_string_lossy().to_string();
    assert_eq!(*rig.hooks.lock().unwrap(), vec![json!({"root": root, "remote": "origin", "branch": "main", "ref": MAIN, "sha": rig.head()})]);
    let first = rig.head();
    sh(rig.root(), &["commit", "-q", "--amend", "-m", "rewritten"]);
    let out = rig.push(json!({"setUpstream": true}));
    assert_eq!(out["error"], "non-ff", "{out}");
    assert_eq!(rig.remote("main"), Some(first));
    assert_eq!(rig.upstream(), None);

    let live = rig.base.join("live");
    init(&live);
    commit(&live, "x.txt", "x\n");
    sh(rig.root(), &["remote", "add", "live", &live.to_string_lossy()]);
    sh(rig.root(), &["fetch", "-q", "live"]);
    sh(rig.root(), &["reset", "-q", "--hard", "live/main"]);
    commit(rig.root(), "y.txt", "y\n");
    let out = rig.push(json!({"remote": "live"}));
    assert_eq!(out["error"], "remote-rejected", "{out}");
    assert_eq!(rig.hooks.lock().unwrap().len(), 1);
}

#[test]
fn a_missing_branch_or_remote_answers_as_before() {
    let rig = Rig::new();
    let gone = "refs/heads/gone";
    assert_eq!(rig.push(json!({"ref": gone, "scan": false}))["error"], "denied");
    assert_eq!(rig.push(json!({"ref": gone}))["scanError"], "failed");
    assert_eq!(rig.push(json!({"ref": gone, "head": rig.head()}))["error"], "denied");
    assert_eq!(rig.push(json!({"remote": "nope", "scan": false}))["error"], "invalid");
    assert_eq!(rig.push(json!({"branch": "a..b", "scan": false}))["error"], "invalid");
    assert!(secrets::blocked(&json!({"ok": true, "hits": []})).is_none());
}
