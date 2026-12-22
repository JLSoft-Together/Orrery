use super::w8_support;

use gpui::{AppContext, Modifiers, TestAppContext, px, size};
use orrery_win::features::gitremote::data::{self, CiState, MergeGate, MergeMethod, Pr, Throttle, Tab};
use orrery_win::features::gitremote::{GitRemoteView, Note};
use orrery_win::vm::channels::ChannelError;
use serde_json::{Value, json};
use std::time::{Duration, Instant};
use w8_support::{Script, install};

const ROOT: &str = "/r/app";
const SHA: &str = "0123456789abcdef0123456789abcdef01234567";

fn pr_json(draft: bool, mergeable: Value, state: &str) -> Value {
    json!({ "number": 12, "title": "Add thing", "url": "https://github.com/o/r/pull/12", "state": state, "draft": draft, "head": "feat/a", "headSha": SHA, "base": "main", "mergeable": mergeable, "mergeableState": "clean" })
}

fn gh(draft: bool, mergeable: Value, ci: &'static str) -> std::sync::Arc<Script> {
    let hub = Script::new();
    hub.when(move |ch, a| match (ch, a["op"].as_str()) {
        ("ccm:gh-pr", Some("find")) => Some(json!({ "ok": true, "pr": pr_json(draft, mergeable.clone(), "open") })),
        ("ccm:gh-pr", Some("merge")) => Some(json!({ "ok": true, "merged": true, "sha": SHA, "branchDeleted": true })),
        ("ccm:gh-ci", Some("status")) => Some(json!({ "ok": true, "state": ci, "sha": SHA, "runs": [
            { "name": "build", "state": "success", "url": "https://github.com/o/r/actions/runs/1", "jobId": 1 },
            { "name": "lint", "state": ci, "url": "http://evil.example/x", "jobId": 2 } ] })),
        ("ccm:gh-issues", Some("list")) => Some(json!({ "ok": true, "issues": [
            { "number": 3, "title": "Crash on start", "labels": ["bug"], "url": "https://github.com/o/r/issues/3", "author": "ada", "updatedAt": "2026-12-01T00:00:00Z" } ] })),
        ("ccm:gh-issues", Some("view")) => Some(json!({ "ok": true, "issue": { "number": 3, "title": "Crash on start", "body": "line1\nline2", "cut": false, "labels": ["bug"], "state": "OPEN", "url": "https://github.com/o/r/issues/3" } })),
        _ => None,
    });
    hub
}

fn pr(draft: bool, mergeable: Option<bool>, state: &str, ms: Option<&str>) -> Pr {
    Pr { number: 1, state: state.into(), draft, mergeable, mergeable_state: ms.map(str::to_owned), ..Pr::default() }
}

#[test]
fn merge_gate_decides_from_state_draft_and_mergeability() {
    assert_eq!(data::merge_gate(&pr(false, Some(true), "open", Some("clean"))), MergeGate::Ready);
    assert_eq!(data::merge_gate(&pr(true, Some(true), "open", None)), MergeGate::Draft);
    assert_eq!(data::merge_gate(&pr(false, Some(true), "closed", None)), MergeGate::Closed);
    assert_eq!(data::merge_gate(&pr(false, Some(false), "open", Some("dirty"))), MergeGate::Conflicts);
    assert_eq!(data::merge_gate(&pr(false, None, "open", None)), MergeGate::Checking);
    assert_eq!(data::merge_gate(&pr(false, Some(true), "open", Some("blocked"))), MergeGate::Blocked);
    assert_eq!(data::merge_gate(&pr(false, Some(true), "OPEN", Some("unstable"))), MergeGate::Ready);
}

#[test]
fn replies_parse_into_typed_values_and_unsafe_links_are_dropped() {
    let none = data::parse_pr(Ok(json!({ "ok": true, "pr": null })));
    assert_eq!(none, Ok(None));
    let bad = data::parse_pr(Ok(json!({ "ok": false, "error": "gh.noAccount" })));
    assert_eq!(bad.unwrap_err().code, "gh.noAccount");
    let down = data::parse_pr(Err(ChannelError::Offline));
    assert_eq!(down.unwrap_err().code, "unavailable");
    let ci = data::parse_ci(Ok(json!({ "ok": true, "state": "failure", "sha": "abc", "runs": [
        { "name": "a", "state": "failure", "url": "https://x/y" }, { "name": "b", "state": "weird", "url": "javascript:1" } ] }))).unwrap();
    assert_eq!(ci.state, CiState::Failure);
    assert_eq!(ci.runs[0].url.as_deref(), Some("https://x/y"));
    assert_eq!(ci.runs[1].state, CiState::None);
    assert_eq!(ci.runs[1].url, None);
    let merged = data::parse_merge(Ok(json!({ "ok": true, "merged": true, "sha": "s", "branchDeleted": false, "deleteError": { "ok": false, "error": "gh.forkHead" } }))).unwrap();
    assert!(merged.merged && !merged.branch_deleted && merged.delete_error.as_deref() == Some("gh.forkHead"));
}

