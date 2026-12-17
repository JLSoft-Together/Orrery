use super::rig::{Rig, mount};
use gpui::{KeyDownEvent, Keystroke, Modifiers, TestAppContext};
use orrery_win::vm::git_log_sample::sample_hash;
use orrery_win::vm::git_remote;
use serde_json::{Value, json};

fn opened<'a>(cx: &'a mut TestAppContext, head: &str) -> Rig<'a> {
    let mut r = mount(cx);
    r.hub.reply("head", json!(head));
    r.focus_ref("r:refs/heads/feat/a");
    r.act(|v, window, cx| v.open_push(window, cx));
    r.settle();
    assert!(r.read(|v, _| v.push_form().is_some_and(|f| f.can_push())));
    r
}

fn secrets() -> Value {
    json!({ "ok": false, "error": "secrets", "hits": [{ "path": "a.env", "line": 3, "kind": "aws", "masked": "masked-value" }] })
}

fn blocked<'a>(cx: &'a mut TestAppContext, head: &str) -> Rig<'a> {
    let mut r = opened(cx, head);
    r.hub.reply(git_remote::PUSH, secrets());
    r.act(|v, _, cx| v.submit_push(cx));
    r.settle();
    assert!(is_blocked(&mut r));
    r
}

fn is_blocked(r: &mut Rig) -> bool {
    r.read(|v, _| v.push_form().is_some_and(|f| f.blocked.is_some()))
}

fn can_push(r: &mut Rig) -> bool {
    r.read(|v, _| v.push_form().is_some_and(|f| f.can_push()))
}

fn failure(r: &mut Rig) -> Option<String> {
    r.read(|v, _| v.push_form().and_then(|f| f.failure.clone()).map(|e| e.code))
}

fn pushed(r: &Rig) -> Vec<Value> {
    r.hub.of(git_remote::PUSH)
}

fn previews(r: &Rig) -> usize {
    r.hub.of(git_remote::PUSH_PREVIEW).len()
}

fn choices(r: &Rig) -> Vec<String> {
    r.hub.of(git_remote::REPO_ACCOUNT_SET).iter().map(|v| v["choice"].as_str().unwrap_or_default().to_owned()).collect()
}

fn hold_enter(r: &mut Rig) {
    for _ in 0..4 {
        r.cx.simulate_event(KeyDownEvent { keystroke: Keystroke::parse("enter").expect("key"), is_held: true, prefer_character_input: false });
        r.settle();
    }
}

#[gpui::test]
fn both_pushes_carry_the_head_of_the_shown_preview(cx: &mut TestAppContext) {
    let mut r = blocked(cx, &sample_hash(0));
    r.act(|v, _, cx| v.submit_push_anyway(cx));
    r.settle();
    let sent: Vec<(Value, Value)> = pushed(&r).iter().map(|p| (p["head"].clone(), p["scan"].clone())).collect();
    assert_eq!(sent, [(json!(sample_hash(0)), json!(true)), (json!(sample_hash(0)), json!(false))]);
}

#[gpui::test]
fn a_new_commit_behind_the_secret_warning_never_replaces_the_reviewed_head(cx: &mut TestAppContext) {
    let mut r = blocked(cx, &sample_hash(0));
    let before = previews(&r);
    r.hub.reply("head", json!(sample_hash(7)));
    r.watcher.fire();
    r.settle();
    assert_eq!(previews(&r), before);
    r.act(|v, _, cx| v.submit_push_anyway(cx));
    r.settle();
    assert_eq!(pushed(&r)[1]["head"], sample_hash(0));
}

#[gpui::test]
fn going_back_from_the_warning_loads_what_was_missed(cx: &mut TestAppContext) {
    let mut r = blocked(cx, &sample_hash(0));
    let before = previews(&r);
    r.hub.reply("head", json!(sample_hash(7)));
    r.act(|v, _, cx| v.back_from_secrets(cx));
    assert!(!can_push(&mut r));
    r.settle();
    assert_eq!(previews(&r), before + 1);
    r.act(|v, _, cx| v.submit_push(cx));
    r.settle();
    assert_eq!((&pushed(&r)[1]["head"], &pushed(&r)[1]["scan"]), (&json!(sample_hash(7)), &json!(true)));
}

#[gpui::test]
fn a_stale_push_reloads_waits_for_the_user_and_scans_again(cx: &mut TestAppContext) {
    let mut r = blocked(cx, &sample_hash(0));
    r.hub.reply(git_remote::PUSH, json!({ "ok": false, "error": "stale" }));
    r.hub.reply("head", json!(sample_hash(7)));
    let before = previews(&r);
    r.act(|v, _, cx| v.submit_push_anyway(cx));
    r.settle();
    r.settle();
    assert_eq!((pushed(&r).len(), previews(&r)), (2, before + 1));
    assert_eq!(failure(&mut r).as_deref(), Some("stale"));
    assert!(!is_blocked(&mut r) && can_push(&mut r));
    r.act(|v, _, cx| v.submit_push_anyway(cx));
    r.act(|v, _, cx| v.submit_push(cx));
    r.settle();
    assert_eq!(pushed(&r).len(), 3);
    assert_eq!((&pushed(&r)[2]["head"], &pushed(&r)[2]["scan"]), (&json!(sample_hash(7)), &json!(true)));
}

