use super::git_support::Repo;
use super::w8_support;

use gpui::{AppContext, TestAppContext};
use orrery_win::app::git_header::live_activity;
use orrery_win::features::worktree::{Note, WorktreeView};
use orrery_win::vm::dto::Terminal;
use orrery_win::vm::git_process::ProcessGitSource;
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use w8_support::{Script, install};

const ROOT: &str = "/r/app";

fn row() -> Value {
    json!({ "root": ROOT, "path": "/r/app-wt/done", "branch": "done", "base": "main", "mergedInto": null, "clean": true,
        "lastCommit": { "sha": "abc", "at": 1.0, "subject": "Work" }, "lastSession": null, "idleDays": 20.0, "eligible": true, "reasons": [] })
}

struct Flow {
    hub: Arc<Script>,
    ran: Arc<AtomicBool>,
}

fn flow(commands: &[&str], run_reply: Value) -> Flow {
    let hub = Script::new();
    let ran = Arc::new(AtomicBool::new(false));
    let commands: Vec<String> = commands.iter().map(|c| (*c).to_owned()).collect();
    let needs = !commands.is_empty();
    let seen = ran.clone();
    hub.when(move |ch, a| match (ch, a["op"].as_str(), a["phase"].as_str()) {
        ("ccm:wt-sweep", Some("scan"), _) => Some(json!({ "ok": true, "idleDays": 14.0, "repos": [{ "root": ROOT, "base": "main", "worktrees": [row()] }] })),
        ("ccm:wt-compare", _, _) => Some(json!({ "ok": true, "base": "main", "branch": "done", "ahead": 0, "behind": 0, "files": 0, "added": 0, "removed": 0, "merged": false })),
        ("ccm:wt-cleanup", _, Some("check")) => Some(json!({ "ok": true, "path": "/r/app-wt/done", "cleanup": commands })),
        ("ccm:wt-cleanup", _, Some("run")) => {
            seen.store(true, Ordering::SeqCst);
            Some(run_reply.clone())
        }
        _ => None,
    });
    let seen = ran.clone();
    hub.when(move |ch, a| {
        (ch == "ccm:wt-sweep" && a["op"] == "remove").then(|| {
            if needs && !seen.load(Ordering::SeqCst) {
                return json!({ "ok": false, "error": "before-cleanup" });
            }
            json!({ "ok": true, "results": [{ "path": a["paths"][0], "removed": true, "branch": "done" }], "skipped": [] })
        })
    });
    Flow { hub, ran }
}

fn mount(cx: &mut TestAppContext, hub: &Arc<Script>) -> gpui::Entity<WorktreeView> {
    install(cx, hub.clone());
    let view = cx.new(|cx| WorktreeView::new(ROOT.into(), cx));
    cx.run_until_parked();
    view
}

fn removes(hub: &Script) -> usize {
    hub.of("ccm:wt-sweep").iter().filter(|a| a["op"] == "remove").count()
}

#[gpui::test]
fn removal_runs_the_project_cleanup_in_the_worktree_before_removing_it(cx: &mut TestAppContext) {
    let f = flow(&["pnpm clean"], json!({ "ok": true, "ran": 1, "path": "/r/app-wt/done" }));
    let view = mount(cx, &f.hub);
    f.hub.clear();
    view.update(cx, |v, cx| v.remove("/r/app-wt/done", cx));
    cx.run_until_parked();
    assert_eq!(f.hub.ops("ccm:wt-cleanup"), ["check", "run"]);
    let asked = f.hub.of("ccm:wt-cleanup");
    assert_eq!((asked[0]["dir"].as_str(), asked[0]["branch"].as_str()), (Some(ROOT), Some("done")));
    assert!(f.ran.load(Ordering::SeqCst));
    assert_eq!(removes(&f.hub), 1);
    view.read_with(cx, |v, _| assert!(matches!(v.note(), Some(Note::Removed(1))) && v.busy().is_none()));
}

#[gpui::test]
fn removal_without_cleanup_commands_does_not_run_cleanup(cx: &mut TestAppContext) {
    let f = flow(&[], json!({ "ok": true, "ran": 0 }));
    let view = mount(cx, &f.hub);
    f.hub.clear();
    view.update(cx, |v, cx| v.remove("/r/app-wt/done", cx));
    cx.run_until_parked();
    assert_eq!(f.hub.ops("ccm:wt-cleanup"), ["check"]);
    assert_eq!(removes(&f.hub), 1);
}

