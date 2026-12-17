use super::rig::{ROOT, Rig, mount};
use gpui::TestAppContext;
use orrery_win::vm::git_log_sample::sample_hash;
use orrery_win::vm::git_remote;
use orrery_win::vm::prefs_store;
use serde_json::{Value, json};
use std::cell::Cell;
use std::rc::Rc;
use std::time::Duration;

fn open<'a>(cx: &'a mut TestAppContext) -> Rig<'a> {
    let mut r = mount(cx);
    r.focus_ref("r:refs/heads/feat/a");
    r.act(|v, window, cx| v.open_push(window, cx));
    r.settle();
    assert!(r.read(|v, _| v.push_form().is_some_and(|f| f.can_push())));
    r
}

fn pushed(r: &Rig) -> Vec<Value> {
    r.hub.of(git_remote::PUSH)
}

#[gpui::test]
fn push_sends_exactly_the_shown_preview_once(cx: &mut TestAppContext) {
    let mut r = open(cx);
    assert_eq!(r.hub.of(git_remote::PUSH_PREVIEW)[0], json!({ "root": ROOT, "ref": "refs/heads/feat/a" }));
    r.keys("enter");
    assert!(pushed(&r).is_empty());
    r.cx.simulate_input("2");
    r.draw();
    assert!(!r.read(|v, _| v.push_form().is_some_and(|f| f.can_push())));
    r.act(|v, _, cx| v.submit_push(cx));
    assert!(pushed(&r).is_empty());
    r.settle();
    assert_eq!(r.hub.of(git_remote::PUSH_PREVIEW).last(), Some(&json!({ "root": ROOT, "ref": "refs/heads/feat/a", "remote": "origin", "branch": "feat/a2" })));
    r.keys("shift-tab shift-tab enter");
    assert_eq!(pushed(&r), [json!({ "root": ROOT, "ref": "refs/heads/feat/a", "remote": "origin", "branch": "feat/a2", "setUpstream": true, "scan": true, "head": sample_hash(0) })]);
    assert!(r.read(|v, _| v.push_form().is_none()));
    assert_eq!(r.notice(), Some(("Pushed origin/feat/a2.".into(), false)));
}

#[gpui::test]
fn typing_waits_before_asking_for_a_preview(cx: &mut TestAppContext) {
    let mut r = open(cx);
    let before = r.hub.of(git_remote::PUSH_PREVIEW).len();
    for c in ["x", "y", "z"] {
        r.cx.simulate_input(c);
        r.cx.executor().advance_clock(Duration::from_millis(100));
        r.cx.run_until_parked();
    }
    assert_eq!(r.hub.of(git_remote::PUSH_PREVIEW).len(), before);
    r.settle();
    assert_eq!(r.hub.of(git_remote::PUSH_PREVIEW).len(), before + 1);
    r.cx.simulate_input(" bad");
    r.settle();
    assert_eq!(r.hub.of(git_remote::PUSH_PREVIEW).len(), before + 1);
    assert!(r.read(|v, _| v.push_form().is_some_and(|f| f.problem().is_some() && !f.can_push())));
}

#[gpui::test]
fn a_refused_push_stays_open_reloads_the_preview_and_is_not_repeated(cx: &mut TestAppContext) {
    let mut r = open(cx);
    r.hub.reply(git_remote::PUSH, json!({ "ok": false, "error": "non-ff", "detail": "[rejected]" }));
    let before = r.hub.of(git_remote::PUSH_PREVIEW).len();
    r.act(|v, _, cx| v.submit_push(cx));
    r.settle();
    r.settle();
    assert_eq!(pushed(&r).len(), 1);
    assert_eq!(r.hub.of(git_remote::PUSH_PREVIEW).len(), before + 1);
    assert_eq!(r.read(|v, _| v.push_form().and_then(|f| f.failure.clone()).map(|e| e.code)), Some("non-ff".into()));
}

#[gpui::test]
fn secrets_stop_the_push_and_only_push_anyway_skips_the_check(cx: &mut TestAppContext) {
    let mut r = open(cx);
    r.hub.reply(git_remote::PUSH, json!({ "ok": false, "error": "secrets", "hits": [{ "path": "a.env", "line": 3, "kind": "aws", "masked": "masked-value" }] }));
    r.act(|v, _, cx| v.submit_push(cx));
    r.settle();
    let stop = r.read(|v, _| v.push_form().and_then(|f| f.blocked.clone())).expect("blocked");
    assert_eq!(stop.spots, [git_remote::SecretSpot { path: "a.env".into(), line: 3, kind: "aws".into() }]);
    r.keys("enter");
    assert!(r.read(|v, _| v.push_form().is_some_and(|f| f.blocked.is_none())));
    assert_eq!(pushed(&r).len(), 1);
    r.keys("enter");
    assert_eq!(pushed(&r).len(), 2);
    r.hub.reply(git_remote::PUSH, json!({ "ok": true }));
    r.keys("tab enter");
    let scans: Vec<bool> = pushed(&r).iter().map(|p| p["scan"] == true).collect();
    assert_eq!(scans, [true, true, false]);
    assert!(r.read(|v, _| v.push_form().is_none()));
}

