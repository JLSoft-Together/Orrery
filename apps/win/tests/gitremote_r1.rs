use super::w8_support;

use gpui::{AppContext, Modifiers, TestAppContext, px, size};
use orrery_win::vm::ci_board::{self as board, BoardCi, CiBoard};
use orrery_win::features::gitremote::data::{CiState, Fetch};
use orrery_win::features::gitremote::ops::{self, Bases};
use orrery_win::features::gitremote::{GitRemoteView, Note};
use parking_lot::Mutex;
use serde_json::{Value, json};
use std::sync::Arc;
use w8_support::{Script, install};

const ROOT: &str = "/r/app";
const SHA: &str = "0123456789abcdef0123456789abcdef01234567";

fn pr_json(state: &str) -> Value {
    json!({ "number": 7, "title": "Add thing", "url": "https://github.com/o/r/pull/7", "state": state, "draft": false, "head": "feat/add-thing", "headSha": SHA, "base": "main", "mergeable": true, "mergeableState": "clean" })
}

struct Gh {
    hub: Arc<Script>,
    pr: Arc<Mutex<Option<Value>>>,
    ci: Arc<Mutex<&'static str>>,
    closed: Arc<Mutex<Option<Value>>>,
}

fn gh(initial_pr: Option<Value>, ci: &'static str) -> Gh {
    let hub = Script::new();
    let pr = Arc::new(Mutex::new(initial_pr));
    let ci_state = Arc::new(Mutex::new(ci));
    let closed = Arc::new(Mutex::new(None));
    let (p, c, cl) = (pr.clone(), ci_state.clone(), closed.clone());
    hub.when(move |ch, a| match (ch, a["op"].as_str()) {
        ("ccm:gh-pr", Some("find")) if a["closed"] == true => Some(json!({ "ok": true, "pr": cl.lock().clone() })),
        ("ccm:gh-pr", Some("find")) => Some(json!({ "ok": true, "pr": p.lock().clone() })),
        ("ccm:gh-pr", Some("base")) => Some(json!({ "ok": true, "default": "main", "branches": ["develop", "main", "feat/add-thing", "release"] })),
        ("ccm:gh-pr", Some("create")) => {
            let made = pr_json("open");
            *p.lock() = Some(made.clone());
            Some(json!({ "ok": true, "pr": made, "watch": "added" }))
        }
        ("ccm:gh-pr", Some("deleteBranch")) => Some(json!({ "ok": true, "branchDeleted": true })),
        ("ccm:gh-ci", Some("status")) => {
            let s = *c.lock();
            Some(json!({ "ok": true, "state": s, "sha": SHA, "runs": [
                { "name": "build", "state": s, "url": "https://github.com/o/r/actions/runs/1", "jobId": 11 },
                { "name": "lint", "state": "success", "url": null, "jobId": null } ] }))
        }
        ("ccm:gh-ci", Some("log")) => Some(json!({ "ok": true, "lines": ["step one", "step two"], "cut": false })),
        ("ccm:gh-ci", Some("watch")) => Some(json!({ "ok": true, "watch": "added" })),
        ("ccm:gh-ci", Some("unwatch")) => Some(json!({ "ok": true, "removed": true })),
        _ => None,
    });
    Gh { hub, pr, ci: ci_state, closed }
}

fn mounted(cx: &mut TestAppContext, g: &Gh) -> gpui::Entity<GitRemoteView> {
    install(cx, g.hub.clone());
    let view = cx.new(|_| GitRemoteView::new(ROOT.into()));
    view.update(cx, |v, cx| v.set_branch(Some("feat/add-thing".into()), cx));
    cx.run_until_parked();
    view
}

#[test]
fn title_comes_from_the_branch_leaf() {
    assert_eq!(ops::title_from_branch("feat/add-login_form"), "Add login form");
    assert_eq!(ops::title_from_branch("main"), "Main");
    assert_eq!(ops::title_from_branch(""), "");
}

