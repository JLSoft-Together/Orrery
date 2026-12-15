use gpui::{AppContext, TestAppContext, VisualTestContext};
use orrery_win::app::commands::ToolCmd;
use orrery_win::app::root::Root;
use orrery_win::boot::args::StartOpts;
use orrery_win::features::agent::{QueueView, TurnReviewSheet};
use orrery_win::features::disk::CleanSheet;
use orrery_win::features::palette::{PaletteItem, PaletteView, Row, Section};
use orrery_win::features::resources::ProcSheet;
use orrery_win::features::run::ReleaseSheet;
use orrery_win::features::workspace::AgentTool;
use orrery_win::ui::icons::Icon;
use orrery_win::ui::kit::{SheetModel, SheetView};
use orrery_win::vm::channels::{ChannelHub, FakeChannels};
use orrery_win::vm::fixture::FixtureSource;
use orrery_win::vm::fixture_channels::sample;
use orrery_win::vm::model::VmModel;
use orrery_win::vm::pane_input::DevPaneInput;
use orrery_win::vm::prefs_store;
use orrery_win::vm::resume::ResumeEntry;
use orrery_win::vm::services::Services;
use orrery_win::window::main_win::install_globals;
use serde_json::json;
use std::sync::Arc;

fn setup(cx: &mut TestAppContext, fake: Arc<FakeChannels>) -> (gpui::Entity<Root>, Arc<DevPaneInput>, &mut VisualTestContext) {
    cx.update(|cx| {
        install_globals(&StartOpts { prefs: false, ..Default::default() }, false, cx);
        cx.set_global(ChannelHub(fake));
    });
    let vm = cx.new(|cx| VmModel::start(Box::new(FixtureSource::new()), false, cx));
    cx.run_until_parked();
    let input = Arc::new(DevPaneInput::default());
    let services = Services::with_input(input.clone());
    let (root, vcx) = cx.add_window_view(|window, cx| Root::new(vm, services, window, cx));
    vcx.run_until_parked();
    (root, input, vcx)
}

fn sheet<M: SheetModel>(root: &gpui::Entity<Root>, cx: &mut VisualTestContext) -> gpui::Entity<SheetView<M>> {
    root.read_with(cx, |r, _| r.dialog().cloned()).expect("dialog").downcast::<SheetView<M>>().unwrap_or_else(|_| panic!("sheet type"))
}

#[gpui::test]
fn turn_review_loads_checkpoint_diff_and_commits_on_click(cx: &mut TestAppContext) {
    let fake = Arc::new(
        sample()
            .with("ccm:cp-state", json!({ "ok": true, "on": true, "list": [{ "id": "cp1", "at": 1, "label": "turn" }, { "id": "cp2", "at": 5, "label": "after:x" }] }))
            .with("ccm:cp-diff", json!({ "ok": true, "files": [{ "path": "src/a.rs", "status": "M", "added": 3, "removed": 1 }] }))
            .with("ccm:cp-restore", json!({ "ok": true }))
            .with("ccm:git-commit", json!({ "ok": true, "hash": "abcdef123456", "subject": "Fix" })),
    );
    let (root, _, cx) = setup(cx, fake.clone());
    root.update_in(cx, |r, window, cx| r.agent_tool(AgentTool::TurnReview, "t-rail".into(), window, cx));
    cx.run_until_parked();
    let s = sheet::<TurnReviewSheet>(&root, cx);
    s.read_with(cx, |v, _| {
        assert_eq!(v.model().checkpoint.as_deref(), Some("cp2"));
        assert_eq!(v.model().files.len(), 1);
    });
    assert_eq!(fake.called("ccm:git-commit"), 0);
    s.update(cx, |v, cx| {
        v.set_field("Fix login", cx);
        v.trigger("commit", None, None, cx);
    });
    cx.run_until_parked();
    let call = fake.calls().into_iter().find(|(c, _)| c == "ccm:git-commit").unwrap();
    assert_eq!(call.1[0]["message"], "Fix login");
    assert_eq!(call.1[0]["scan"], true);
    s.update(cx, |v, cx| v.trigger("undo", Some("src/a.rs"), None, cx));
    cx.run_until_parked();
    let undo = fake.calls().into_iter().find(|(c, _)| c == "ccm:cp-restore").unwrap();
    assert_eq!(undo.1[0]["paths"], json!(["src/a.rs"]));
    assert_eq!(fake.called("ccm:git-push"), 0);
}

#[gpui::test]
fn due_resume_fills_the_pane_without_enter(cx: &mut TestAppContext) {
    let (root, input, cx) = setup(cx, Arc::new(sample()));
    cx.update(|_, cx| prefs_store::update(cx, |p| p.resume = vec![ResumeEntry { pane: "t-rail".into(), text: "continue".into(), at: 1, created_at: 1 }]));
    root.update(cx, |r, cx| r.fire_resume(cx));
    cx.run_until_parked();
    let sent = input.sent();
    assert_eq!(sent, vec!["local/t-rail+continue".to_owned()]);
    assert!(cx.update(|_, cx| prefs_store::try_get(cx).map(|p| p.resume.is_empty())).unwrap_or(false));
}

#[gpui::test]
fn release_build_never_starts_without_green_preflight(cx: &mut TestAppContext) {
    let plan = json!({ "ok": true, "apps": [{ "dir": "/p", "name": "Demo", "version": "1.0.0", "variants": ["release"], "rows": [{ "id": "keystore", "status": "fail", "detail": "missing" }], "green": false }] });
    let fake = Arc::new(
        sample()
            .with("ccm:release-build-plan", plan)
            .with("ccm:release-board", json!({ "ok": true, "apps": [] }))
            .with("ccm:release-build-start", json!({ "ok": true, "sessionId": "r1" })),
    );
    let (root, _, cx) = setup(cx, fake.clone());
    root.update_in(cx, |r, window, cx| r.run_tool(ToolCmd::Release, window, cx));
    cx.run_until_parked();
    let s = sheet::<ReleaseSheet>(&root, cx);
    s.update(cx, |v, cx| v.trigger("apk", None, None, cx));
    cx.run_until_parked();
    assert_eq!(fake.called("ccm:release-build-start"), 0);
    assert!(s.read_with(cx, |v, _| v.note().is_some()));
}