#[gpui::test]
fn the_scan_flag_follows_the_setting(cx: &mut TestAppContext) {
    let mut r = open(cx);
    r.act(|_, _, cx| prefs_store::update(cx, |p| p.secret_guard = false));
    r.act(|v, _, cx| v.submit_push(cx));
    r.settle();
    assert_eq!(pushed(&r)[0]["scan"], false);
}

#[gpui::test]
fn escape_closes_and_the_focus_goes_back(cx: &mut TestAppContext) {
    let mut r = mount(cx);
    r.focus_ref("r:refs/heads/feat/a");
    r.keys("tab tab tab tab down down down enter");
    assert!(r.read(|v, _| v.push_form().is_some()));
    r.keys("tab tab tab tab tab tab tab tab tab tab tab");
    r.keys("escape");
    assert!(r.read(|v, _| v.push_form().is_none()));
    assert!(pushed(&r).is_empty());
    r.keys("enter");
    assert!(r.read(|v, _| v.push_form().is_some()));
}

#[gpui::test]
fn accounts_are_picked_per_repo_and_manage_leaves_the_dialog(cx: &mut TestAppContext) {
    let mut r = open(cx);
    let gh = r.read(|v, _| v.push_form().map(|f| f.gh.clone())).expect("form");
    assert_eq!((gh.accounts.len(), gh.repo.map(|g| g.access)), (2, Some("read".into())));
    r.act(|v, _, cx| v.load_account(Some("2".into()), cx));
    r.settle();
    assert_eq!(r.hub.of(git_remote::REPO_ACCOUNT_SET), [json!({ "root": ROOT, "choice": "2" })]);
    let opened = Rc::new(Cell::new(0));
    let seen = opened.clone();
    r.act(|v, _, cx| {
        v.set_manage_accounts(Rc::new(move |_| seen.set(seen.get() + 1)));
        v.manage_accounts(cx);
    });
    r.settle();
    assert_eq!(opened.get(), 1);
    assert!(r.read(|v, _| v.push_form().is_none()) && pushed(&r).is_empty());
}

#[gpui::test]
fn a_change_on_disk_refreshes_the_open_preview(cx: &mut TestAppContext) {
    let mut r = open(cx);
    let before = r.hub.of(git_remote::PUSH_PREVIEW).len();
    r.watcher.fire();
    r.settle();
    assert_eq!(r.hub.of(git_remote::PUSH_PREVIEW).len(), before + 1);
}

#[gpui::test]
fn new_branch_checks_the_name_live_and_enter_creates(cx: &mut TestAppContext) {
    let mut r = mount(cx);
    r.act(|v, window, cx| v.open_new_branch(window, cx));
    r.settle();
    assert_eq!(r.read(|v, _| v.branch_form().map(|f| f.base.clone())), Some(sample_hash(0)));
    r.keys("enter");
    r.cx.simulate_input("a..b");
    r.keys("enter");
    assert!(r.hub.of(git_remote::BRANCH_CREATE).is_empty());
    r.keys("escape");
    assert!(r.read(|v, _| v.branch_form().is_none()));
    r.focus_ref("r:refs/heads/feat/a");
    r.act(|v, window, cx| v.open_new_branch(window, cx));
    r.settle();
    r.hub.reply(git_remote::BRANCH_CREATE, json!({ "ok": false, "error": "exists" }));
    r.cx.simulate_input("topic");
    r.keys("enter");
    assert_eq!(r.read(|v, _| v.branch_form().and_then(|f| f.failure.clone()).map(|e| e.code)), Some("exists".into()));
    r.hub.reply(git_remote::BRANCH_CREATE, json!({ "ok": true }));
    r.keys("tab space");
    r.act(|v, _, cx| v.create_branch(cx));
    r.settle();
    assert_eq!(r.hub.of(git_remote::BRANCH_CREATE).last(), Some(&json!({ "root": ROOT, "name": "topic", "base": "refs/heads/feat/a", "checkout": false })));
    assert_eq!(r.notice(), Some(("Created topic.".into(), false)));
}
