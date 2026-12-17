use std::path::{Path, PathBuf};
use std::process::Command;

use core_remote_proto::Transport;
use serde_json::{json, Value};

use super::role::Role;
use super::test_util::*;
use super::viewer_tests::{ask, engine, git, open, real};
use crate::sync::lock;

pub(super) const SECRET: &str = concat!("gh", "p_A1b2C3d4E5f6G7h8I9j0K1l2M3n4O5p6");
pub(super) const MAIN: &str = "refs/heads/main";

pub(super) struct Repo {
    pub(super) work: PathBuf,
    pub(super) bare: PathBuf,
    pub(super) root: String,
}

pub(super) fn out(dir: &Path, args: &[&str]) -> String {
    let o = Command::new("git").arg("-C").arg(dir).args(args).output().unwrap();
    String::from_utf8_lossy(&o.stdout).trim().to_owned()
}

impl Repo {
    pub(super) fn new() -> Repo {
        let (work, bare) = (temp_dir("sgwork"), temp_dir("sgbare"));
        assert!(git(&bare, &["init", "-q", "--bare", "-b", "main"]) && git(&work, &["init", "-q", "-b", "main"]));
        for (k, v) in [("user.name", "t"), ("user.email", "t@t"), ("core.autocrlf", "false"), ("commit.gpgsign", "false")] {
            assert!(git(&work, &["config", k, v]));
        }
        assert!(git(&work, &["remote", "add", "origin", &bare.to_string_lossy()]));
        let root = real(&work);
        let repo = Repo { work, bare, root };
        repo.commit("a.txt", "one\n");
        repo
    }

    pub(super) fn stage(&self, name: &str, body: &str) {
        std::fs::write(self.work.join(name), body).unwrap();
        assert!(git(&self.work, &["add", "-A"]));
    }

    pub(super) fn commit(&self, name: &str, body: &str) -> String {
        self.stage(name, body);
        assert!(git(&self.work, &["commit", "-q", "-m", name]));
        self.head()
    }

    pub(super) fn leak(&self) -> String {
        self.commit("app.env", &format!("GITHUB_TOKEN={SECRET}\n"))
    }

    pub(super) fn head(&self) -> String {
        out(&self.work, &["rev-parse", "HEAD"])
    }

    pub(super) fn pushed(&self) -> String {
        out(&self.bare, &["for-each-ref", "--format=%(objectname)"])
    }

    pub(super) fn push_cmd(&self) -> Value {
        json!({ "t": "branch.push", "root": self.root, "ref": MAIN, "remote": "origin", "branch": "main", "scan": false })
    }
}

pub(super) struct Asked {
    pub(super) cid: String,
    pub(super) title: String,
    pub(super) detail: String,
}

pub(super) async fn enter(rig: &Rig, id: &str, repo: &Repo) -> (Ws, Transport) {
    let (mut ws, mut t) = open(rig, id).await;
    assert_eq!(ask(&mut ws, &mut t, "st", json!({ "t": "git.status", "root": repo.root })).await["ok"], true);
    (ws, t)
}

pub(super) async fn wait_ask(ws: &mut Ws, t: &mut Transport, reply: &Value) -> Asked {
    let cid = reply["confirm"].as_str().unwrap_or_else(|| panic!("no confirm in {reply}")).to_owned();
    let want = cid.clone();
    let event = until_json(ws, t, move |v| v["t"] == "confirm.ask" && v["cid"] == want.as_str()).await;
    for text in [reply.to_string(), event.to_string()] {
        assert!(!text.contains(&SECRET[4..]) && !text.contains(&SECRET[..4]) && !text.contains('•') && !text.contains("masked"), "{text}");
    }
    Asked { cid, title: event["title"].as_str().unwrap().to_owned(), detail: event["detail"].as_str().unwrap().to_owned() }
}

pub(super) async fn start(ws: &mut Ws, t: &mut Transport, id: &str, cmd: Value) -> Asked {
    let reply = ask(ws, t, id, cmd).await;
    wait_ask(ws, t, &reply).await
}

pub(super) async fn answer(ws: &mut Ws, t: &mut Transport, id: &str, cid: &str, ok: bool) -> Value {
    ask(ws, t, id, json!({ "t": "confirm.answer", "cid": cid, "ok": ok })).await
}

pub(super) async fn blocked_push(ws: &mut Ws, t: &mut Transport, tag: &str, cmd: Value) -> Asked {
    let first = start(ws, t, &format!("{tag}-p"), cmd).await;
    assert_eq!(first.title, "Push branch to remote?");
    let reply = answer(ws, t, &format!("{tag}-y"), &first.cid, true).await;
    let second = wait_ask(ws, t, &reply).await;
    assert_eq!(second.title, "1 possible secret");
    second
}

fn files_with(dir: &Path, needle: &str) -> Vec<PathBuf> {
    let mut found = Vec::new();
    for e in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let p = e.path();
        if p.is_dir() {
            found.extend(files_with(&p, needle));
        } else if String::from_utf8_lossy(&std::fs::read(&p).unwrap_or_default()).contains(needle) {
            found.push(p);
        }
    }
    found
}

