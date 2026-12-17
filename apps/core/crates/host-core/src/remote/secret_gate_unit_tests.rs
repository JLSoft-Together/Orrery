use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

use serde_json::{json, Value};

use super::super::confirm::{ask_event, Confirms, CONFIRM_TTL};
use super::super::test_util::TestHost;
use super::super::viewer::{accepted, with_accept};
use super::super::viewer_map::{build_args, lookup, outcome};
use super::memo::Memo;
use super::*;
use crate::sync::lock;

const OWNER: &str = "remote:a:1";

fn cmd() -> Value {
    json!({ "t": "branch.push", "root": "C:/r", "ref": "refs/heads/main", "remote": "origin", "branch": "main" })
}

fn host(check: impl Fn(&Value) -> Value + Send + Sync + 'static, push: impl Fn(&Value) -> Value + Send + Sync + 'static) -> TestHost {
    let h = TestHost::default();
    *lock(&h.viewer) = Some(Box::new(move |_, channel, args, _| {
        let raw = match channel {
            PREVIEW => json!({ "ok": true, "head": "h1" }),
            PUSH_CHECK | COMMIT_CHECK => check(&args[0]),
            PUSH_PINNED | COMMIT_PINNED => push(&args[0]),
            _ => panic!("{channel}"),
        };
        json!({ "raw": raw })
    }));
    h
}

fn clean(_: &Value) -> Value {
    json!({ "ok": true, "target": "t1", "tree": "x1" })
}

fn pushed(_: &Value) -> Value {
    json!({ "ok": true })
}

fn hit(path: &str, line: u32) -> Value {
    json!({ "path": path, "line": line, "kind": "github", "masked": "ghp_••••", "commit": "abc" })
}

fn held(_: &Value) -> Value {
    json!({ "ok": false, "error": "secrets", "hits": [hit(".env", 3)], "truncated": false, "target": "t1", "tree": "x1" })
}

fn go(h: &TestHost, owner: &str, cmd: &Value) -> Value {
    let spec = lookup(cmd["t"].as_str().unwrap()).unwrap();
    let args = build_args(spec, cmd).unwrap();
    run(&Caller { host: h, owner, accept: &accepted(cmd), memo: &Memo::default(), allowed: &|| true }, spec.channel, &args)
}

fn sent(h: &TestHost, channel: &str) -> Vec<Value> {
    lock(&h.views).iter().filter(|v| v.1 == channel).map(|v| v.2[0].clone()).collect()
}

#[test]
fn the_desktop_switch_decides_and_is_on_until_it_is_turned_off() {
    assert_eq!([None, Some("1"), Some(""), Some("0")].map(enabled), [true, true, true, false]);
    for (off, scan) in [(false, true), (true, false)] {
        let h = host(clean, pushed);
        h.unguarded.store(off, Ordering::SeqCst);
        let mut c = cmd();
        c["scan"] = json!(!scan);
        assert_eq!(go(&h, OWNER, &c)["raw"]["ok"], true);
        let check = sent(&h, PUSH_CHECK);
        assert_eq!((check.len(), check[0]["scan"].clone(), check[0]["head"].clone()), (1, json!(scan), json!("h1")));
        let push = sent(&h, PUSH_PINNED);
        assert_eq!(push, vec![json!({ "root": "C:/r", "ref": "refs/heads/main", "remote": "origin", "branch": "main", "head": "h1", "target": "t1" })]);
    }
}

#[test]
fn an_approval_is_refused_for_another_phone_ref_remote_branch_or_root() {
    let h = host(held, pushed);
    let approved = with_accept(cmd(), &go(&h, OWNER, &cmd())["needsConfirm"]);
    assert_eq!(go(&h, "remote:b:1", &approved), json!({ "error": "denied" }));
    for (k, v) in [("root", "C:/x"), ("ref", "refs/heads/b"), ("remote", "other"), ("branch", "b"), ("setUpstream", "true")] {
        let mut c = approved.clone();
        c[k] = json!(v);
        assert_eq!(go(&h, OWNER, &c), json!({ "error": "denied" }), "{k}");
    }
    assert!(sent(&h, PUSH_PINNED).is_empty());
    if cfg!(windows) {
        let mut same = approved.clone();
        same["root"] = json!("c:\\R\\");
        assert_eq!(go(&h, OWNER, &same)["raw"]["ok"], true);
    }
    assert_eq!(go(&h, OWNER, &approved)["raw"]["ok"], true);
    let last = sent(&h, PUSH_PINNED).pop().unwrap();
    assert_eq!((last["head"].clone(), last["target"].clone(), sent(&h, PUSH_CHECK).len()), (json!("h1"), json!("t1"), 1));
    let moved = host(held, |_| json!({ "ok": false, "error": "stale" }));
    assert_eq!(go(&moved, OWNER, &approved)["needsConfirm"]["title"], "The branch or remote has changed");
}