#[test]
fn base_choices_put_the_default_first_skip_the_head_and_stay_short() {
    let b = Bases { default: "main".into(), branches: vec!["develop".into(), "main".into(), "feat/x".into(), "a".into(), "b".into(), "c".into(), "d".into(), "e".into(), "f".into()] };
    let c = b.choices("feat/x");
    assert_eq!(c[0], "main");
    assert!(!c.contains(&"feat/x".to_owned()));
    assert_eq!(c.iter().filter(|x| *x == "main").count(), 1);
    assert_eq!(c.len(), ops::BASES_MAX);
    assert_eq!(b.first("main").as_deref(), Some("develop"));
}

#[test]
fn creating_needs_a_title_a_base_and_a_different_head() {
    assert!(ops::can_create("Add", Some("main"), "feat/a"));
    assert!(!ops::can_create("   ", Some("main"), "feat/a"));
    assert!(!ops::can_create("Add", None, "feat/a"));
    assert!(!ops::can_create("Add", Some("feat/a"), "feat/a"));
    assert!(!ops::can_create("Add", Some("main"), ""));
    let args = ops::create_args(ROOT, "main", "feat/a", &format!("  {}", "t".repeat(400)), "body");
    assert_eq!(args[0]["title"].as_str().unwrap().chars().count(), ops::TITLE_MAX);
    assert_eq!(args[0]["op"], "create");
}

#[test]
fn log_replies_keep_only_the_last_lines_and_say_so() {
    let lines: Vec<String> = (0..260).map(|i| format!("l{i}")).collect();
    let log = ops::parse_log(Ok(json!({ "ok": true, "lines": lines, "cut": false }))).unwrap();
    assert_eq!(log.lines.len(), ops::LOG_SHOWN);
    assert_eq!(log.lines.last().map(String::as_str), Some("l259"));
    assert!(log.cut);
    assert_eq!(ops::parse_log(Ok(json!({ "ok": false, "error": "gh.logGone" }))).unwrap_err().code, "gh.logGone");
}

#[gpui::test]
fn a_branch_without_a_pr_creates_one_with_a_single_request_and_loads_its_ci(cx: &mut TestAppContext) {
    let g = gh(None, "success");
    let view = mounted(cx, &g);
    view.read_with(cx, |v, _| assert!(v.pr().is_none() && v.can_open_create()));
    view.update(cx, |v, cx| v.open_create(cx));
    cx.run_until_parked();
    assert_eq!(g.hub.ops("ccm:gh-pr"), ["find", "find", "base"]);
    let (title, body) = view.read_with(cx, |v, _| {
        let f = v.create_form().expect("form open");
        assert_eq!(f.base(), Some("main"));
        f.inputs()
    });
    assert_eq!(title.read_with(cx, |t, _| t.text().to_owned()), "Add thing");
    body.update(cx, |t, cx| t.set_text("Does the thing", cx));
    title.update(cx, |t, cx| t.set_text("Add the thing", cx));
    view.update(cx, |v, cx| v.pick_base("develop", cx));
    g.hub.clear();
    view.update(cx, |v, cx| {
        v.create_pr(cx);
        v.create_pr(cx);
    });
    cx.run_until_parked();
    let sent = g.hub.of("ccm:gh-pr");
    assert_eq!(sent.len(), 1);
    assert_eq!((sent[0]["op"].as_str(), sent[0]["base"].as_str(), sent[0]["head"].as_str()), (Some("create"), Some("develop"), Some("feat/add-thing")));
    assert_eq!((sent[0]["title"].as_str(), sent[0]["body"].as_str()), (Some("Add the thing"), Some("Does the thing")));
    view.read_with(cx, |v, _| {
        assert!(v.create_form().is_none());
        assert_eq!(v.pr().map(|p| p.number), Some(7));
        assert_eq!(v.ci().map(|c| c.state), Some(CiState::Success));
    });
    assert_eq!(g.hub.of("ccm:gh-ci")[0]["sha"], SHA);
}

#[gpui::test]
fn an_empty_title_or_an_unknown_base_sends_nothing(cx: &mut TestAppContext) {
    let g = gh(None, "success");
    let view = mounted(cx, &g);
    view.update(cx, |v, cx| v.open_create(cx));
    cx.run_until_parked();
    let (title, _) = view.read_with(cx, |v, _| v.create_form().unwrap().inputs());
    title.update(cx, |t, cx| t.set_text("   ", cx));
    g.hub.clear();
    view.update(cx, |v, cx| v.create_pr(cx));
    view.update(cx, |v, cx| v.pick_base("nope", cx));
    cx.run_until_parked();
    assert!(g.hub.of("ccm:gh-pr").is_empty());
    view.read_with(cx, |v, _| assert_eq!(v.create_form().unwrap().base(), Some("main")));
}