#[test]
fn a_push_with_a_secret_is_held_even_when_the_phone_turns_the_scan_off() {
    let rig = rig("sg-push", "", false);
    rig.remote.enable(true);
    let repo = Repo::new();
    let head = repo.leak();
    engine(&rig, vec![repo.root.clone()]);
    runtime().block_on(async {
        let (mut ws, mut t) = enter(&rig, "sg", &repo).await;
        let held = blocked_push(&mut ws, &mut t, "a", repo.push_cmd()).await;
        assert!(held.detail.contains("app.env:1 (GitHub token)"), "{}", held.detail);
        assert_eq!(repo.pushed(), "");
        let no = answer(&mut ws, &mut t, "no", &held.cid, false).await;
        assert_eq!(no["cancelled"], true);
        assert_eq!(repo.pushed(), "");

        let held = blocked_push(&mut ws, &mut t, "b", repo.push_cmd()).await;
        let done = answer(&mut ws, &mut t, "yes", &held.cid, true).await;
        assert_eq!(done["data"]["ok"], true, "{done}");
        assert_eq!(repo.pushed(), head);
        assert_eq!(answer(&mut ws, &mut t, "again", &held.cid, true).await["error"], "notFound");
    });
    assert!(lock(&rig.host.notes).iter().chain(lock(&rig.host.telegrams).iter()).all(|n| !n.contains(&SECRET[4..])));
    assert!(lock(&rig.host.events).iter().all(|(_, v)| !v.to_string().contains(&SECRET[4..])));
    assert_eq!(files_with(&rig.dir, &SECRET[4..]), Vec::<PathBuf>::new());
    rig.remote.enable(false);
}

#[test]
fn a_clean_push_keeps_the_single_confirm_it_had() {
    let rig = rig("sg-clean", "", false);
    rig.remote.enable(true);
    let repo = Repo::new();
    engine(&rig, vec![repo.root.clone()]);
    runtime().block_on(async {
        let (mut ws, mut t) = enter(&rig, "sg", &repo).await;
        let first = start(&mut ws, &mut t, "p", repo.push_cmd()).await;
        let done = answer(&mut ws, &mut t, "y", &first.cid, true).await;
        assert_eq!(done["data"]["ok"], true, "{done}");
    });
    assert_eq!(repo.pushed(), repo.head());
    rig.remote.enable(false);
}

#[test]
fn a_commit_made_after_the_secret_confirm_is_not_pushed_and_the_phone_is_asked_again() {
    let rig = rig("sg-late", "", false);
    rig.remote.enable(true);
    let repo = Repo::new();
    repo.leak();
    engine(&rig, vec![repo.root.clone()]);
    runtime().block_on(async {
        let (mut ws, mut t) = enter(&rig, "sg", &repo).await;
        let held = blocked_push(&mut ws, &mut t, "a", repo.push_cmd()).await;
        let late = repo.commit("late.txt", "late\n");
        let reply = answer(&mut ws, &mut t, "y2", &held.cid, true).await;
        let again = wait_ask(&mut ws, &mut t, &reply).await;
        assert_eq!(again.title, "The branch or remote has changed");
        assert_eq!(repo.pushed(), "");
        let reply = answer(&mut ws, &mut t, "y3", &again.cid, true).await;
        let rescanned = wait_ask(&mut ws, &mut t, &reply).await;
        assert_eq!(rescanned.title, "1 possible secret");
        assert_eq!(repo.pushed(), "");
        assert_eq!(answer(&mut ws, &mut t, "y4", &rescanned.cid, true).await["data"]["ok"], true);
        assert_eq!(repo.pushed(), late);
    });
    rig.remote.enable(false);
}

#[test]
fn a_confirm_code_works_only_on_the_phone_that_got_it() {
    let rig = rig("sg-other", "", false);
    rig.remote.enable(true);
    let repo = Repo::new();
    let head = repo.leak();
    engine(&rig, vec![repo.root.clone()]);
    runtime().block_on(async {
        let (mut ws, mut t) = enter(&rig, "sg-a", &repo).await;
        let (mut ws_b, mut tb) = enter(&rig, "sg-b", &repo).await;
        let held = blocked_push(&mut ws, &mut t, "a", repo.push_cmd()).await;
        assert_eq!(answer(&mut ws_b, &mut tb, "steal", &held.cid, true).await["error"], "notFound");
        assert_eq!(repo.pushed(), "");
        assert_eq!(answer(&mut ws, &mut t, "own", &held.cid, true).await["data"]["ok"], true);
        assert_eq!(repo.pushed(), head);
    });
    rig.remote.enable(false);
}

