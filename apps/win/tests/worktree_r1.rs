use super::w8_support;

use gpui::{AppContext, Modifiers, TestAppContext, px, size};
use orrery_win::features::worktree::ops::{self, Kind};
use orrery_win::features::worktree::{Busy, Note, WorktreeView};
use orrery_win::vm::fetch::Fetch;
use orrery_win::vm::git::GitSource;
use orrery_win::vm::git_sample::SampleGitSource;
use parking_lot::Mutex;
use serde_json::{Value, json};
use std::sync::Arc;
use w8_support::{Script, install};

const ROOT: &str = "/r/app";

fn row(path: &str, branch: &str) -> Value {
    json!({ "root": ROOT, "path": path, "branch": branch, "base": "main", "mergedInto": null, "clean": true,
        "lastCommit": { "sha": "abc", "at": 1.0, "subject": "Work" }, "lastSession": null, "idleDays": 20.0, "eligible": false, "reasons": ["notMerged"] })
}

struct Wt {
    hub: Arc<Script>,
    config: Arc<Mutex<Value>>,
}

fn wt() -> Wt {
    let hub = Script::new();
    let config = Arc::new(Mutex::new(json!({ "ok": true, "exists": false, "path": "/r/app/.orrery/worktree.json", "copy": null, "setup": [], "cleanup": [], "errors": [], "setupApproved": false, "cleanupApproved": false, "suggest": [".env"] })));
    let c = config.clone();
    hub.when(move |ch, a| match (ch, a["op"].as_str()) {
        ("ccm:wt-sweep", Some("scan")) => Some(json!({ "ok": true, "idleDays": 14.0, "repos": [{ "root": ROOT, "base": "main", "worktrees": [row("/r/app-wt/ahead", "ahead"), row("/r/app-wt/side", "side")] }] })),
        ("ccm:wt-compare", _) => Some(json!({ "ok": true, "base": "main", "branch": a["branch"], "ahead": 2, "behind": 0, "files": 2, "added": 5, "removed": 1, "merged": false })),
        ("ccm:wt-diff", _) => Some(json!({ "ok": true, "a": a["a"], "b": a["b"], "truncated": false, "files": [
            { "path": "src/a.rs", "status": "M", "added": 4, "removed": 1, "binary": false },
            { "path": "img.png", "status": "A", "added": 0, "removed": 0, "binary": true } ] })),
        ("ccm:wt-config", _) => Some(c.lock().clone()),
        ("ccm:wt-suggest", _) => {
            let mut v = c.lock();
            v["exists"] = json!(true);
            v["setup"] = json!(["pnpm install"]);
            Some(json!({ "ok": true, "path": "/r/app/.orrery/worktree.json", "existed": false }))
        }
        ("ccm:wt-approve", _) => {
            let mut v = c.lock();
            v["setupApproved"] = json!(true);
            Some(json!({ "ok": true, "commands": ["pnpm install"] }))
        }
        _ => None,
    });
    Wt { hub, config }
}

fn mount(cx: &mut TestAppContext, w: &Wt) -> (gpui::Entity<WorktreeView>, Arc<SampleGitSource>) {
    install(cx, w.hub.clone());
    let git = Arc::new(SampleGitSource::default());
    let view = cx.new(|cx| WorktreeView::new(ROOT.into(), cx));
    let g: Arc<dyn GitSource> = git.clone();
    view.update(cx, |v, _| v.set_git(g));
    cx.run_until_parked();
    (view, git)
}

#[test]
fn diff_replies_parse_files_and_unknown_status_reads_as_changed() {
    let b = ops::parse_diff(Ok(json!({ "ok": true, "truncated": true, "files": [{ "path": "a", "status": "R", "added": 1, "removed": 2, "binary": false }] }))).unwrap();
    assert!(b.truncated && b.files[0].removed == 2);
    assert_eq!(ops::status_key("A"), "w8.wt.file.added");
    assert_eq!(ops::status_key("zzz"), "w8.wt.file.modified");
    assert_eq!(ops::parse_diff(Ok(json!({ "ok": false, "error": "denied" }))).unwrap_err().code, "denied");
    assert_eq!(ops::diff_args(ROOT, "main", "x")[0], json!({ "dir": ROOT, "a": "main", "b": "x" }));
}