#[gpui::test]
fn a_failed_create_keeps_the_form_with_the_reason(cx: &mut TestAppContext) {
    let g = gh(None, "success");
    g.hub.when(|ch, a| (ch == "ccm:gh-pr" && a["op"] == "create").then(|| json!({ "ok": false, "error": "gh.invalid", "detail": "No commits between main and feat" })));
    let view = mounted(cx, &g);
    view.update(cx, |v, cx| v.open_create(cx));
    cx.run_until_parked();
    view.update(cx, |v, cx| v.create_pr(cx));
    cx.run_until_parked();
    view.read_with(cx, |v, _| {
        let f = v.create_form().expect("form stays");
        assert!(!f.creating());
        assert_eq!(f.error().map(|e| e.code.as_str()), Some("gh.invalid"));
        assert!(v.pr().is_none());
    });
}

#[gpui::test]
fn a_branch_that_already_has_a_pr_cannot_open_the_form(cx: &mut TestAppContext) {
    let g = gh(Some(pr_json("open")), "success");
    let view = mounted(cx, &g);
    view.update(cx, |v, cx| v.open_create(cx));
    cx.run_until_parked();
    view.read_with(cx, |v, _| assert!(v.create_form().is_none()));
    assert!(g.hub.ops("ccm:gh-pr").iter().all(|o| o != "base"));
}

#[gpui::test]
fn the_job_log_is_requested_only_for_runs_that_have_a_job(cx: &mut TestAppContext) {
    let g = gh(Some(pr_json("open")), "failure");
    let view = mounted(cx, &g);
    view.update(cx, |v, cx| v.open_log(1, cx));
    cx.run_until_parked();
    assert!(g.hub.of("ccm:gh-ci").iter().all(|a| a["op"] != "log"));
    view.read_with(cx, |v, _| assert!(v.log_state().is_none()));
    view.update(cx, |v, cx| v.open_log(0, cx));
    cx.run_until_parked();
    let asked: Vec<Value> = g.hub.of("ccm:gh-ci").into_iter().filter(|a| a["op"] == "log").collect();
    assert_eq!(asked.len(), 1);
    assert_eq!(asked[0]["jobId"], 11);
    view.read_with(cx, |v, _| {
        let l = v.log_state().expect("log open");
        assert_eq!(l.job_id(), 11);
        assert!(matches!(l.log(), Fetch::Ready(x) if x.lines == ["step one", "step two"]));
    });
    view.update(cx, |v, cx| v.close_log(cx));
    view.read_with(cx, |v, _| assert!(v.log_state().is_none()));
}

#[gpui::test]
fn a_gone_log_shows_the_reason(cx: &mut TestAppContext) {
    let g = gh(Some(pr_json("open")), "failure");
    g.hub.when(|ch, a| (ch == "ccm:gh-ci" && a["op"] == "log").then(|| json!({ "ok": false, "error": "gh.logGone" })));
    let view = mounted(cx, &g);
    view.update(cx, |v, cx| v.open_log(0, cx));
    cx.run_until_parked();
    view.read_with(cx, |v, _| assert_eq!(v.log_state().and_then(|l| l.log().error()).map(|e| e.code.as_str()), Some("gh.logGone")));
}

#[gpui::test]
fn deleting_the_branch_needs_a_closed_pr_and_sends_one_request(cx: &mut TestAppContext) {
    let g = gh(Some(pr_json("open")), "success");
    let view = mounted(cx, &g);
    view.update(cx, |v, cx| v.delete_branch(cx));
    cx.run_until_parked();
    assert!(g.hub.ops("ccm:gh-pr").iter().all(|o| o != "deleteBranch"));
    *g.pr.lock() = Some(pr_json("closed"));
    view.update(cx, |v, cx| v.reload(cx));
    cx.run_until_parked();
    view.read_with(cx, |v, _| assert!(v.can_delete_branch()));
    g.hub.clear();
    view.update(cx, |v, cx| {
        v.delete_branch(cx);
        v.delete_branch(cx);
    });
    cx.run_until_parked();
    let sent = g.hub.of("ccm:gh-pr");
    assert_eq!(sent.len(), 1);
    assert_eq!((sent[0]["op"].as_str(), sent[0]["branch"].as_str()), (Some("deleteBranch"), Some("feat/add-thing")));
    view.read_with(cx, |v, _| assert!(matches!(v.note(), Some(Note::BranchDeleted(b)) if b == "feat/add-thing")));
}

