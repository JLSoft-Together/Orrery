use super::w8_support;

use gpui::{AppContext, Modifiers, TestAppContext, px, size};
use orrery_win::features::worktree::data::{self, Removal, WtRow};
use orrery_win::features::worktree::{MergeMode, Note, WorktreeView, removal_note};
use orrery_win::vm::channels::ChannelError;
use serde_json::{Value, json};
use std::sync::Arc;
use w8_support::{Script, install};

const ROOT: &str = "/r/app";

fn row(path: &str, branch: &str, clean: Option<bool>, eligible: bool, reasons: &[&str]) -> Value {
    json!({ "root": ROOT, "path": path, "branch": branch, "base": "main", "mergedInto": null, "clean": clean,
        "lastCommit": { "sha": "abc", "at": 1.0, "subject": "Work" }, "lastSession": null, "idleDays": 20.0, "eligible": eligible, "reasons": reasons })
}

fn wt(commands: &[&str]) -> Arc<Script> {
    let hub = Script::new();
    let commands: Vec<String> = commands.iter().map(|c| (*c).to_owned()).collect();
    hub.when(move |ch, a| match (ch, a["op"].as_str(), a["phase"].as_str()) {
        ("ccm:wt-sweep", Some("scan"), _) => Some(json!({ "ok": true, "idleDays": 14.0, "repos": [{ "root": ROOT, "base": "main", "worktrees": [
            row("/r/app-wt/done", "done", Some(true), true, &[]),
            row("/r/app-wt/wip", "wip", Some(false), false, &["dirty"]),
            row("/r/app-wt/ahead", "ahead", Some(true), false, &["notMerged"]) ] }] })),
        ("ccm:wt-compare", _, _) => {
            let ahead = if a["branch"] == "ahead" { 3 } else { 0 };
            Some(json!({ "ok": true, "base": "main", "branch": a["branch"], "ahead": ahead, "behind": 0, "files": 2, "added": 5, "removed": 1, "merged": false }))
        }
        ("ccm:wt-cleanup", _, Some("check")) => Some(json!({ "ok": true, "path": "/r/app-wt/done", "cleanup": commands })),
        ("ccm:wt-cleanup", _, Some("run")) => Some(json!({ "ok": true, "ran": 1, "path": "/r/app-wt/done" })),
        ("ccm:wt-sweep", Some("remove"), _) => Some(json!({ "ok": true, "results": a["paths"].as_array().unwrap().iter().map(|p| json!({ "path": p, "removed": true, "branch": "done" })).collect::<Vec<_>>(), "skipped": [] })),
        ("ccm:wt-merge", _, _) => Some(json!({ "ok": true, "mode": a["mode"], "hash": "deadbeefcafe" })),
        _ => None,
    });
    hub
}

fn mount(cx: &mut TestAppContext, hub: &Arc<Script>) -> gpui::Entity<WorktreeView> {
    install(cx, hub.clone());
    let view = cx.new(|cx| WorktreeView::new(ROOT.into(), cx));
    cx.run_until_parked();
    view
}

#[test]
fn scan_rows_gate_remove_on_clean_and_eligible() {
    let rows = data::parse_scan(Ok(json!({ "ok": true, "repos": [{ "root": ROOT, "worktrees": [
        row("/a", "a", Some(true), true, &[]), row("/b", "b", Some(false), true, &[]), row("/c", "c", None, true, &["unknown"]), row("/d", "d", Some(true), false, &["recent"]) ] }] }))).unwrap();
    assert_eq!(rows.len(), 4);
    assert_eq!(data::eligible_paths(&rows), ["/a"]);
    assert!(!rows[1].can_remove());
    assert!(!rows[2].can_remove());
    assert!(!rows[3].can_remove());
    assert_eq!(WtRow { path: "/x/y".into(), ..WtRow::default() }.name(), "y");
    assert!(data::parse_scan(Err(ChannelError::Offline)).is_err());
    assert_eq!(data::parse_scan(Ok(json!({ "ok": true, "repos": [] }))).unwrap().len(), 0);
}