#[test]
fn new_worktrees_go_next_to_the_repo_and_need_a_valid_branch() {
    assert_eq!(ops::new_path("/r/app", "feat/login").as_deref(), Some("/r/app-wt/feat-login"));
    assert_eq!(ops::new_path("/r/app", "bad name"), None);
    assert_eq!(ops::new_path("/r/app", "  "), None);
}

#[gpui::test]
fn files_between_base_and_branch_load_once_and_toggle(cx: &mut TestAppContext) {
    let w = wt();
    let (view, _) = mount(cx, &w);
    w.hub.clear();
    view.update(cx, |v, cx| v.toggle_files("/r/app-wt/ahead", cx));
    cx.run_until_parked();
    let sent = w.hub.of("ccm:wt-diff");
    assert_eq!(sent.len(), 1);
    assert_eq!((sent[0]["dir"].as_str(), sent[0]["a"].as_str(), sent[0]["b"].as_str()), (Some(ROOT), Some("main"), Some("ahead")));
    view.read_with(cx, |v, _| assert_eq!(v.expanded(), Some("/r/app-wt/ahead")));
    view.update(cx, |v, cx| v.toggle_files("/r/app-wt/ahead", cx));
    view.read_with(cx, |v, _| assert!(v.expanded().is_none()));
    view.update(cx, |v, cx| v.toggle_files("/missing", cx));
    cx.run_until_parked();
    assert_eq!(w.hub.of("ccm:wt-diff").len(), 1);
}

#[gpui::test]
fn the_setup_file_is_read_suggested_then_approved_each_with_one_request(cx: &mut TestAppContext) {
    let w = wt();
    let (view, _) = mount(cx, &w);
    view.update(cx, |v, cx| v.toggle_config(cx));
    cx.run_until_parked();
    view.read_with(cx, |v, _| assert!(matches!(v.config(), Some(Fetch::Ready(c)) if !c.exists)));
    view.update(cx, |v, cx| v.approve(Kind::Setup, cx));
    cx.run_until_parked();
    assert!(w.hub.of("ccm:wt-approve").is_empty());
    w.hub.clear();
    view.update(cx, |v, cx| {
        v.suggest(cx);
        v.suggest(cx);
    });
    cx.run_until_parked();
    assert_eq!(w.hub.of("ccm:wt-suggest").len(), 1);
    assert_eq!(w.hub.of("ccm:wt-suggest")[0]["dir"], ROOT);
    view.read_with(cx, |v, _| {
        assert!(matches!(v.note(), Some(Note::Suggested { existed: false, .. })));
        assert!(matches!(v.config(), Some(Fetch::Ready(c)) if c.exists && c.pending(Kind::Setup)));
    });
    view.update(cx, |v, cx| {
        v.approve(Kind::Setup, cx);
        v.approve(Kind::Setup, cx);
    });
    cx.run_until_parked();
    let asked = w.hub.of("ccm:wt-approve");
    assert_eq!(asked.len(), 1);
    assert_eq!((asked[0]["dir"].as_str(), asked[0]["kind"].as_str()), (Some(ROOT), Some("setup")));
    view.read_with(cx, |v, _| {
        assert!(matches!(v.note(), Some(Note::Approved(1))));
        assert!(matches!(v.config(), Some(Fetch::Ready(c)) if !c.pending(Kind::Setup)));
        assert!(v.busy().is_none());
    });
    view.update(cx, |v, cx| v.approve(Kind::Setup, cx));
    cx.run_until_parked();
    assert_eq!(w.hub.of("ccm:wt-approve").len(), 1);
    assert_eq!(*w.config.lock().get("setupApproved").unwrap(), json!(true));
}

#[gpui::test]
fn a_cancelled_approval_or_suggestion_changes_nothing(cx: &mut TestAppContext) {
    let w = wt();
    w.hub.when(|ch, _| (ch == "ccm:wt-suggest" || ch == "ccm:wt-approve").then(|| json!({ "ok": false, "error": "cancelled" })));
    let (view, _) = mount(cx, &w);
    view.update(cx, |v, cx| v.toggle_config(cx));
    cx.run_until_parked();
    view.update(cx, |v, cx| v.suggest(cx));
    cx.run_until_parked();
    view.read_with(cx, |v, _| assert!(v.note().is_none() && v.busy().is_none()));
}

