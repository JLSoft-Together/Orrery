use gpui::{AppContext, TestAppContext, VisualTestContext};
use orrery_win::app::commands::ToolCmd;
use orrery_win::app::root::{Page, Root};
use orrery_win::boot::args::StartOpts;
use orrery_win::features::agent::PlanBoardView;
use orrery_win::features::devices::DevicesView;
use orrery_win::features::disk::DiskView;
use orrery_win::features::palette::Scope;
use orrery_win::features::run::RunView;
use orrery_win::features::settings::{AboutInfo, SettingsPage, SettingsView};
use orrery_win::vm::channels::{ChannelError, ChannelHub, FakeChannels, publish};
use orrery_win::vm::fixture::FixtureSource;
use orrery_win::vm::fixture_channels::sample;
use orrery_win::vm::model::VmModel;
use orrery_win::vm::pane_input::DevPaneInput;
use orrery_win::vm::plan_board::PlanState;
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

fn page_view<T: 'static>(root: &gpui::Entity<Root>, page: Page, cx: &mut VisualTestContext) -> gpui::Entity<T> {
    root.read_with(cx, |r, _| r.tool_page(page).cloned()).expect("page view").downcast::<T>().unwrap_or_else(|_| panic!("view type"))
}

#[gpui::test]
fn disk_page_lists_children_and_deletes_only_the_selection(cx: &mut TestAppContext) {
    let fake = Arc::new(sample());
    let (root, _, cx) = setup(cx, fake.clone());
    root.update_in(cx, |r, window, cx| r.run_tool(ToolCmd::Disk, window, cx));
    cx.run_until_parked();
    assert_eq!(root.read_with(cx, |r, _| r.page()), Page::Disk);
    let disk = page_view::<DiskView>(&root, Page::Disk, cx);
    disk.read_with(cx, |d, _| {
        assert_eq!(d.path(), Some("/"));
        assert_eq!(d.children().ready().map(|c| c.items.len()), Some(9));
        assert_eq!(d.volumes().ready().map(Vec::len), Some(2));
    });
    fake.set("ccm:diskmap-delete", json!({ "done": [{ "path": "/Users/demo/backup.zip", "size": 1.0 }], "failed": [], "freed": 1.0, "permanent": false }));
    disk.update(cx, |d, cx| {
        d.toggle("/Users/demo/backup.zip", cx);
        d.delete(false, cx);
    });
    cx.run_until_parked();
    let calls: Vec<_> = fake.calls().into_iter().filter(|(c, _)| c == "ccm:diskmap-delete").collect();
    assert_eq!(calls.len(), 1);
    assert_eq!(calls[0].1, vec![json!({ "paths": ["/Users/demo/backup.zip"], "permanent": false })]);
    disk.read_with(cx, |d, _| assert!(d.selected().is_empty()));
    root.update_in(cx, |r, window, cx| r.run_tool(ToolCmd::Disk, window, cx));
    assert_eq!(root.read_with(cx, |r, _| r.page()), Page::Workspace);
}

#[gpui::test]
fn devices_page_merges_adb_and_avds_and_starts_on_click(cx: &mut TestAppContext) {
    let fake = Arc::new(sample().with("ccm:avd-start", json!({ "ok": true })));
    let (root, _, cx) = setup(cx, fake.clone());
    root.update_in(cx, |r, window, cx| r.run_tool(ToolCmd::Devices, window, cx));
    cx.run_until_parked();
    let dev = page_view::<DevicesView>(&root, Page::Devices, cx);
    assert_eq!(dev.read_with(cx, |d, _| d.rows().len()), 3);
    assert_eq!(fake.called("ccm:avd-start"), 0);
    dev.update(cx, |d, cx| d.start_avd("Tablet_API_34", orrery_win::vm::devices::AvdMode::Cold, cx));
    cx.run_until_parked();
    let call = fake.calls().into_iter().find(|(c, _)| c == "ccm:avd-start").unwrap();
    assert_eq!(call.1, vec![json!("Tablet_API_34"), json!("cold")]);
}

