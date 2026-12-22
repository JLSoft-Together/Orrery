use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

use serde_json::{json, Value};

use super::role::Role;
use super::secret_gate_tests::*;
use super::test_util::*;
use super::viewer_tests::{ask, engine, git};
#[cfg(windows)]
use super::viewer_tests::open;
use crate::sync::lock;

fn commit_cmd(repo: &Repo, message: &str) -> Value {
    json!({ "t": "git.commit", "root": repo.root, "message": message })
}

fn count(repo: &Repo) -> String {
    out(&repo.work, &["rev-list", "--count", "HEAD"])
}

fn share(repo: &Repo) {
    assert!(git(&repo.work, &["push", "-q", "origin", "main"]));
}

fn hook(repo: &Repo, body: &str) {
    std::fs::write(repo.work.join(".git/hooks/pre-commit"), format!("#!/bin/sh\n{body}\n")).unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(repo.work.join(".git/hooks/pre-commit"), std::fs::Permissions::from_mode(0o755)).unwrap();
    }
}

#[test]
fn an_allow_rule_the_phone_just_added_does_not_silence_the_check() {
    let rig = rig("sg-allow", "", false);
    rig.remote.enable(true);
    let repo = Repo::new();
    share(&repo);
    repo.commit(".orrery-secret-allow", "GITHUB_TOKEN\n");
    repo.commit("app.env", &format!("GITHUB_TOKEN={SECRET} # orrery-secret-allow\n"));
    let shared = repo.pushed();
    engine(&rig, vec![repo.root.clone()]);
    runtime().block_on(async {
        let (mut ws, mut t) = enter(&rig, "sg", &repo).await;
        let first = start(&mut ws, &mut t, "a-p", repo.push_cmd()).await;
        let reply = answer(&mut ws, &mut t, "a-y", &first.cid, true).await;
        let held = wait_ask(&mut ws, &mut t, &reply).await;
        assert_eq!(held.title, "2 possible secrets");
        assert!(held.detail.contains("app.env:1 (GitHub token)"), "{}", held.detail);
        assert!(held.detail.contains(".orrery-secret-allow:1 (Turns off secret checks)"), "{}", held.detail);
        assert_eq!(repo.pushed(), shared);
        repo.stage("two.env", &format!("GITHUB_TOKEN={SECRET} # orrery-secret-allow\n"));
        let held = start(&mut ws, &mut t, "c", commit_cmd(&repo, "m")).await;
        assert!(held.detail.contains("two.env:1"), "{}", held.detail);
        assert!(git(&repo.work, &["reset", "-q", "--hard"]));
        share(&repo);
        repo.commit("three.env", &format!("GITHUB_TOKEN={SECRET}\n"));
        let first = start(&mut ws, &mut t, "p", repo.push_cmd()).await;
        assert_eq!(answer(&mut ws, &mut t, "y", &first.cid, true).await["data"]["ok"], true);
        assert_eq!(repo.pushed(), repo.head());
    });
    rig.remote.enable(false);
}

#[test]
fn a_commit_sent_again_while_it_runs_or_just_after_gives_the_same_commit() {
    let rig = rig("sg-twice", "", false);
    rig.remote.enable(true);
    let repo = Repo::new();
    hook(&repo, "sleep 2");
    repo.stage("b.txt", "b\n");
    engine(&rig, vec![repo.root.clone()]);
    runtime().block_on(async {
        let (mut ws, mut t) = enter(&rig, "sg", &repo).await;
        for id in ["c1", "c2"] {
            let mut cmd = commit_cmd(&repo, "m");
            cmd["id"] = json!(id);
            send_json(&mut ws, &mut t, cmd).await;
        }
        let mut got = Vec::new();
        for _ in 0..2 {
            got.push(until_json(&mut ws, &mut t, |v| v["re"] == "c1" || v["re"] == "c2").await["data"].clone());
        }
        assert_eq!((got[0]["ok"].clone(), got[0]["hash"].clone()), (json!(true), json!(repo.head())), "{got:?}");
        assert_eq!(got[0], got[1]);
        assert!(got[0].get("next").is_none());
        assert_eq!(ask(&mut ws, &mut t, "c3", commit_cmd(&repo, "m")).await["data"], got[0]);
        assert_eq!(count(&repo), "2");
        assert_eq!(ask(&mut ws, &mut t, "c4", commit_cmd(&repo, "other")).await["data"]["error"], "nothing");
        repo.stage("c.txt", "c\n");
        assert_eq!(ask(&mut ws, &mut t, "c5", commit_cmd(&repo, "m")).await["data"]["ok"], true);
        assert_eq!(count(&repo), "3");
    });
    rig.remote.enable(false);
}