#[gpui::test]
fn a_new_worktree_is_one_git_add_then_a_rescan_and_the_name_is_checked(cx: &mut TestAppContext) {
    let w = wt();
    let (view, git) = mount(cx, &w);
    view.update(cx, |v, cx| v.open_create(cx));
    let input = view.read_with(cx, |v, _| v.creating_input()).expect("input");
    input.update(cx, |i, cx| i.set_text("bad name", cx));
    view.read_with(cx, |v, cx| assert!(!v.can_create(cx)));
    view.update(cx, |v, cx| v.create_worktree(cx));
    cx.run_until_parked();
    assert!(git.log().iter().all(|l| !l.starts_with("worktree add")));
    input.update(cx, |i, cx| i.set_text("feat/login", cx));
    view.read_with(cx, |v, cx| assert!(v.can_create(cx)));
    w.hub.clear();
    view.update(cx, |v, cx| {
        v.create_worktree(cx);
        v.create_worktree(cx);
    });
    assert_eq!(view.read_with(cx, |v, _| v.busy().cloned()), Some(Busy::Create));
    cx.run_until_parked();
    let adds: Vec<String> = git.log().into_iter().filter(|l| l.starts_with("worktree add")).collect();
    assert_eq!(adds, ["worktree add /r/app-wt/feat-login feat/login"]);
    assert!(w.hub.of("ccm:wt-sweep").iter().any(|a| a["op"] == "scan"));
    view.read_with(cx, |v, _| {
        assert!(matches!(v.note(), Some(Note::Created { branch }) if branch == "feat/login"));
        assert!(v.creating_input().is_none() && v.busy().is_none());
    });
}

#[gpui::test]
fn a_new_worktree_opened_from_a_worktree_sits_next_to_the_main_checkout(cx: &mut TestAppContext) {
    let w = wt();
    install(cx, w.hub.clone());
    let view = cx.new(|cx| WorktreeView::new("/r/app-wt/side".into(), cx));
    view.update(cx, |v, cx| {
        v.set_git(Arc::new(SampleGitSource::default()));
        v.open_create(cx);
    });
    cx.run_until_parked();
    let input = view.read_with(cx, |v, _| v.creating_input()).unwrap();
    input.update(cx, |i, cx| i.set_text("feat/x", cx));
    view.read_with(cx, |v, cx| assert_eq!(v.new_path(cx).as_deref(), Some("/r/app-wt/feat-x")));
}

#[gpui::test]
fn a_refused_git_add_keeps_the_input_and_shows_the_reason(cx: &mut TestAppContext) {
    let w = wt();
    install(cx, w.hub.clone());
    let view = cx.new(|cx| WorktreeView::new(ROOT.into(), cx));
    view.update(cx, |v, cx| {
        v.set_git(Arc::new(orrery_win::vm::git::UnavailableGitSource));
        v.open_create(cx);
    });
    cx.run_until_parked();
    let input = view.read_with(cx, |v, _| v.creating_input()).unwrap();
    input.update(cx, |i, cx| i.set_text("feat/x", cx));
    view.update(cx, |v, cx| v.create_worktree(cx));
    cx.run_until_parked();
    view.read_with(cx, |v, _| {
        assert!(matches!(v.note(), Some(Note::Failed(e)) if e.code == "failed"));
        assert!(v.creating_input().is_some() && v.busy().is_none());
    });
}

#[gpui::test]
fn escape_closes_the_panel_and_its_open_pieces(cx: &mut TestAppContext) {
    let w = wt();
    install(cx, w.hub.clone());
    let (view, vcx) = cx.add_window_view(|_, cx| WorktreeView::new(ROOT.into(), cx));
    vcx.simulate_resize(size(px(900.0), px(700.0)));
    vcx.run_until_parked();
    vcx.update(|window, _| window.refresh());
    let at = vcx.debug_bounds("w8-wt").expect("button").center();
    vcx.simulate_click(at, Modifiers::none());
    vcx.run_until_parked();
    vcx.update(|window, _| window.refresh());
    let plus = vcx.debug_bounds("w8-wt-new").expect("new button").center();
    vcx.simulate_click(plus, Modifiers::none());
    vcx.run_until_parked();
    view.read_with(vcx, |v, _| assert!(v.is_open() && v.creating_input().is_some()));
    vcx.simulate_keystrokes("escape");
    view.read_with(vcx, |v, _| assert!(!v.is_open() && v.creating_input().is_none()));
}