#[gpui::test]
fn run_page_follows_the_active_pane_and_sends_crash_without_enter(cx: &mut TestAppContext) {
    let fake = Arc::new(sample());
    let (root, input, cx) = setup(cx, fake.clone());
    let ws = root.read_with(cx, |r, _| r.workspace().clone());
    ws.update_in(cx, |w, window, cx| w.open_session("t-rail", window, cx));
    root.update_in(cx, |r, window, cx| r.run_tool(ToolCmd::Run, window, cx));
    cx.run_until_parked();
    let run = page_view::<RunView>(&root, Page::Run, cx);
    run.read_with(cx, |r, _| assert!(r.root().is_some_and(|p| p.ends_with("/orrery"))));
    assert_eq!(fake.called("ccm:run-start"), 0);
    let lines = json!([
        { "stream": "stderr", "text": "E/AndroidRuntime: FATAL EXCEPTION: main", "at": 1 },
        { "stream": "stderr", "text": "E/AndroidRuntime: java.lang.NullPointerException: boom", "at": 1 },
        { "stream": "stderr", "text": "E/AndroidRuntime: \tat com.demo.Main.run(Main.kt:10)", "at": 1 }
    ]);
    cx.update(|_, cx| publish("ccm:run-event", json!({ "type": "log", "sessionId": "s1", "lines": lines }), cx));
    cx.run_until_parked();
    let crashes = run.read_with(cx, |r, _| r.crash_count());
    assert!(crashes >= 1);
    run.update(cx, |r, cx| r.fill_crash(0, cx));
    cx.run_until_parked();
    let sent = input.sent();
    assert_eq!(sent.len(), 1);
    assert!(sent[0].starts_with("local/t-rail+App crashed"));
    assert!(!sent[0].ends_with('\n'));
}

#[gpui::test]
fn palette_prefix_switches_scope_and_semicolon_opens_prompts(cx: &mut TestAppContext) {
    let (root, _, cx) = setup(cx, Arc::new(sample()));
    root.update_in(cx, |r, window, cx| r.open_palette(orrery_win::app::commands::PaletteKind::Commands, window, cx));
    let pal = root.read_with(cx, |r, _| r.palette().cloned()).expect("palette");
    pal.update(cx, |p, cx| p.set_query(">", cx));
    assert_eq!(pal.read_with(cx, |p, _| p.scope()), Scope::Commands);
    pal.update(cx, |p, cx| p.set_query("@", cx));
    assert_eq!(pal.read_with(cx, |p, _| p.scope()), Scope::Sessions);
    pal.update(cx, |p, cx| p.set_query(";", cx));
    cx.run_until_parked();
    assert_eq!(root.read_with(cx, |r, _| r.dialog_id()), Some("prompts"));
}

#[gpui::test]
fn plan_board_ticks_the_real_file_only_on_click(cx: &mut TestAppContext) {
    let dir = std::env::temp_dir().join(format!("orrery-r9-plan-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("PLAN-demo.md");
    std::fs::write(&file, "# Plan\n- [ ] first\n- [x] second\n").unwrap();
    let (_, _, cx) = setup(cx, Arc::new(sample()));
    let board = cx.update(|_, cx| cx.new(|cx| PlanBoardView::new(Some(dir.to_string_lossy().into_owned()), cx)));
    cx.run_until_parked();
    let item = board.read_with(cx, |b, _| b.files().unwrap()[0].items[0].clone());
    assert_eq!(item.state, PlanState::Todo);
    assert_eq!(std::fs::read_to_string(&file).unwrap(), "# Plan\n- [ ] first\n- [x] second\n");
    board.update(cx, |b, cx| b.toggle(file.clone(), &item, cx));
    cx.run_until_parked();
    assert_eq!(std::fs::read_to_string(&file).unwrap(), "# Plan\n- [x] first\n- [x] second\n");
    board.read_with(cx, |b, _| assert_eq!(b.files().unwrap()[0].items[0].state, PlanState::Done));
    let _ = std::fs::remove_dir_all(&dir);
}

#[gpui::test]
fn settings_pages_load_their_channels_and_offline_shows_the_error(cx: &mut TestAppContext) {
    let fake = Arc::new(sample().failing("ccm:remote-status", ChannelError::NotPorted("ccm:remote-status".into())));
    let (_, _, cx) = setup(cx, fake.clone());
    let set = cx.update(|_, cx| cx.new(|cx| SettingsView::new(SettingsPage::Notify, Vec::new(), AboutInfo::default(), cx)));
    cx.run_until_parked();
    set.read_with(cx, |s, _| {
        assert!(s.data("ccm:phone-state").ready().is_some());
    });
    set.update(cx, |s, cx| s.set_page(SettingsPage::Telegram, cx));
    cx.run_until_parked();
    set.read_with(cx, |s, _| assert!(s.data("ccm:telegram-state").ready().is_some()));
    set.update(cx, |s, cx| s.set_page(SettingsPage::Remote, cx));
    cx.run_until_parked();
    set.read_with(cx, |s, _| assert!(matches!(s.data("ccm:remote-status"), orrery_win::vm::channels::Load::Failed(ChannelError::NotPorted(_)))));
    assert_eq!(fake.called("ccm:remote-revoke"), 0);
    assert_eq!(fake.called("ccm:remote-enable"), 0);
}