#[test]
fn an_expired_or_used_code_gives_no_command_back() {
    let h = host(held, pushed);
    let approved = with_accept(cmd(), &go(&h, OWNER, &cmd())["needsConfirm"]);
    let (mut c, now) = (Confirms::default(), Instant::now());
    let cid = c.add(approved.clone(), now).unwrap();
    assert_eq!(c.take(&cid, now + CONFIRM_TTL + Duration::from_millis(1)), None);
    let cid = c.add(approved.clone(), now).unwrap();
    assert_eq!(c.take(&cid, now + CONFIRM_TTL - Duration::from_millis(1)), Some(approved));
    assert_eq!(c.take(&cid, now), None);
}

#[test]
fn a_stale_partial_or_failed_check_becomes_a_question_and_never_a_success() {
    let cases = [
        (json!({ "ok": false, "error": "stale" }), "The branch or remote has changed", "Nothing was pushed"),
        (json!({ "ok": false, "error": "secrets", "hits": [], "scanError": "partial", "scanned": 200 }), "Secret check did not finish", "newest 200 commits"),
        (json!({ "ok": false, "error": "secrets", "hits": [], "scanError": "timeout" }), "Secret check did not finish", "took too long"),
        (json!({ "ok": false, "error": "secrets", "hits": [], "scanError": "failed" }), "Secret check did not finish", "check failed"),
        (json!({ "ok": false, "error": "failed" }), "Push did not finish: git reported an error", "main → origin/main"),
        (Value::Null, "", ""),
    ];
    for (raw, title, detail) in cases {
        let h = host(move |_| raw.clone(), pushed);
        let env = go(&h, OWNER, &cmd());
        assert!(sent(&h, PUSH_PINNED).is_empty());
        if title.is_empty() {
            assert_eq!(outcome(&env)["error"], "denied");
            continue;
        }
        assert_eq!(env["needsConfirm"]["title"], title);
        assert!(env["needsConfirm"]["detail"].as_str().unwrap().contains(detail), "{env}");
        assert!(outcome(&env).get("ok").is_none());
    }
}

#[test]
fn a_git_error_is_masked_and_a_denied_push_stays_denied() {
    let h = host(clean, |_| json!({ "ok": false, "error": "remote-rejected", "detail": concat!("token=gh", "p_A1b2C3d4E5f6G7h8I9j0K1l2M3n4O5p6 found") }));
    let env = go(&h, OWNER, &cmd());
    assert_eq!((env["needsConfirm"]["title"].as_str(), env["needsConfirm"]["ok"].as_str()), (Some("Push did not finish: the remote refused it"), Some("Try again")));
    assert!(!env.to_string().contains("A1b2C3d4"), "{env}");
    let h = host(clean, |_| json!({ "ok": false, "error": "denied" }));
    assert_eq!(outcome(&go(&h, OWNER, &cmd()))["error"], "denied");
    let vi = words::unfinished(true, true, cmd().as_object().unwrap(), "non-ff", "");
    assert_eq!((vi["title"].as_str(), vi["ok"].as_str(), vi["cancel"].as_str()), (Some("Push chưa xong: remote có commit mới hơn"), Some("Thử lại"), Some("Đóng")));
}

