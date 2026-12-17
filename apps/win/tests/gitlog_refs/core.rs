use orrery_win::host::bridge::{UiCall, bridge};
use orrery_win::vm::channels::Channels;
use orrery_win::vm::channels::Reply;
use orrery_win::vm::commands::ChannelCommands;
use orrery_win::vm::core_source::{CoreChannels, CoreSlot, CoreSource};
use orrery_win::vm::source::SessionSource;
use orrery_win::vm::git_remote::{self, Access, OpError, PushOutcome, PushReq, call_repo, op_result, preview_result, push_outcome, stash_list};
use orrery_win::vm::notify::RecordingNotifier;
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

const BASE: &str = "ORRERY_REFS_TEST_BASE";

fn git(dir: &Path, args: &[&str]) -> (bool, String) {
    let o = Command::new("git").arg("-C").arg(dir).args(args).output().expect("git");
    (o.status.success(), String::from_utf8_lossy(&o.stdout).trim().to_owned())
}

fn must(dir: &Path, args: &[&str]) -> String {
    let (ok, out) = git(dir, args);
    assert!(ok, "{args:?}");
    out
}

fn identity(dir: &Path) {
    for (k, v) in [("user.email", "t@example.com"), ("user.name", "t"), ("commit.gpgsign", "false"), ("core.autocrlf", "false")] {
        must(dir, &["config", k, v]);
    }
}

fn commit(dir: &Path, file: &str, text: &str, msg: &str) {
    std::fs::write(dir.join(file), text).expect("write");
    must(dir, &["add", "-A"]);
    must(dir, &["commit", "-q", "-m", msg]);
}

struct Core {
    slot: Arc<CoreSlot>,
    hub: CoreChannels,
    asked: Arc<AtomicUsize>,
    answer: Arc<AtomicUsize>,
}

fn boot() -> Core {
    let slot = CoreSlot::new();
    let (asked, answer) = (Arc::new(AtomicUsize::new(0)), Arc::new(AtomicUsize::new(0)));
    let (a, b, mine) = (asked.clone(), answer.clone(), slot.clone());
    std::thread::spawn(move || {
        let (ui, fx, calls, _flags) = bridge(Arc::new(RecordingNotifier::default()), "Open".into());
        let (_commands, cmd_rx) = ChannelCommands::pair();
        let (tx, rx) = async_channel::unbounded();
        Box::new(CoreSource::new(mine, ui, fx).with_commands(cmd_rx)).start(tx);
        std::thread::spawn(move || while rx.recv_blocking().is_ok() {});
        while let Ok(call) = calls.recv_blocking() {
            if let UiCall::Confirm(_, reply) = call {
                a.fetch_add(1, Ordering::SeqCst);
                let _ = reply.send(Some(b.load(Ordering::SeqCst)));
            }
        }
    });
    assert!(slot.wait_ready(Duration::from_secs(60)).is_some(), "core never booted");
    Core { hub: CoreChannels::new(slot.clone()), slot, asked, answer }
}

impl Core {
    fn call(&self, cwd: &str, channel: &str, arg: Value) -> Reply {
        call_repo(&self.hub, cwd, channel, &[arg], Access::Ask)
    }

    fn push(&self, root: &str, branch: &str, scan: bool, head: Option<&str>) -> PushOutcome {
        let req = PushReq { root: root.into(), reference: "refs/heads/feat".into(), remote: "origin".into(), branch: branch.into(), set_upstream: true, scan, head: head.map(str::to_owned) };
        push_outcome(call_repo(&self.hub, root, git_remote::PUSH, &req.args(), Access::Ask))
    }
}