#[test]
fn a_confirmed_commit_sent_again_does_not_commit_twice() {
    let rig = rig("sg-again", "", false);
    rig.remote.enable(true);
    let repo = Repo::new();
    repo.stage("app.env", &format!("GITHUB_TOKEN={SECRET}\n"));
    engine(&rig, vec![repo.root.clone()]);
    runtime().block_on(async {
        let (mut ws, mut t) = enter(&rig, "sg", &repo).await;
        let one = start(&mut ws, &mut t, "c1", commit_cmd(&repo, "m")).await;
        let two = start(&mut ws, &mut t, "c2", commit_cmd(&repo, "m")).await;
        let done = answer(&mut ws, &mut t, "y1", &one.cid, true).await["data"].clone();
        assert_eq!(done["hash"], repo.head());
        assert_eq!(answer(&mut ws, &mut t, "y2", &two.cid, true).await["data"], done);
        assert_eq!(ask(&mut ws, &mut t, "c3", commit_cmd(&repo, "m")).await["data"], done);
        assert_eq!(count(&repo), "2");
    });
    rig.remote.enable(false);
}

#[test]
fn a_push_that_fails_after_the_confirm_says_why_and_can_be_tried_again() {
    let rig = rig("sg-fail", "", false);
    rig.remote.enable(true);
    let repo = Repo::new();
    share(&repo);
    assert!(git(&repo.work, &["commit", "-q", "--amend", "-m", "rewritten"]));
    engine(&rig, vec![repo.root.clone()]);
    runtime().block_on(async {
        let (mut ws, mut t) = enter(&rig, "sg", &repo).await;
        let first = start(&mut ws, &mut t, "p", repo.push_cmd()).await;
        let reply = answer(&mut ws, &mut t, "y", &first.cid, true).await;
        let failed = wait_ask(&mut ws, &mut t, &reply).await;
        assert_eq!(failed.title, "Push did not finish: the remote has newer commits");
        assert!(git(&repo.bare, &["update-ref", "-d", MAIN]));
        assert_eq!(answer(&mut ws, &mut t, "y2", &failed.cid, true).await["data"]["ok"], true);
        assert_eq!(repo.pushed(), repo.head());
    });
    rig.remote.enable(false);
}

#[test]
fn a_hook_that_stops_a_confirmed_commit_is_shown_without_the_secret_it_prints() {
    let rig = rig("sg-hook", "", false);
    rig.remote.enable(true);
    let repo = Repo::new();
    let before = repo.head();
    hook(&repo, &format!("echo \"hook found {SECRET}\" >&2\nexit 1"));
    repo.stage("app.env", &format!("GITHUB_TOKEN={SECRET}\n"));
    engine(&rig, vec![repo.root.clone()]);
    runtime().block_on(async {
        let (mut ws, mut t) = enter(&rig, "sg", &repo).await;
        let held = start(&mut ws, &mut t, "c", commit_cmd(&repo, "m")).await;
        let reply = answer(&mut ws, &mut t, "y", &held.cid, true).await;
        assert!(!reply.to_string().contains(&SECRET[4..]));
        let cid = reply["confirm"].clone();
        let event = until_json(&mut ws, &mut t, |v| v["t"] == "confirm.ask").await;
        assert_eq!((event["cid"].clone(), event["title"].as_str()), (cid, Some("Commit did not finish: a git hook stopped it")));
        assert!(event["detail"].as_str().unwrap().contains("hook found") && !event.to_string().contains(&SECRET[4..]), "{event}");
        assert_eq!(repo.head(), before);
    });
    rig.remote.enable(false);
}

fn downgrade_during(rig: &Rig, root: &str, channel: &'static str, remove: bool) -> Arc<AtomicUsize> {
    engine(rig, vec![root.to_owned()]);
    let inner = lock(&rig.host.viewer).take().unwrap();
    let ctx = Arc::downgrade(&rig.remote.ctx().unwrap());
    let hits = Arc::new(AtomicUsize::new(0));
    let seen = hits.clone();
    *lock(&rig.host.viewer) = Some(Box::new(move |owner, c, args, accept| {
        let reply = inner(owner, c, args, accept);
        if c == channel {
            seen.fetch_add(1, Ordering::SeqCst);
            let ctx = ctx.upgrade().unwrap();
            let mut devices = lock(&ctx.devices);
            if remove {
                devices.remove(&["sg".to_owned()]);
            } else {
                devices.set_role("sg", Role::Chat);
            }
        }
        reply
    }));
    hits
}