#[test]
fn removal_notes_report_what_happened() {
    assert_eq!(removal_note(Removal { removed: 2, ..Removal::default() }), Some(Note::Removed(2)));
    let blocked = Removal { removed: 0, skipped: vec![("/a".into(), vec!["dirty".into()])], failed: vec![("/b".into(), "changed".into())] };
    assert_eq!(removal_note(blocked), Some(Note::Skipped(vec!["dirty".into(), "changed".into()])));
    assert_eq!(removal_note(Removal::default()), None);
}

#[gpui::test]
fn opening_scans_the_repo_and_compares_each_branch(cx: &mut TestAppContext) {
    let hub = wt(&[]);
    let view = mount(cx, &hub);
    assert_eq!(hub.ops("ccm:wt-sweep"), ["scan"]);
    assert_eq!(hub.of("ccm:wt-sweep")[0]["roots"], json!([ROOT]));
    assert_eq!(hub.of("ccm:wt-compare").len(), 3);
    view.read_with(cx, |v, _| {
        assert_eq!(v.rows().len(), 3);
        assert_eq!(v.compare_of("/r/app-wt/ahead").map(|c| c.ahead), Some(Some(3)));
        assert!(!v.hidden());
    });
}

#[gpui::test]
fn a_repo_without_linked_worktrees_stays_hidden(cx: &mut TestAppContext) {
    let hub = Script::new();
    hub.when(|ch, _| (ch == "ccm:wt-sweep").then(|| json!({ "ok": true, "repos": [], "idleDays": 14.0 })));
    let view = mount(cx, &hub);
    view.read_with(cx, |v, _| assert!(v.hidden()));
}

#[gpui::test]
fn removing_a_dirty_worktree_sends_nothing(cx: &mut TestAppContext) {
    let hub = wt(&[]);
    let view = mount(cx, &hub);
    hub.clear();
    view.update(cx, |v, cx| v.remove("/r/app-wt/wip", cx));
    view.update(cx, |v, cx| v.remove("/r/app-wt/ahead", cx));
    cx.run_until_parked();
    assert!(hub.of("ccm:wt-cleanup").is_empty());
    assert!(hub.of("ccm:wt-sweep").is_empty());
}

#[gpui::test]
fn removing_a_clean_merged_worktree_checks_then_removes_it_once(cx: &mut TestAppContext) {
    let hub = wt(&[]);
    let view = mount(cx, &hub);
    hub.clear();
    view.update(cx, |v, cx| {
        v.remove("/r/app-wt/done", cx);
        v.remove("/r/app-wt/done", cx);
    });
    cx.run_until_parked();
    assert_eq!(hub.ops("ccm:wt-cleanup"), ["check"]);
    let removes: Vec<Value> = hub.of("ccm:wt-sweep").into_iter().filter(|a| a["op"] == "remove").collect();
    assert_eq!(removes.len(), 1);
    assert_eq!(removes[0]["paths"], json!(["/r/app-wt/done"]));
    view.read_with(cx, |v, _| assert!(matches!(v.note(), Some(Note::Removed(1))) && v.busy().is_none()));
}

fn removals(hub: &Script) -> usize {
    hub.of("ccm:wt-sweep").iter().filter(|a| a["op"] == "remove").count()
}

#[gpui::test]
fn cleanup_commands_are_shown_first_then_run_before_the_removal(cx: &mut TestAppContext) {
    let hub = wt(&["pnpm clean"]);
    let view = mount(cx, &hub);
    hub.clear();
    view.update(cx, |v, cx| v.remove("/r/app-wt/done", cx));
    cx.run_until_parked();
    assert_eq!((hub.ops("ccm:wt-cleanup"), removals(&hub)), (vec!["check".to_owned()], 0));
    view.read_with(cx, |v, _| assert!(v.busy().is_none() && v.offer().is_some_and(|o| o.items[0].commands == ["pnpm clean"])));
    view.update(cx, |v, cx| v.cancel_cleanup(cx));
    cx.run_until_parked();
    assert_eq!((hub.ops("ccm:wt-cleanup").len(), removals(&hub)), (1, 0));
    view.update(cx, |v, cx| v.sweep(cx));
    cx.run_until_parked();
    view.update(cx, |v, cx| v.confirm_cleanup(cx));
    cx.run_until_parked();
    assert_eq!((hub.ops("ccm:wt-cleanup"), removals(&hub)), (["check", "check", "check", "run"].map(str::to_owned).to_vec(), 1));
    view.read_with(cx, |v, _| assert!(matches!(v.note(), Some(Note::Removed(1))) && v.offer().is_none()));
}