#[gpui::test]
fn a_failing_cleanup_stops_the_removal_and_shows_the_command_output(cx: &mut TestAppContext) {
    let f = flow(&["pnpm clean"], json!({ "ok": false, "error": "cleanup-failed", "detail": "pnpm clean: boom", "ran": 0 }));
    let view = mount(cx, &f.hub);
    f.hub.clear();
    view.update(cx, |v, cx| v.remove("/r/app-wt/done", cx));
    cx.run_until_parked();
    assert_eq!(removes(&f.hub), 0);
    view.read_with(cx, |v, _| {
        assert!(matches!(v.note(), Some(Note::Failed(e)) if e.code == "cleanup-failed" && e.detail.as_deref() == Some("pnpm clean: boom")));
        assert!(v.busy().is_none());
    });
}

#[gpui::test]
fn declining_the_cleanup_confirm_is_silent_and_removes_nothing(cx: &mut TestAppContext) {
    let f = flow(&["pnpm clean"], json!({ "ok": false, "error": "cancelled" }));
    let view = mount(cx, &f.hub);
    f.hub.clear();
    view.update(cx, |v, cx| v.remove("/r/app-wt/done", cx));
    cx.run_until_parked();
    assert_eq!(removes(&f.hub), 0);
    view.read_with(cx, |v, _| assert!(v.note().is_none() && v.busy().is_none()));
}

#[gpui::test]
fn sweep_runs_cleanup_for_each_worktree_first(cx: &mut TestAppContext) {
    let f = flow(&["pnpm clean"], json!({ "ok": true, "ran": 1 }));
    let view = mount(cx, &f.hub);
    f.hub.clear();
    view.update(cx, |v, cx| v.sweep(cx));
    cx.run_until_parked();
    assert_eq!(f.hub.ops("ccm:wt-cleanup"), ["check", "run"]);
    assert_eq!(removes(&f.hub), 1);
}

#[test]
fn only_live_terminals_count_as_open_in_a_worktree() {
    let live = Terminal { id: "a".into(), cwd: Some("/r/wt/a".into()), ..Default::default() };
    let ended = Terminal { id: "b".into(), cwd: Some("/r/wt/b".into()), ended_at: Some("2026-12-15T10:00:00Z".into()), ..Default::default() };
    let act = live_activity(&[live, ended], 5.0);
    assert_eq!(act.busy, ["/r/wt/a"]);
    assert_eq!(act.sessions, [("/r/wt/a".to_owned(), 5.0)]);
}

fn sibling(main: &Path, suffix: &str) -> PathBuf {
    let name = main.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    main.parent().map(Path::to_path_buf).unwrap_or_default().join(format!("{name}{suffix}"))
}

struct Cleanup(Vec<PathBuf>);

impl Drop for Cleanup {
    fn drop(&mut self) {
        for p in &self.0 {
            let _ = std::fs::remove_dir_all(p);
        }
    }
}

#[gpui::test]
fn creating_from_inside_a_linked_worktree_places_it_next_to_the_main_checkout(cx: &mut TestAppContext) {
    let r = Repo::new("w4c-main");
    r.write("a.txt", "one\n");
    r.save("base");
    let main = r.dir.clone();
    let tidy = Cleanup(vec![sibling(&main, "-wt")]);
    let linked = sibling(&main, "-wt").join("first");
    r.git(&["worktree", "add", "-q", "-b", "first", &linked.to_string_lossy()]);
    let hub = Script::new();
    hub.when(|ch, _| (ch == "ccm:wt-sweep").then(|| json!({ "ok": true, "idleDays": 14.0, "repos": [] })));
    install(cx, hub);
    let view = cx.new(|cx| {
        let mut v = WorktreeView::new(linked.to_string_lossy().into_owned(), cx);
        v.set_git(Arc::new(ProcessGitSource::default()));
        v
    });
    cx.executor().allow_parking();
    view.update(cx, |v, cx| v.open_create(cx));
    cx.run_until_parked();
    let input = view.read_with(cx, |v, _| v.creating_input()).expect("input");
    input.update(cx, |i, cx| i.set_text("second", cx));
    view.update(cx, |v, cx| v.create_worktree(cx));
    cx.run_until_parked();
    let made = sibling(&main, "-wt").join("second");
    assert!(made.join("a.txt").exists(), "expected {}", made.display());
    assert!(!sibling(&linked, "-wt").exists(), "nested {}", sibling(&linked, "-wt").display());
    view.read_with(cx, |v, _| assert!(matches!(v.note(), Some(Note::Created { branch }) if branch == "second")));
    drop(tidy);
}