#[test]
fn a_commit_whose_staged_files_keep_changing_is_asked_about_and_one_change_is_checked_again() {
    let commit = json!({ "t": "git.commit", "root": "C:/r", "message": "m" });
    let h = host(clean, |_| json!({ "ok": false, "error": "stale" }));
    assert_eq!(go(&h, OWNER, &commit)["needsConfirm"]["title"], "The staged files changed");
    assert_eq!((sent(&h, COMMIT_CHECK).len(), sent(&h, COMMIT_PINNED).len()), (TRIES, TRIES));
    let n = AtomicUsize::new(0);
    let h = host(clean, move |_| if n.fetch_add(1, Ordering::SeqCst) == 0 { json!({ "ok": false, "error": "stale" }) } else { json!({ "ok": true, "hash": "c", "next": "x2" }) });
    assert_eq!(go(&h, OWNER, &commit), json!({ "raw": { "ok": true, "hash": "c" } }));
    assert_eq!(sent(&h, COMMIT_CHECK).iter().filter(|r| r["scan"] == true).count(), 2);
}

#[test]
fn the_memo_shares_a_running_job_keeps_a_success_and_drops_the_rest() {
    let memo = Arc::new(Memo::default());
    let runs = Arc::new(AtomicUsize::new(0));
    let jobs: Vec<_> = (0..4)
        .map(|_| {
            let (memo, runs) = (memo.clone(), runs.clone());
            std::thread::spawn(move || {
                memo.run("k", || Some("after".into()), || {
                    runs.fetch_add(1, Ordering::SeqCst);
                    std::thread::sleep(Duration::from_millis(300));
                    (json!({ "raw": 1 }), Some("after".into()))
                })
            })
        })
        .collect();
    assert!(jobs.into_iter().all(|j| j.join().unwrap() == json!({ "raw": 1 })));
    assert_eq!(runs.load(Ordering::SeqCst), 1);
    assert_eq!(memo.run("k", || Some("moved".into()), || (json!(2), None)), json!(2));
    assert_eq!(memo.run("k", || Some("after".into()), || (json!(3), None)), json!(3));
    let shared = memo.clone();
    let crash = std::thread::spawn(move || shared.run("k", || None, || panic!("job")));
    assert!(crash.join().is_err());
    assert_eq!(memo.run("k", || None, || (json!(4), None)), json!(4));
}

#[test]
fn the_question_names_places_and_kinds_but_no_matched_text_and_fits_the_event() {
    let long = format!("{}/config.env", "deep/".repeat(60));
    let hits: Vec<Value> = (1..=9).map(|i| hit(&long, 1_000_000 + i)).collect();
    for (vi, title, more) in [(false, "9 possible secrets", "and 6 more"), (true, "Có thể có 9 secret", "và 6 chỗ khác")] {
        let req = cmd().as_object().cloned().unwrap();
        let needs = words::blocked(vi, true, &req, &json!({ "hits": hits, "truncated": true }));
        let event = ask_event("c", "r", &needs);
        assert_eq!(event["title"], title);
        assert_eq!(event["detail"], needs["detail"]);
        let detail = event["detail"].as_str().unwrap();
        assert!(detail.contains(more) && detail.contains("config.env:1000001 ("), "{detail}");
        assert!(!event.to_string().contains("ghp_") && !event.to_string().contains('•'), "{event}");
    }
    let plain = "src/GeneratedPluginRegistrant0123456789AbcdefXyz.java";
    for (path, want) in [(plain, "…neratedPluginRegistrant0123456789AbcdefXyz.java:1"), (concat!("k/gh", "p_A1b2C3d4E5f6G7h8I9j0K1l2M3n4O5p6"), "k/••••:1")] {
        let named = words::blocked(false, false, &Map::new(), &json!({ "hits": [hit(path, 1)] }));
        assert!(named["detail"].as_str().unwrap().contains(want), "{named}");
    }
}

#[test]
fn a_waiting_caller_does_not_inherit_a_refusal_meant_for_another_phone() {
    let memo = Arc::new(Memo::default());
    let (started, ready) = std::sync::mpsc::channel();
    let first = {
        let memo = memo.clone();
        std::thread::spawn(move || {
            memo.run("k", || None, || {
                started.send(()).unwrap();
                std::thread::sleep(Duration::from_millis(300));
                (json!({ "error": "denied" }), None)
            })
        })
    };
    ready.recv().unwrap();
    let second = memo.run("k", || None, || (json!({ "raw": { "ok": true } }), None));
    assert_eq!(first.join().unwrap(), json!({ "error": "denied" }));
    assert_eq!(second, json!({ "raw": { "ok": true } }));
}