#[gpui::test]
fn a_failed_cancelled_or_changed_cleanup_removes_nothing(cx: &mut TestAppContext) {
    for code in ["cleanup-failed", "cancelled", "changed"] {
        let hub = wt(&["pnpm clean"]);
        let view = mount(cx, &hub);
        view.update(cx, |v, cx| v.remove("/r/app-wt/done", cx));
        cx.run_until_parked();
        hub.when(move |ch, a| match (ch, a["phase"].as_str()) {
            ("ccm:wt-cleanup", Some("run")) => Some(json!({ "ok": false, "error": code, "detail": "exit 1" })),
            ("ccm:wt-cleanup", Some("check")) if code == "changed" => Some(json!({ "ok": true, "cleanup": ["rm -rf other"] })),
            _ => None,
        });
        hub.clear();
        view.update(cx, |v, cx| v.confirm_cleanup(cx));
        cx.run_until_parked();
        assert_eq!(removals(&hub), 0, "{code}");
        assert_eq!(hub.ops("ccm:wt-cleanup").contains(&"run".to_owned()), code != "changed");
        view.read_with(cx, |v, _| {
            assert!(v.busy().is_none() && v.offer().is_none());
            match v.note() {
                Some(Note::Cleanup { path, error }) => assert_eq!((path.as_str(), error.code.as_str()), ("/r/app-wt/done", code)),
                other => assert!(code == "cancelled" && other.is_none(), "{code} {other:?}"),
            }
        });
    }
}

#[gpui::test]
fn a_cancelled_removal_is_silent(cx: &mut TestAppContext) {
    let hub = wt(&[]);
    hub.when(|ch, a| (ch == "ccm:wt-sweep" && a["op"] == "remove").then(|| json!({ "ok": false, "error": "cancelled" })));
    let view = mount(cx, &hub);
    view.update(cx, |v, cx| v.remove("/r/app-wt/done", cx));
    cx.run_until_parked();
    view.read_with(cx, |v, _| assert!(v.note().is_none() && v.busy().is_none()));
}

#[gpui::test]
fn sweep_removes_only_the_eligible_clean_worktrees(cx: &mut TestAppContext) {
    let hub = wt(&[]);
    let view = mount(cx, &hub);
    hub.clear();
    view.update(cx, |v, cx| v.sweep(cx));
    cx.run_until_parked();
    let removes: Vec<Value> = hub.of("ccm:wt-sweep").into_iter().filter(|a| a["op"] == "remove").collect();
    assert_eq!(removes.len(), 1);
    assert_eq!(removes[0]["paths"], json!(["/r/app-wt/done"]));
}

#[gpui::test]
fn merge_needs_commits_ahead_and_passes_the_mode(cx: &mut TestAppContext) {
    let hub = wt(&[]);
    let view = mount(cx, &hub);
    hub.clear();
    view.update(cx, |v, cx| v.merge("/r/app-wt/done", MergeMode::Ff, cx));
    cx.run_until_parked();
    assert!(hub.of("ccm:wt-merge").is_empty());
    view.update(cx, |v, cx| v.merge("/r/app-wt/ahead", MergeMode::Squash, cx));
    cx.run_until_parked();
    let sent = hub.of("ccm:wt-merge");
    assert_eq!(sent.len(), 1);
    assert_eq!((sent[0]["branch"].as_str(), sent[0]["mode"].as_str(), sent[0]["dir"].as_str()), (Some("ahead"), Some("squash"), Some(ROOT)));
    view.read_with(cx, |v, _| assert!(matches!(v.note(), Some(Note::Merged { branch, .. }) if branch == "ahead")));
}