#[test]
fn losing_the_right_while_the_scan_runs_stops_the_push_and_the_commit() {
    for remove in [false, true] {
        let rig = rig("sg-lost", "", false);
        rig.remote.enable(true);
        let repo = Repo::new();
        let hits = downgrade_during(&rig, &repo.root, "desk:git-push-check", remove);
        runtime().block_on(async {
            let (mut ws, mut t) = enter(&rig, "sg", &repo).await;
            let first = start(&mut ws, &mut t, "p", repo.push_cmd()).await;
            assert_eq!(answer(&mut ws, &mut t, "y", &first.cid, true).await["error"], "denied");
        });
        assert_eq!((hits.load(Ordering::SeqCst), repo.pushed().as_str()), (1, ""));
        rig.remote.enable(false);
    }
    let rig = rig("sg-lost-c", "", false);
    rig.remote.enable(true);
    let repo = Repo::new();
    let before = repo.head();
    repo.stage("b.txt", "b\n");
    downgrade_during(&rig, &repo.root, "desk:git-commit-check", false);
    runtime().block_on(async {
        let (mut ws, mut t) = enter(&rig, "sg", &repo).await;
        assert_eq!(ask(&mut ws, &mut t, "c", commit_cmd(&repo, "m")).await["error"], "denied");
    });
    assert_eq!(repo.head(), before);
    rig.remote.enable(false);
}

#[test]
fn a_remote_that_points_elsewhere_after_the_question_is_asked_about_again() {
    let rig = rig("sg-url", "", false);
    rig.remote.enable(true);
    let repo = Repo::new();
    repo.leak();
    let other = temp_dir("sgother");
    assert!(git(&other, &["init", "-q", "--bare", "-b", "main"]));
    engine(&rig, vec![repo.root.clone()]);
    runtime().block_on(async {
        let (mut ws, mut t) = enter(&rig, "sg", &repo).await;
        let held = blocked_push(&mut ws, &mut t, "a", repo.push_cmd()).await;
        assert!(git(&repo.work, &["remote", "set-url", "origin", &other.to_string_lossy()]));
        let reply = answer(&mut ws, &mut t, "y", &held.cid, true).await;
        assert_eq!(wait_ask(&mut ws, &mut t, &reply).await.title, "The branch or remote has changed");
        assert_eq!((repo.pushed(), out(&other, &["for-each-ref"])), (String::new(), String::new()));
    });
    rig.remote.enable(false);
}

#[test]
fn with_the_check_off_on_the_computer_a_commit_and_a_push_ask_nothing_more() {
    let rig = rig("sg-off", "", false);
    rig.remote.enable(true);
    rig.host.unguarded.store(true, Ordering::SeqCst);
    let repo = Repo::new();
    repo.stage("app.env", &format!("GITHUB_TOKEN={SECRET}\n"));
    engine(&rig, vec![repo.root.clone()]);
    runtime().block_on(async {
        let (mut ws, mut t) = enter(&rig, "sg", &repo).await;
        assert_eq!(ask(&mut ws, &mut t, "c", commit_cmd(&repo, "m")).await["data"]["hash"], repo.head());
        let first = start(&mut ws, &mut t, "p", repo.push_cmd()).await;
        assert_eq!(answer(&mut ws, &mut t, "y", &first.cid, true).await["data"]["ok"], true);
        assert_eq!((count(&repo).as_str(), repo.pushed()), ("2", repo.head()));
    });
    rig.remote.enable(false);
}

#[test]
fn a_commit_that_could_only_be_partly_checked_is_asked_about() {
    let rig = rig("sg-part", "", false);
    rig.remote.enable(true);
    let repo = Repo::new();
    let before = repo.head();
    repo.stage("big.txt", &"word ".repeat(4 * 1024 * 1024));
    engine(&rig, vec![repo.root.clone()]);
    runtime().block_on(async {
        let (mut ws, mut t) = enter(&rig, "sg", &repo).await;
        let held = start(&mut ws, &mut t, "c", commit_cmd(&repo, "m")).await;
        assert_eq!(held.title, "Secret check did not finish");
        assert!(held.detail.contains("Only part of the changes could be checked."), "{}", held.detail);
        assert_eq!(repo.head(), before);
        assert_eq!(answer(&mut ws, &mut t, "y", &held.cid, true).await["data"]["ok"], true);
        assert_eq!(count(&repo), "2");
    });
    rig.remote.enable(false);
}

#[cfg(windows)]
#[test]
fn two_phones_and_two_spellings_of_a_root_share_one_slow_branch_task() {
    let rig = rig("sg-busy", "", false);
    rig.remote.enable(true);
    *lock(&rig.host.viewer) = Some(Box::new(|_, c, _, _| {
        if c == "ccm:git-fetch" {
            std::thread::sleep(std::time::Duration::from_millis(1500));
        }
        json!({ "raw": { "ok": true } })
    }));
    runtime().block_on(async {
        let (mut ws, mut t) = open(&rig, "one").await;
        let (mut ws_b, mut tb) = open(&rig, "two").await;
        send_json(&mut ws, &mut t, json!({ "id": "f1", "t": "branch.fetch", "root": "C:/Work/r" })).await;
        tokio::time::sleep(std::time::Duration::from_millis(300)).await;
        assert_eq!(ask(&mut ws_b, &mut tb, "f2", json!({ "t": "branch.fetch", "root": "c:\\work\\r\\" })).await["error"], "busy");
        assert_eq!(until_json(&mut ws, &mut t, |v| v["re"] == "f1").await["ok"], true);
    });
    rig.remote.enable(false);
}