#[gpui::test]
fn disk_clean_scans_ticked_categories_and_deletes_only_selection(cx: &mut TestAppContext) {
    let fake = Arc::new(
        sample()
            .with("ccm:diskclean-categories", json!([{ "id": "npm", "group": "dev", "preselect": true }, { "id": "logs", "group": "sys", "preselect": false }]))
            .with(
                "ccm:diskclean-scan",
                json!({ "items": [{ "path": "/a/node_modules", "size": 100, "category": "npm" }, { "path": "/b/node_modules", "size": 50, "category": "npm" }] }),
            )
            .with("ccm:diskclean-delete", json!({ "done": [{ "path": "/a/node_modules", "size": 100 }], "failed": [], "freed": 100, "permanent": false })),
    );
    let (root, _, cx) = setup(cx, fake.clone());
    root.update_in(cx, |r, window, cx| r.run_tool(ToolCmd::DiskClean, window, cx));
    cx.run_until_parked();
    let s = sheet::<CleanSheet>(&root, cx);
    s.update(cx, |v, cx| {
        v.trigger("scan", None, None, cx);
    });
    cx.run_until_parked();
    assert_eq!(fake.calls().into_iter().find(|(c, _)| c == "ccm:diskclean-scan").unwrap().1, vec![json!({ "ids": ["npm"] })]);
    assert_eq!(s.read_with(cx, |v, _| v.model().tab), "results");
    s.update(cx, |v, cx| {
        v.toggle("/a/node_modules", cx);
        v.trigger("trash", None, None, cx);
    });
    cx.run_until_parked();
    assert_eq!(fake.calls().into_iter().find(|(c, _)| c == "ccm:diskclean-delete").unwrap().1, vec![json!({ "paths": ["/a/node_modules"] })]);
    assert_eq!(s.read_with(cx, |v, _| v.model().items.len()), 1);
}

#[gpui::test]
fn processes_kill_sends_selected_targets(cx: &mut TestAppContext) {
    let fake = Arc::new(
        sample()
            .with("ccm:diskram-snapshot", json!({ "ok": true, "totalMem": 1024, "procs": [{ "pid": 42, "start": "s", "name": "node", "ramBytes": 10 }, { "pid": 7, "start": "t", "name": "Orrery", "ramBytes": 9, "lock": "self" }] }))
            .with("ccm:diskram-kill", json!({ "ok": true, "killed": 1 })),
    );
    let (root, _, cx) = setup(cx, fake.clone());
    root.update_in(cx, |r, window, cx| r.run_tool(ToolCmd::Processes, window, cx));
    cx.run_until_parked();
    let s = sheet::<ProcSheet>(&root, cx);
    s.update(cx, |v, cx| {
        v.toggle_all(cx);
        v.trigger("kill", None, None, cx);
    });
    cx.run_until_parked();
    let call = fake.calls().into_iter().find(|(c, _)| c == "ccm:diskram-kill").unwrap();
    assert_eq!(call.1, vec![json!({ "targets": [{ "pid": 42, "start": "s" }] })]);
}

#[gpui::test]
fn queue_item_edits_in_place(cx: &mut TestAppContext) {
    let (root, _, cx) = setup(cx, Arc::new(sample()));
    root.update_in(cx, |r, window, cx| r.agent_tool(AgentTool::Queue, "t-rail".into(), window, cx));
    cx.run_until_parked();
    let q = root.read_with(cx, |r, _| r.dialog().cloned()).unwrap().downcast::<QueueView>().unwrap_or_else(|_| panic!("queue"));
    q.update(cx, |v, cx| {
        v.set_input("first", cx);
        v.add(cx);
    });
    let id = q.read_with(cx, |v, cx| v.queue(cx).items[0].id.clone());
    q.update(cx, |v, cx| {
        v.start_edit(&id, cx);
        v.set_input("first, edited", cx);
        v.add(cx);
    });
    q.read_with(cx, |v, cx| {
        assert_eq!(v.queue(cx).items.len(), 1);
        assert_eq!(v.queue(cx).items[0].text, "first, edited");
        assert!(v.editing().is_none());
    });
}

#[gpui::test]
fn palette_caps_groups_and_finds_files(cx: &mut TestAppContext) {
    cx.update(|cx| install_globals(&StartOpts { prefs: false, ..Default::default() }, false, cx));
    let items: Vec<PaletteItem> = (0..8).map(|i| PaletteItem { label: format!("Command {i}").into(), icon: Icon::Plus, hint: None, section: Section::Commands, rank: 0 }).collect();
    let (view, cx) = cx.add_window_view(|_, cx| PaletteView::new(items, "x".into(), cx));
    view.read_with(cx, |p, _| assert_eq!(p.rows().iter().filter(|r| matches!(r, Row::More(Section::Commands, 3))).count(), 1));
    view.update(cx, |p, cx| p.set_files(vec!["src/main.rs".into(), "src/lib.rs".into(), "README.md".into()], false, cx));
    view.update(cx, |p, cx| p.set_query("main", cx));
    let rows = view.read_with(cx, |p, _| p.rows().to_vec());
    assert!(rows.iter().any(|r| matches!(r, Row::File(0))));
}