#[test]
fn ci_refresh_is_throttled_to_one_a_minute() {
    let t0 = Instant::now();
    let mut clock = Throttle::default();
    assert!(clock.due(t0, data::CI_MIN));
    clock.mark(t0);
    assert!(!clock.due(t0 + Duration::from_secs(59), data::CI_MIN));
    assert!(clock.due(t0 + Duration::from_secs(60), data::CI_MIN));
    clock.reset();
    assert!(clock.due(t0, data::CI_MIN));
}

#[gpui::test]
fn a_branch_loads_its_pr_then_the_ci_of_the_head_commit_and_repeats_are_throttled(cx: &mut TestAppContext) {
    let hub = gh(false, json!(true), "success");
    install(cx, hub.clone());
    let view = cx.new(|_| GitRemoteView::new(ROOT.into()));
    view.update(cx, |v, cx| v.set_branch(Some("feat/a".into()), cx));
    cx.run_until_parked();
    assert_eq!(hub.ops("ccm:gh-pr"), ["find"]);
    assert_eq!(hub.of("ccm:gh-pr")[0]["head"], "feat/a");
    assert_eq!(hub.of("ccm:gh-ci")[0]["sha"], SHA);
    view.read_with(cx, |v, _| {
        assert_eq!(v.pr().map(|p| p.number), Some(12));
        assert_eq!(v.ci().map(|c| c.state), Some(CiState::Success));
    });
    view.update(cx, |v, cx| v.set_branch(Some("feat/a".into()), cx));
    view.update(cx, |v, cx| v.refresh_if_due(cx));
    cx.run_until_parked();
    assert_eq!(hub.ops("ccm:gh-pr"), ["find"]);
    view.update(cx, |v, cx| v.set_branch(Some("feat/b".into()), cx));
    cx.run_until_parked();
    assert_eq!(hub.ops("ccm:gh-pr").len(), 2);
}

#[gpui::test]
fn a_repo_that_is_not_on_github_stays_quiet(cx: &mut TestAppContext) {
    let hub = Script::new();
    hub.when(|ch, _| (ch == "ccm:gh-pr").then(|| json!({ "ok": false, "error": "gh.notGithub" })));
    install(cx, hub.clone());
    let (view, vcx) = cx.add_window_view(|_, _| GitRemoteView::new(ROOT.into()));
    view.update(vcx, |v, cx| v.set_branch(Some("main".into()), cx));
    vcx.run_until_parked();
    vcx.simulate_resize(size(px(600.0), px(200.0)));
    view.read_with(vcx, |v, _| assert!(v.pr().is_none()));
    assert!(vcx.debug_bounds("w8-pr").is_none());
    assert!(hub.of("ccm:gh-ci").is_empty());
}

#[gpui::test]
fn merge_needs_a_ready_pr_and_sends_one_request_with_the_chosen_method(cx: &mut TestAppContext) {
    let hub = gh(false, json!(true), "success");
    install(cx, hub.clone());
    let view = cx.new(|_| GitRemoteView::new(ROOT.into()));
    view.update(cx, |v, cx| v.set_branch(Some("feat/a".into()), cx));
    cx.run_until_parked();
    view.update(cx, |v, cx| {
        v.set_method(MergeMethod::Rebase, cx);
        v.merge(cx);
        v.merge(cx);
    });
    cx.run_until_parked();
    let sent = hub.of("ccm:gh-pr").into_iter().filter(|a| a["op"] == "merge").collect::<Vec<_>>();
    assert_eq!(sent.len(), 1);
    assert_eq!(sent[0]["method"], "rebase");
    assert_eq!(sent[0]["number"], 12);
    assert_eq!(sent[0]["sha"], SHA);
    assert_eq!(sent[0]["deleteBranch"], true);
    view.read_with(cx, |v, _| assert!(matches!(v.note(), Some(Note::Merged { branch_kept: false, .. }))));
}