#[test]
fn the_real_core_writes_git_after_a_normal_boot() {
    let base = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("gitlog-refs-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    let data = base.join("data");
    std::fs::create_dir_all(data.join("claude").join("projects")).expect("data");
    let port = std::net::TcpListener::bind(("127.0.0.1", 0)).and_then(|l| l.local_addr()).map(|a| a.port()).expect("port");
    let mut child = Command::new(std::env::current_exe().expect("exe"));
    child.args(["core::child_real_core", "--exact", "--ignored", "--nocapture"]).env(BASE, &base);
    for k in ["USERPROFILE", "HOME", "APPDATA", "LOCALAPPDATA", "CCM_DATA_DIR"] {
        child.env(k, &data);
    }
    for (k, v) in [("CCM_KEYRING_SERVICE", "Orrery Win Test"), ("CCM_CODEX", "0"), ("CCM_DEEPSEEK", "0"), ("CCM_VERIFY_PROCESSES", "0"), ("CCM_UPDATE_FEED", "http://127.0.0.1:9/none")] {
        child.env(k, v);
    }
    let out = child.env("CCM_PORT", port.to_string()).env("CLAUDE_CONFIG_DIR", data.join("claude")).output().expect("child");
    let text = format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
    let _ = std::fs::remove_dir_all(&base);
    assert!(out.status.success() && text.contains("1 passed"), "{text}");
}

#[test]
#[ignore = "started by the_real_core_writes_git_after_a_normal_boot with its own environment"]
fn child_real_core() {
    let base = PathBuf::from(std::env::var_os(BASE).expect("isolated environment"));
    let (bare, work, other) = (base.join("remote.git"), base.join("work"), base.join("other"));
    must(&base, &["init", "-q", "--bare", "-b", "main", "remote.git"]);
    must(&base, &["init", "-q", "-b", "main", "work"]);
    identity(&work);
    commit(&work, "a.txt", "one\n", "first");
    must(&work, &["remote", "add", "origin", &bare.to_string_lossy()]);
    must(&work, &["push", "-q", "-u", "origin", "main"]);
    must(&base, &["clone", "-q", "remote.git", "other"]);
    identity(&other);
    commit(&other, "b.txt", "two\n", "second");
    must(&other, &["push", "-q", "origin", "main"]);
    must(&work, &["checkout", "-q", "-b", "feat"]);
    commit(&work, "c.txt", "three\n", "third");

    let core = boot();
    let cwd = work.to_string_lossy().into_owned();
    let full = core.hub.call("ccm:full-access", &[json!("first")]);
    assert_eq!((full, core.asked.load(Ordering::SeqCst)), (Ok(json!(true)), 0));
    let open = core.hub.call(git_remote::REGISTER, &[json!(cwd)]).expect("refs");
    assert!(open["ok"] == true && open["local"].as_array().is_some_and(|l| l.len() == 2), "{open}");
    assert_eq!(core.hub.call("ccm:full-access", &[json!(false)]), Ok(json!(false)));
    let quiet = call_repo(&core.hub, &cwd, git_remote::FETCH, &[json!(cwd)], Access::Quiet);
    assert_eq!(op_result(quiet), Err(OpError::new("denied")));
    assert_eq!(core.asked.load(Ordering::SeqCst), 0);
    assert_eq!(op_result(core.call(&cwd, git_remote::FETCH, json!(cwd))), Ok(()));
    assert_eq!(core.asked.load(Ordering::SeqCst), 1);
    let refs = core.hub.call(git_remote::REGISTER, &[json!(cwd)]).expect("refs");
    let root = refs["root"].as_str().expect("root").to_owned();
    assert_eq!(must(&work, &["rev-parse", "origin/main"]), must(&other, &["rev-parse", "main"]));

    let p = preview_result(core.call(&cwd, git_remote::PUSH_PREVIEW, json!({ "root": root, "ref": "refs/heads/feat" }))).expect("preview");
    assert_eq!((p.local.as_str(), p.remote.as_str(), p.branch.as_str(), p.exists, p.has_upstream, p.commits.len()), ("feat", "origin", "feat", false, false, 1));
    assert_eq!(core.push(&root, "feat", true, Some(&p.head)), PushOutcome::Done);
    assert_eq!(must(&bare, &["rev-parse", "feat"]), must(&work, &["rev-parse", "feat"]));

    let kept = must(&bare, &["rev-parse", "main"]);
    let refused = core.push(&root, "main", false, None);
    assert!(matches!(&refused, PushOutcome::Failed(e) if e.code == "non-ff"), "{refused:?}");
    assert_eq!(must(&bare, &["rev-parse", "main"]), kept);

    commit(&work, "k.env", &format!("AWS_KEY={}{}\n", "AKIA", "Q3EGRTYUIOPASDF7"), "secret");
    let before = must(&bare, &["rev-parse", "feat"]);
    let stopped = core.push(&root, "feat", true, None);
    assert!(matches!(&stopped, PushOutcome::Blocked(s) if s.spots.len() == 1 && (s.spots[0].path.as_str(), s.spots[0].line) == ("k.env", 1)), "{stopped:?}");
    let stale = core.push(&root, "feat", false, Some(&p.head));
    assert_eq!(stale, PushOutcome::Failed(OpError::new("stale")));
    assert_eq!(must(&bare, &["rev-parse", "feat"]), before);
    let gone = core.call(&cwd, git_remote::PUSH_PREVIEW, json!({ "root": root, "ref": "refs/heads/nowhere" }));
    assert_eq!(preview_result(gone), Err(OpError::new("gone")));

    assert_eq!(op_result(core.call(&cwd, git_remote::BRANCH_UPDATE, json!({ "root": root, "ref": "refs/heads/main" }))), Ok(()));
    assert_eq!(must(&work, &["rev-parse", "main"]), kept);
    let create = json!({ "root": root, "name": "topic", "base": "refs/heads/main", "checkout": false });
    assert_eq!(op_result(core.call(&cwd, git_remote::BRANCH_CREATE, create.clone())), Ok(()));
    assert_eq!(op_result(core.call(&cwd, git_remote::BRANCH_CREATE, create)).map_err(|e| e.code), Err("exists".into()));
    assert_eq!(op_result(core.call(&cwd, git_remote::BRANCH_DELETE, json!({ "root": root, "ref": "refs/heads/feat" }))).map_err(|e| e.code), Err("current".into()));
    core.answer.store(1, Ordering::SeqCst);
    let delete = json!({ "root": root, "ref": "refs/heads/topic" });
    assert_eq!(op_result(core.call(&cwd, git_remote::BRANCH_DELETE, delete.clone())).map_err(|e| e.code), Err("cancelled".into()));
    assert!(git(&work, &["rev-parse", "--verify", "-q", "topic"]).0);
    core.answer.store(0, Ordering::SeqCst);
    assert_eq!(op_result(core.call(&cwd, git_remote::BRANCH_DELETE, delete)), Ok(()));
    assert!(!git(&work, &["rev-parse", "--verify", "-q", "topic"]).0);

    std::fs::write(work.join("a.txt"), "changed\n").expect("write");
    must(&work, &["stash", "push", "-q", "-m", "wip"]);
    let list = || stash_list(core.call(&cwd, git_remote::STASH, json!({ "root": root, "op": "list" }))).expect("list");
    let hash = list()[0].hash.clone();
    let op = |name: &str| op_result(core.call(&cwd, git_remote::STASH, json!({ "root": root, "op": name, "hash": hash })));
    core.answer.store(1, Ordering::SeqCst);
    assert_eq!(op("drop").map_err(|e| e.code), Err("cancelled".into()));
    assert_eq!(list().len(), 1);
    assert_eq!(op("apply"), Ok(()));
    assert_eq!(std::fs::read_to_string(work.join("a.txt")).expect("read"), "changed\n");
    assert_eq!(list().len(), 1);
    core.answer.store(0, Ordering::SeqCst);
    assert_eq!(op("drop"), Ok(()));
    assert!(list().is_empty());
    core.slot.shutdown();
}