#[gpui::test]
fn a_cancelled_branch_delete_is_silent(cx: &mut TestAppContext) {
    let g = gh(Some(pr_json("closed")), "success");
    g.hub.when(|ch, a| (ch == "ccm:gh-pr" && a["op"] == "deleteBranch").then(|| json!({ "ok": false, "error": "cancelled" })));
    let view = mounted(cx, &g);
    view.update(cx, |v, cx| v.delete_branch(cx));
    cx.run_until_parked();
    view.read_with(cx, |v, _| assert!(v.note().is_none() && v.can_delete_branch()));
}

#[gpui::test]
fn a_running_ci_is_watched_once_and_released_when_it_settles(cx: &mut TestAppContext) {
    let g = gh(Some(pr_json("open")), "pending");
    let view = mounted(cx, &g);
    assert_eq!(g.hub.ops("ccm:gh-ci"), ["status", "watch"]);
    assert_eq!(g.hub.of("ccm:gh-ci")[1]["pr"], 7);
    view.read_with(cx, |v, _| assert_eq!(v.watching(), Some(SHA)));
    view.update(cx, |v, cx| v.reload(cx));
    cx.run_until_parked();
    assert_eq!(g.hub.ops("ccm:gh-ci").iter().filter(|o| *o == "watch").count(), 1);
    *g.ci.lock() = "success";
    view.update(cx, |v, cx| v.reload(cx));
    cx.run_until_parked();
    assert_eq!(g.hub.ops("ccm:gh-ci").last().map(String::as_str), Some("unwatch"));
    view.read_with(cx, |v, _| assert!(v.watching().is_none()));
}

#[gpui::test]
fn a_settled_ci_is_never_watched_and_repeats_stay_throttled(cx: &mut TestAppContext) {
    let g = gh(Some(pr_json("open")), "success");
    let view = mounted(cx, &g);
    view.update(cx, |v, cx| v.set_branch(Some("feat/add-thing".into()), cx));
    view.update(cx, |v, cx| v.refresh_if_due(cx));
    cx.run_until_parked();
    assert_eq!(g.hub.ops("ccm:gh-ci"), ["status"]);
    assert_eq!(g.hub.ops("ccm:gh-pr"), ["find"]);
}

#[gpui::test]
fn the_board_remembers_ci_per_branch_for_the_rail(cx: &mut TestAppContext) {
    let g = gh(Some(pr_json("open")), "failure");
    let view = mounted(cx, &g);
    view.read_with(cx, |v, _| assert!(v.ci().is_some()));
    cx.update(|cx| {
        assert_eq!(board::state_of(cx, ROOT, "feat/add-thing"), Some(BoardCi::Failure));
        assert_eq!(board::state_of(cx, ROOT, "other"), None);
        board::record(cx, ROOT, "x", Some(BoardCi::Pending));
        assert_eq!(board::state_of(cx, ROOT, "x"), Some(BoardCi::Pending));
        board::record(cx, ROOT, "x", None);
        assert_eq!(board::state_of(cx, ROOT, "x"), None);
        assert!(cx.has_global::<CiBoard>());
    });
}

#[test]
fn worktree_row_keys_split_into_project_and_branch() {
    assert_eq!(board::worktree_key("w:local:/r/app#feat/a"), Some(("/r/app", "feat/a")));
    assert_eq!(board::worktree_key("w:m1:C:\\r\\app#b"), Some(("C:\\r\\app", "b")));
    assert_eq!(board::worktree_key("w:local:/r/app#"), None);
    assert_eq!(board::worktree_key("s:abc"), None);
}