#[gpui::test]
fn a_dirty_main_checkout_shows_the_error_instead_of_merging(cx: &mut TestAppContext) {
    let hub = wt(&[]);
    hub.when(|ch, _| (ch == "ccm:wt-merge").then(|| json!({ "ok": false, "error": "dirty-base" })));
    let view = mount(cx, &hub);
    view.update(cx, |v, cx| v.merge("/r/app-wt/ahead", MergeMode::Ff, cx));
    cx.run_until_parked();
    view.read_with(cx, |v, _| assert!(matches!(v.note(), Some(Note::Failed(e)) if e.code == "dirty-base")));
}

#[gpui::test]
fn the_panel_lists_each_worktree_and_a_click_on_remove_of_a_dirty_one_does_nothing(cx: &mut TestAppContext) {
    let hub = wt(&[]);
    install(cx, hub.clone());
    let (view, vcx) = cx.add_window_view(|_, cx| WorktreeView::new(ROOT.into(), cx));
    vcx.simulate_resize(size(px(900.0), px(700.0)));
    vcx.run_until_parked();
    vcx.update(|window, _| window.refresh());
    let at = vcx.debug_bounds("w8-wt").expect("button drawn").center();
    vcx.simulate_click(at, Modifiers::none());
    vcx.run_until_parked();
    vcx.update(|window, _| window.refresh());
    vcx.run_until_parked();
    view.read_with(vcx, |v, _| assert!(v.is_open()));
    assert!(vcx.debug_bounds("w8-wt-remove-0").is_some());
    hub.clear();
    let dirty = vcx.debug_bounds("w8-wt-remove-1").expect("dirty row drawn").center();
    vcx.simulate_click(dirty, Modifiers::none());
    vcx.run_until_parked();
    assert!(hub.of("ccm:wt-cleanup").is_empty() && hub.of("ccm:wt-sweep").is_empty());
}

#[gpui::test]
fn the_core_refusing_at_removal_time_shows_why_and_changes_nothing_else(cx: &mut TestAppContext) {
    let hub = wt(&[]);
    hub.when(|ch, a| (ch == "ccm:wt-sweep" && a["op"] == "remove").then(|| json!({ "ok": false, "error": "nothing", "skipped": [{ "path": a["paths"][0], "reasons": ["open"] }] })));
    let view = mount(cx, &hub);
    view.update(cx, |v, cx| v.remove("/r/app-wt/done", cx));
    cx.run_until_parked();
    view.read_with(cx, |v, _| assert!(matches!(v.note(), Some(Note::Failed(e)) if e.code == "nothing") && v.busy().is_none()));
}

#[gpui::test]
fn open_panes_are_sent_as_busy_and_sessions_and_the_open_worktree_is_not_removable(cx: &mut TestAppContext) {
    let hub = wt(&[]);
    hub.when(|ch, a| {
        if ch != "ccm:wt-sweep" || a["op"] != "scan" {
            return None;
        }
        let open = a["busy"].as_array().is_some_and(|b| b.iter().any(|x| x == "/r/app-wt/done"));
        let r = if open { row("/r/app-wt/done", "done", Some(true), false, &["open"]) } else { row("/r/app-wt/done", "done", Some(true), true, &[]) };
        Some(json!({ "ok": true, "idleDays": 14.0, "repos": [{ "root": ROOT, "base": "main", "worktrees": [r] }] }))
    });
    let view = mount(cx, &hub);
    view.read_with(cx, |v, _| assert!(v.rows()[0].can_remove()));
    let act = data::Activity { busy: vec!["/r/app-wt/done".into()], sessions: vec![("/r/app-wt/done".into(), 5.0)] };
    view.update(cx, |v, cx| v.set_activity(std::rc::Rc::new(move |_| act.clone()), cx));
    cx.run_until_parked();
    let scan = hub.of("ccm:wt-sweep").into_iter().rfind(|a| a["op"] == "scan").unwrap();
    assert_eq!(scan["busy"], json!(["/r/app-wt/done"]));
    assert_eq!(scan["sessions"], json!([{ "cwd": "/r/app-wt/done", "at": 5.0 }]));
    hub.clear();
    view.update(cx, |v, cx| v.remove("/r/app-wt/done", cx));
    cx.run_until_parked();
    assert!(hub.of("ccm:wt-sweep").iter().all(|a| a["op"] != "remove"));
    view.read_with(cx, |v, _| assert!(!v.rows()[0].can_remove()));
}