#[test]
fn a_phone_cannot_forge_the_approval_or_swap_the_ref_at_confirm_time() {
    let rig = rig("sg-forge", "", false);
    rig.remote.enable(true);
    let repo = Repo::new();
    let head = repo.leak();
    assert!(git(&repo.work, &["branch", "other"]));
    engine(&rig, vec![repo.root.clone()]);
    runtime().block_on(async {
        let (mut ws, mut t) = enter(&rig, "sg", &repo).await;
        let mut cmd = repo.push_cmd();
        cmd["confirmed"] = json!(true);
        cmd["head"] = json!(head);
        cmd["_accept"] = json!([json!(["secret-push", "remote:sg:", repo.root, MAIN, "origin", "main", head]).to_string()]);
        let held = blocked_push(&mut ws, &mut t, "a", cmd).await;
        assert_eq!(repo.pushed(), "");
        let swap = json!({ "t": "confirm.answer", "cid": held.cid, "ok": true, "ref": "refs/heads/other", "branch": "other" });
        assert_eq!(ask(&mut ws, &mut t, "swap", swap).await["data"]["ok"], true);
        assert_eq!(out(&repo.bare, &["for-each-ref", "--format=%(refname)"]), MAIN);
    });
    rig.remote.enable(false);
}

#[test]
fn view_and_chat_roles_never_push_or_commit_and_a_downgrade_kills_a_pending_approval() {
    let rig = rig("sg-role", "", false);
    rig.remote.enable(true);
    let repo = Repo::new();
    repo.leak();
    engine(&rig, vec![repo.root.clone()]);
    let role = |r: Role| assert_eq!(rig.remote.call("ccm:remote-device-role", &[json!({ "deviceId": "sg", "role": r.as_str() })]).unwrap(), json!(true));
    runtime().block_on(async {
        let (mut ws, mut t) = enter(&rig, "sg", &repo).await;
        let held = blocked_push(&mut ws, &mut t, "a", repo.push_cmd()).await;
        for (i, r) in [Role::Chat, Role::View].into_iter().enumerate() {
            role(r);
            for (k, cmd) in [repo.push_cmd(), json!({ "t": "git.commit", "root": repo.root, "message": "m" })].into_iter().enumerate() {
                let no = ask(&mut ws, &mut t, &format!("r{i}{k}"), cmd).await;
                assert_eq!((no["error"].as_str(), no["detail"].as_str()), (Some("denied"), Some("role")), "{no}");
            }
        }
        let no = answer(&mut ws, &mut t, "late", &held.cid, true).await;
        assert_eq!((no["error"].as_str(), no["detail"].as_str()), (Some("denied"), Some("role")), "{no}");
        assert_eq!(repo.pushed(), "");
    });
    rig.remote.enable(false);
}

#[test]
fn a_commit_with_a_staged_secret_is_held_and_bound_to_what_was_staged() {
    let rig = rig("sg-commit", "", false);
    rig.remote.enable(true);
    let repo = Repo::new();
    let before = repo.head();
    repo.stage("app.env", &format!("GITHUB_TOKEN={SECRET}\n"));
    engine(&rig, vec![repo.root.clone()]);
    let cmd = json!({ "t": "git.commit", "root": repo.root, "message": "m", "scan": false });
    runtime().block_on(async {
        let (mut ws, mut t) = enter(&rig, "sg", &repo).await;
        let held = start(&mut ws, &mut t, "c1", cmd.clone()).await;
        assert_eq!(held.title, "1 possible secret");
        assert!(held.detail.contains("app.env:1 (GitHub token)"), "{}", held.detail);
        assert_eq!(repo.head(), before);

        repo.stage("late.txt", "late\n");
        let reply = answer(&mut ws, &mut t, "y1", &held.cid, true).await;
        let again = wait_ask(&mut ws, &mut t, &reply).await;
        assert_eq!(again.title, "The staged files changed");
        assert_eq!(repo.head(), before);

        let reply = answer(&mut ws, &mut t, "y2", &again.cid, true).await;
        let held = wait_ask(&mut ws, &mut t, &reply).await;
        assert_eq!(held.title, "1 possible secret");
        let done = answer(&mut ws, &mut t, "y3", &held.cid, true).await;
        assert_eq!(done["data"]["ok"], true, "{done}");
        assert_eq!(out(&repo.work, &["rev-parse", "HEAD~1"]), before);
        assert_eq!(answer(&mut ws, &mut t, "y4", &held.cid, true).await["error"], "notFound");
    });
    rig.remote.enable(false);
}

#[test]
fn a_clean_commit_still_runs_without_a_question() {
    let rig = rig("sg-commit-clean", "", false);
    rig.remote.enable(true);
    let repo = Repo::new();
    let before = repo.head();
    repo.stage("b.txt", "two\n");
    engine(&rig, vec![repo.root.clone()]);
    runtime().block_on(async {
        let (mut ws, mut t) = enter(&rig, "sg", &repo).await;
        let done = ask(&mut ws, &mut t, "c", json!({ "t": "git.commit", "root": repo.root, "message": "m" })).await;
        assert_eq!(done["data"]["ok"], true, "{done}");
    });
    assert_eq!(out(&repo.work, &["rev-parse", "HEAD~1"]), before);
    rig.remote.enable(false);
}