#[gpui::test]
fn escape_closes_the_panel_and_drops_the_open_form(cx: &mut TestAppContext) {
    let g = gh(None, "success");
    install(cx, g.hub.clone());
    let (view, vcx) = cx.add_window_view(|_, _| GitRemoteView::new(ROOT.into()));
    view.update(vcx, |v, cx| v.set_branch(Some("feat/add-thing".into()), cx));
    vcx.run_until_parked();
    vcx.simulate_resize(size(px(900.0), px(700.0)));
    vcx.update(|window, _| window.refresh());
    let at = vcx.debug_bounds("w8-pr").expect("chip drawn").center();
    vcx.simulate_click(at, Modifiers::none());
    vcx.run_until_parked();
    vcx.update(|window, _| window.refresh());
    view.read_with(vcx, |v, _| assert!(v.open_tab().is_some()));
    let open = vcx.debug_bounds("w8-create-open").expect("create button drawn").center();
    vcx.simulate_click(open, Modifiers::none());
    vcx.run_until_parked();
    view.read_with(vcx, |v, _| assert!(v.create_form().is_some()));
    vcx.simulate_keystrokes("escape");
    view.read_with(vcx, |v, _| assert!(v.open_tab().is_none() && v.create_form().is_none()));
}

#[gpui::test]
fn a_cancelled_create_keeps_the_form_without_an_error(cx: &mut TestAppContext) {
    let g = gh(None, "success");
    g.hub.when(|ch, a| (ch == "ccm:gh-pr" && a["op"] == "create").then(|| json!({ "ok": false, "error": "cancelled" })));
    let view = mounted(cx, &g);
    view.update(cx, |v, cx| v.open_create(cx));
    cx.run_until_parked();
    view.update(cx, |v, cx| v.create_pr(cx));
    cx.run_until_parked();
    view.read_with(cx, |v, _| {
        let f = v.create_form().expect("form stays");
        assert!(!f.creating() && f.error().is_none());
    });
}

#[gpui::test]
fn a_branch_whose_pr_was_closed_outside_the_app_can_still_delete_its_branch(cx: &mut TestAppContext) {
    let g = gh(None, "success");
    *g.closed.lock() = Some(pr_json("merged"));
    let view = mounted(cx, &g);
    assert!(g.hub.of("ccm:gh-pr").iter().any(|a| a["op"] == "find" && a["closed"] == true));
    view.read_with(cx, |v, _| {
        assert!(v.pr().is_none() && v.can_open_create());
        assert_eq!(v.closed_pr().map(|p| p.number), Some(7));
        assert!(v.can_delete_branch());
    });
    g.hub.clear();
    view.update(cx, |v, cx| v.delete_branch(cx));
    cx.run_until_parked();
    let sent: Vec<Value> = g.hub.of("ccm:gh-pr").into_iter().filter(|a| a["op"] == "deleteBranch").collect();
    assert_eq!(sent.len(), 1);
    view.read_with(cx, |v, _| assert!(matches!(v.note(), Some(Note::BranchDeleted(_))) && !v.can_delete_branch()));
}

#[gpui::test]
fn a_branch_with_no_closed_pr_offers_no_delete(cx: &mut TestAppContext) {
    let g = gh(None, "success");
    let view = mounted(cx, &g);
    view.update(cx, |v, cx| v.delete_branch(cx));
    cx.run_until_parked();
    assert!(g.hub.of("ccm:gh-pr").iter().all(|a| a["op"] != "deleteBranch"));
    view.read_with(cx, |v, _| assert!(!v.can_delete_branch()));
}

#[gpui::test]
fn leaving_a_branch_with_a_watched_ci_releases_the_watch_first(cx: &mut TestAppContext) {
    let g = gh(Some(pr_json("open")), "pending");
    let view = mounted(cx, &g);
    assert!(g.hub.ops("ccm:gh-ci").contains(&"watch".to_owned()));
    g.hub.clear();
    view.update(cx, |v, cx| v.set_branch(Some("feat/other".into()), cx));
    cx.run_until_parked();
    let un: Vec<Value> = g.hub.of("ccm:gh-ci").into_iter().filter(|a| a["op"] == "unwatch").collect();
    assert_eq!(un.len(), 1);
    assert_eq!(un[0]["branch"], "feat/add-thing");
    view.read_with(cx, |v, _| assert!(v.watching().is_none() || v.watching() == Some(SHA)));
}