#[gpui::test]
fn without_a_head_the_check_cannot_be_skipped_and_the_warning_stays(cx: &mut TestAppContext) {
    let mut r = blocked(cx, "");
    assert!(pushed(&r)[0].get("head").is_none());
    r.act(|v, _, cx| v.submit_push_anyway(cx));
    r.settle();
    assert_eq!(pushed(&r).len(), 1);
    assert!(is_blocked(&mut r));
}

#[gpui::test]
fn push_waits_for_the_picked_account_even_in_a_reopened_dialog(cx: &mut TestAppContext) {
    let mut r = opened(cx, &sample_hash(0));
    r.act(|v, window, cx| {
        v.load_account(Some("2".into()), cx);
        assert!(!v.push_form().is_some_and(|f| f.can_push()));
        v.submit_push(cx);
        v.close_push(cx);
        v.open_push(window, cx);
        assert!(v.push_form().is_some_and(|f| f.saving));
    });
    r.settle();
    assert!(pushed(&r).is_empty());
    assert!(can_push(&mut r));
    assert_eq!(choices(&r), ["2"]);
}

#[gpui::test(iterations = 12)]
fn the_last_picked_account_wins(cx: &mut TestAppContext) {
    let mut r = opened(cx, &sample_hash(0));
    r.act(|v, _, cx| {
        v.load_account(Some("2".into()), cx);
        v.load_account(Some("1".into()), cx);
        v.load_account(Some("system".into()), cx);
    });
    r.settle();
    assert_eq!(choices(&r).last().map(String::as_str), Some("system"));
    assert_eq!(choices(&r), ["2", "system"]);
    assert!(can_push(&mut r));
}

#[gpui::test]
fn an_account_that_was_not_saved_says_so_and_keeps_the_old_one(cx: &mut TestAppContext) {
    let mut r = opened(cx, &sample_hash(0));
    r.hub.reply(git_remote::REPO_ACCOUNT_SET, json!(false));
    r.act(|v, _, cx| v.load_account(Some("2".into()), cx));
    r.settle();
    assert_eq!(failure(&mut r).as_deref(), Some("account"));
    assert_eq!(r.read(|v, _| v.push_form().and_then(|f| f.gh.repo.clone()).map(|g| g.choice)), Some("auto".into()));
    assert!(can_push(&mut r));
}

#[gpui::test]
fn a_bad_name_typed_before_the_first_preview_is_named_and_can_be_fixed(cx: &mut TestAppContext) {
    let mut r = mount(cx);
    r.focus_ref("r:refs/heads/feat/a");
    r.act(|v, window, cx| {
        v.open_push(window, cx);
        v.type_push_branch("a..b", cx);
    });
    r.settle();
    assert!(r.read(|v, _| v.push_form().is_some_and(|f| f.problem().is_some() && !f.loading)));
    r.act(|v, _, cx| v.type_push_branch("good", cx));
    r.settle();
    assert_eq!(r.read(|v, _| v.push_form().map(|f| (f.branch.clone(), f.can_push()))), Some(("good".into(), true)));
    assert_eq!(r.hub.of(git_remote::PUSH_PREVIEW).last().map(|a| a["branch"].clone()), Some(json!("good")));
}

#[gpui::test]
fn a_held_enter_pushes_once_and_leaves_the_warning_alone(cx: &mut TestAppContext) {
    let mut r = opened(cx, &sample_hash(0));
    r.hub.reply(git_remote::PUSH, secrets());
    r.keys("shift-tab shift-tab enter");
    assert_eq!(pushed(&r).len(), 1);
    hold_enter(&mut r);
    assert_eq!(pushed(&r).len(), 1);
    assert!(is_blocked(&mut r));
    r.keys("tab");
    hold_enter(&mut r);
    assert_eq!(pushed(&r).len(), 1);
    r.hub.reply(git_remote::PUSH, json!({ "ok": true }));
    r.keys("enter");
    assert_eq!(pushed(&r).len(), 2);
}

#[gpui::test]
fn a_push_without_its_upstream_closes_and_says_so(cx: &mut TestAppContext) {
    let mut r = opened(cx, &sample_hash(0));
    r.hub.reply(git_remote::PUSH, json!({ "ok": true, "detail": "could not lock config file" }));
    r.act(|v, _, cx| v.submit_push(cx));
    r.settle();
    assert!(r.read(|v, _| v.push_form().is_none()));
    assert_eq!(r.notice(), Some(("Pushed origin/feat/a, but the upstream could not be set.".into(), false)));
}

#[gpui::test]
fn a_real_click_on_push_sends_the_shown_preview(cx: &mut TestAppContext) {
    let mut r = opened(cx, &sample_hash(0));
    let at = r.cx.debug_bounds("log-push-go").expect("push button").center();
    r.cx.simulate_click(at, Modifiers::none());
    r.settle();
    assert_eq!(pushed(&r).len(), 1);
    assert_eq!(pushed(&r)[0]["head"], sample_hash(0));
    assert!(r.read(|v, _| v.push_form().is_none()));
}