#[gpui::test]
fn a_draft_or_conflicting_pr_never_sends_a_merge(cx: &mut TestAppContext) {
    for (draft, mergeable) in [(true, json!(true)), (false, json!(false)), (false, Value::Null)] {
        let hub = gh(draft, mergeable, "success");
        install(cx, hub.clone());
        let view = cx.new(|_| GitRemoteView::new(ROOT.into()));
        view.update(cx, |v, cx| v.set_branch(Some("feat/a".into()), cx));
        cx.run_until_parked();
        view.update(cx, |v, cx| v.merge(cx));
        cx.run_until_parked();
        assert!(hub.ops("ccm:gh-pr").iter().all(|o| o != "merge"));
        view.read_with(cx, |v, _| assert!(!v.can_merge()));
    }
}

#[gpui::test]
fn a_cancelled_merge_is_silent_and_a_failed_one_shows_the_code(cx: &mut TestAppContext) {
    let hub = gh(false, json!(true), "success");
    hub.when(|ch, a| (ch == "ccm:gh-pr" && a["op"] == "merge").then(|| json!({ "ok": false, "error": "cancelled" })));
    install(cx, hub.clone());
    let view = cx.new(|_| GitRemoteView::new(ROOT.into()));
    view.update(cx, |v, cx| v.set_branch(Some("feat/a".into()), cx));
    cx.run_until_parked();
    view.update(cx, |v, cx| v.merge(cx));
    cx.run_until_parked();
    view.read_with(cx, |v, _| assert!(v.note().is_none() && v.can_merge()));
    hub.when(|ch, a| (ch == "ccm:gh-pr" && a["op"] == "merge").then(|| json!({ "ok": false, "error": "gh.notMergeable" })));
    view.update(cx, |v, cx| v.merge(cx));
    cx.run_until_parked();
    view.read_with(cx, |v, _| assert!(matches!(v.note(), Some(Note::Failed(e)) if e.code == "gh.notMergeable")));
}

#[gpui::test]
fn issues_load_on_demand_and_open_into_a_detail(cx: &mut TestAppContext) {
    let hub = gh(false, json!(true), "success");
    install(cx, hub.clone());
    let view = cx.new(|_| GitRemoteView::new(ROOT.into()));
    view.update(cx, |v, cx| v.toggle(Tab::Issues, cx));
    cx.run_until_parked();
    assert_eq!(hub.ops("ccm:gh-issues"), ["list"]);
    view.read_with(cx, |v, _| assert_eq!(v.open_tab(), Some(Tab::Issues)));
    view.update(cx, |v, cx| v.open_issue(3, cx));
    cx.run_until_parked();
    assert_eq!(hub.of("ccm:gh-issues")[1]["number"], 3);
    view.update(cx, |v, cx| v.toggle(Tab::Issues, cx));
    view.update(cx, |v, cx| v.toggle(Tab::Issues, cx));
    cx.run_until_parked();
    assert_eq!(hub.ops("ccm:gh-issues").len(), 2);
}

#[gpui::test]
fn the_panel_draws_pr_ci_and_merge_controls(cx: &mut TestAppContext) {
    let hub = gh(false, json!(true), "failure");
    install(cx, hub.clone());
    let (view, vcx) = cx.add_window_view(|_, _| GitRemoteView::new(ROOT.into()));
    vcx.simulate_resize(size(px(900.0), px(700.0)));
    view.update(vcx, |v, cx| v.set_branch(Some("feat/a".into()), cx));
    vcx.run_until_parked();
    vcx.update(|window, _| window.refresh());
    vcx.run_until_parked();
    assert!(vcx.debug_bounds("w8-ci").is_some() || vcx.debug_bounds("w8-pr").is_some());
    let at = vcx.debug_bounds("w8-pr").expect("pr chip drawn").center();
    vcx.simulate_click(at, Modifiers::none());
    vcx.run_until_parked();
    view.read_with(vcx, |v, _| assert_eq!(v.open_tab(), Some(Tab::Pr)));
}

#[gpui::test]
fn a_pane_that_was_not_drawn_skips_the_timed_refresh(cx: &mut TestAppContext) {
    let hub = gh(false, json!(true), "success");
    install(cx, hub.clone());
    let (view, vcx) = cx.add_window_view(|_, _| GitRemoteView::new(ROOT.into()));
    view.update(vcx, |v, cx| v.set_branch(Some("feat/a".into()), cx));
    vcx.run_until_parked();
    vcx.update(|window, _| window.refresh());
    vcx.run_until_parked();
    view.update(vcx, |v, cx| {
        v.expire();
        v.refresh_if_due(cx);
    });
    vcx.run_until_parked();
    assert_eq!(hub.ops("ccm:gh-pr").len(), 2);
    view.update(vcx, |v, cx| {
        v.expire();
        v.refresh_if_due(cx);
    });
    assert_eq!(hub.ops("ccm:gh-pr").len(), 2);
}
