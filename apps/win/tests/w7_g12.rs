use gpui::{AppContext, TestAppContext};
use orrery_win::boot::args::StartOpts;
use orrery_win::features::devices::{AppDataSheet, DevicesView, FilesSheet, Phase, Target};
use orrery_win::features::disk::{AgentDataSheet, OrganizeSheet};
use orrery_win::features::history::RecapSheet;
use orrery_win::ui::kit::SheetView;
use orrery_win::vm::channels::{ChannelHub, FakeChannels, publish};
use orrery_win::vm::dto::UsageBucket;
use orrery_win::vm::fixture_channels::sample;
use orrery_win::window::main_win::install_globals;
use serde_json::json;
use std::sync::Arc;

fn globals(cx: &mut TestAppContext, fake: Arc<FakeChannels>) {
    cx.update(|cx| {
        install_globals(&StartOpts { prefs: false, ..Default::default() }, false, cx);
        cx.set_global(ChannelHub(fake));
    });
}

fn pixel() -> Target {
    Target { serial: "emulator-5554".into(), name: "Pixel 8 API 35".into() }
}

fn galaxy() -> Target {
    Target { serial: "192.168.1.31:5555".into(), name: "Galaxy S23".into() }
}

fn installer() -> FakeChannels {
    sample()
        .with("ccm:apk-pick", json!("/tmp/demo/app.apk"))
        .with("ccm:apk-analyze", json!({ "ok": true, "report": { "fileSize": 3145728.0, "manifest": { "pkg": "com.demo.app", "versionName": "2.0" } } }))
        .with("ccm:dev-install", json!({ "ok": true }))
}

#[gpui::test]
fn install_waits_for_one_confirm_then_installs_each_device_in_order(cx: &mut TestAppContext) {
    let fake = Arc::new(installer());
    globals(cx, fake.clone());
    let dev = cx.new(DevicesView::new);
    cx.run_until_parked();
    dev.update(cx, |d, cx| d.start_install(vec![pixel(), galaxy()], cx));
    cx.run_until_parked();
    dev.read_with(cx, |d, _| {
        let f = d.install_flow().expect("flow");
        assert_eq!(f.phase, Phase::Confirm);
        let apk = f.apk.as_ref().expect("apk");
        assert_eq!((apk.name.as_str(), apk.pkg.as_deref(), apk.version.as_deref()), ("app.apk", Some("com.demo.app"), Some("2.0")));
    });
    assert_eq!(fake.called("ccm:dev-install"), 0);
    dev.update(cx, |d, cx| d.confirm_install(cx));
    cx.run_until_parked();
    let calls: Vec<_> = fake.calls().into_iter().filter(|(c, _)| c == "ccm:dev-install").collect();
    assert_eq!(calls.len(), 2);
    assert_eq!(calls[0].1, vec![json!("emulator-5554"), json!("/tmp/demo/app.apk")]);
    assert_eq!(calls[1].1, vec![json!("192.168.1.31:5555"), json!("/tmp/demo/app.apk")]);
    dev.read_with(cx, |d, _| {
        let f = d.install_flow().expect("flow");
        assert_eq!((f.phase, f.failed(), f.results.len()), (Phase::Done, 0, 2));
    });
    dev.update(cx, |d, cx| d.dismiss_install(cx));
    assert!(dev.read_with(cx, |d, _| d.install_flow().is_none()));
}

#[gpui::test]
fn install_cancel_and_failed_pick_never_touch_a_device(cx: &mut TestAppContext) {
    let fake = Arc::new(installer());
    globals(cx, fake.clone());
    let dev = cx.new(DevicesView::new);
    cx.run_until_parked();
    dev.update(cx, |d, cx| d.start_install(vec![pixel()], cx));
    cx.run_until_parked();
    dev.update(cx, |d, cx| d.cancel_install(cx));
    assert!(dev.read_with(cx, |d, _| d.install_flow().is_none()));
    fake.set("ccm:apk-pick", serde_json::Value::Null);
    dev.update(cx, |d, cx| d.start_install(vec![pixel()], cx));
    cx.run_until_parked();
    assert!(dev.read_with(cx, |d, _| d.install_flow().is_none()));
    assert_eq!(fake.called("ccm:dev-install"), 0);
}

#[gpui::test]
fn install_failure_codes_are_kept_per_device(cx: &mut TestAppContext) {
    let fake = Arc::new(installer());
    globals(cx, fake.clone());
    let dev = cx.new(DevicesView::new);
    cx.run_until_parked();
    fake.set("ccm:dev-install", json!({ "ok": false, "error": "signature" }));
    dev.update(cx, |d, cx| d.start_install(vec![pixel(), galaxy()], cx));
    cx.run_until_parked();
    dev.update(cx, |d, cx| d.confirm_install(cx));
    cx.run_until_parked();
    dev.read_with(cx, |d, _| {
        let f = d.install_flow().expect("flow");
        assert_eq!((f.phase, f.failed()), (Phase::Done, 2));
        assert_eq!(f.results[0].1.as_deref(), Some("signature"));
    });
}

#[gpui::test]
fn files_sheet_lists_enters_and_sends_core_requests(cx: &mut TestAppContext) {
    let fake = Arc::new(
        FakeChannels::default()
            .with("ccm:devfs-list", json!({ "ok": true, "path": "/sdcard", "skipped": 0, "entries": [{ "name": "Download", "kind": "dir" }, { "name": "a.txt", "kind": "file", "size": 4 }] }))
            .with("ccm:devfs-delete", json!({ "ok": true }))
            .with("ccm:devfs-pull", json!({ "ok": true, "local": "/tmp/a.txt", "name": "a.txt", "inDir": "/tmp" })),
    );
    globals(cx, fake.clone());
    let sheet = cx.new(|cx| SheetView::new(FilesSheet::new("emu-5554".into(), "Pixel".into()), cx));
    cx.run_until_parked();
    sheet.update(cx, |s, cx| s.trigger("enter", Some("Download"), None, cx));
    cx.run_until_parked();
    let lists: Vec<_> = fake.calls().into_iter().filter(|(c, _)| c == "ccm:devfs-list").collect();
    assert_eq!(lists.last().unwrap().1, vec![json!("emu-5554"), json!({ "kind": "sdcard" }), json!("/sdcard/Download")]);
    sheet.update(cx, |s, cx| s.trigger("delete", Some("a.txt"), None, cx));
    cx.run_until_parked();
    assert_eq!(fake.called("ccm:devfs-delete"), 0);
    sheet.update(cx, |s, cx| s.trigger("delete", Some("Download"), None, cx));
    cx.run_until_parked();
    assert_eq!(fake.called("ccm:devfs-delete"), 0);
    sheet.update(cx, |s, cx| s.trigger("pull", Some("a.txt"), None, cx));
    cx.run_until_parked();
    let pull = fake.calls().into_iter().find(|(c, _)| c == "ccm:devfs-pull").unwrap();
    assert_eq!(pull.1[1]["dest"], json!({ "kind": "pick" }));
    assert_eq!(pull.1[1]["path"], json!("/sdcard/Download/a.txt"));
    assert_eq!(pull.1[1]["transfer"].as_str().map(str::len), Some(16));
    cx.update(|cx| publish("ccm:devfs-progress", json!({ "transfer": "other", "done": 1 }), cx));
    cx.run_until_parked();
    assert!(sheet.read_with(cx, |s, _| s.model().transfer.is_none()));
}

#[gpui::test]
fn app_data_needs_a_valid_package_before_any_call(cx: &mut TestAppContext) {
    let fake = Arc::new(FakeChannels::default().with("ccm:appdata-list", json!({ "ok": true, "pkg": "com.ex", "databases": [{ "name": "a.db", "size": 9 }], "prefs": [], "skipped": 0 })));
    globals(cx, fake.clone());
    let sheet = cx.new(|cx| SheetView::new(AppDataSheet::new("emu-5554".into(), "Pixel".into()), cx));
    cx.run_until_parked();
    sheet.update(cx, |s, cx| s.trigger("export", None, None, cx));
    sheet.update(cx, |s, cx| s.trigger("import", None, None, cx));
    cx.run_until_parked();
    assert_eq!((fake.called("ccm:appdata-list"), fake.called("ccm:appdata-export"), fake.called("ccm:appdata-import")), (0, 0, 0));
    sheet.update(cx, |s, cx| {
        s.set_field("com.ex", cx);
        s.trigger("list", None, None, cx);
    });
    cx.run_until_parked();
    assert_eq!(fake.called("ccm:appdata-list"), 1);
    sheet.update(cx, |s, cx| s.trigger("import", None, None, cx));
    cx.run_until_parked();
    assert_eq!(fake.calls().into_iter().find(|(c, _)| c == "ccm:appdata-import").unwrap().1, vec![json!("emu-5554"), json!("com.ex"), json!("Pixel")]);
}

#[gpui::test]
fn organize_never_runs_without_the_confirm_step(cx: &mut TestAppContext) {
    let fake = Arc::new(
        FakeChannels::default()
            .with("ccm:organize-state", json!({ "settings": { "source": "/dl", "mode": "type", "auto": false }, "sources": [{ "path": "/dl", "label": "Downloads", "ok": true }], "runs": [] }))
            .with("ccm:organize-plan", json!({ "id": "p1", "source": "/dl", "mode": "type", "items": [{ "id": "0", "name": "a.png", "folder": "Images", "size": 5 }], "skipped": [] }))
            .with("ccm:organize-run", json!({ "run": "r1", "moved": 1, "bytes": 5, "failed": [] }))
            .with("ccm:organize-settings", json!({ "settings": { "source": "/dl", "mode": "month", "auto": false }, "sources": [], "runs": [] })),
    );
    globals(cx, fake.clone());
    let sheet = cx.new(|cx| SheetView::new(OrganizeSheet::new(), cx));
    cx.run_until_parked();
    sheet.update(cx, |s, cx| s.trigger("preview", Some("/dl"), None, cx));
    cx.run_until_parked();
    assert_eq!(fake.called("ccm:organize-plan"), 1);
    assert_eq!(sheet.read_with(cx, |s, _| s.model().kept()), 1);
    sheet.update(cx, |s, cx| s.trigger("run", None, None, cx));
    cx.run_until_parked();
    assert_eq!(fake.called("ccm:organize-run"), 0);
    sheet.update(cx, |s, cx| s.trigger("auto", None, None, cx));
    cx.run_until_parked();
    assert_eq!(fake.called("ccm:organize-settings"), 0);
    sheet.update(cx, |s, cx| s.trigger("mode", None, None, cx));
    cx.run_until_parked();
    assert_eq!(fake.calls().into_iter().find(|(c, _)| c == "ccm:organize-settings").unwrap().1, vec![json!({ "mode": "month" })]);
}

#[gpui::test]
fn agent_data_clean_rejects_a_mixed_agent_selection(cx: &mut TestAppContext) {
    let roots = json!([
        { "agent": "claude", "root": "/h/.claude", "exists": true, "files": 3, "bytes": 30, "groups": [{ "id": "debugLogs", "kind": "cache", "cleanable": true, "idleOnly": false, "files": 3, "bytes": 30, "entries": [] }] },
        { "agent": "codex", "root": "/h/.codex", "exists": true, "files": 2, "bytes": 20, "groups": [{ "id": "codexLogs", "kind": "cache", "cleanable": true, "idleOnly": false, "files": 2, "bytes": 20, "entries": [] }] }
    ]);
    let fake = Arc::new(FakeChannels::default().with("ccm:agentdata-scan", roots).with("ccm:agentdata-clean", json!({ "ok": true, "files": 3, "bytes": 30 })));
    globals(cx, fake.clone());
    let sheet = cx.new(|cx| SheetView::new(AgentDataSheet::new(), cx));
    cx.run_until_parked();
    sheet.update(cx, |s, cx| {
        s.toggle("claude/debugLogs", cx);
        s.toggle("codex/codexLogs", cx);
        s.trigger("clean", None, None, cx);
    });
    cx.run_until_parked();
    assert_eq!(fake.called("ccm:agentdata-clean"), 0);
    sheet.update(cx, |s, cx| {
        s.toggle("codex/codexLogs", cx);
        s.trigger("clean", None, None, cx);
    });
    cx.run_until_parked();
    let call = fake.calls().into_iter().find(|(c, _)| c == "ccm:agentdata-clean").unwrap();
    assert_eq!(call.1, vec![json!({ "agent": "claude", "groups": ["debugLogs"], "olderDays": 30.0 })]);
}

#[gpui::test]
fn recap_sheet_sums_buckets_and_stays_local(cx: &mut TestAppContext) {
    let fake = Arc::new(FakeChannels::default());
    globals(cx, fake.clone());
    let now = 1_766_300_000_000i64;
    let day = "2025-12-21".to_owned();
    let b = vec![UsageBucket { key: "k".into(), day, model: "claude-opus-4-5".into(), project: "/w/orrery".into(), messages: 3, input: 100, output: 20, ..Default::default() }];
    let sheet = cx.new(|cx| SheetView::new(RecapSheet::new(&b, now, 0), cx));
    cx.run_until_parked();
    assert_eq!(sheet.read_with(cx, |s, _| s.model().total()), 120);
    assert!(fake.calls().is_empty());
}

#[gpui::test]
fn install_drops_replies_from_a_cancelled_flow(cx: &mut TestAppContext) {
    let fake = Arc::new(installer());
    globals(cx, fake.clone());
    let dev = cx.new(DevicesView::new);
    cx.run_until_parked();
    dev.update(cx, |d, cx| {
        d.start_install(vec![pixel()], cx);
        d.cancel_install(cx);
        d.start_install(vec![galaxy()], cx);
    });
    cx.run_until_parked();
    assert_eq!(fake.called("ccm:apk-analyze"), 1);
    dev.read_with(cx, |d, _| {
        let f = d.install_flow().expect("flow");
        assert_eq!((f.phase, f.targets.len(), f.targets[0].serial.as_str()), (Phase::Confirm, 1, "192.168.1.31:5555"));
    });
    assert_eq!(fake.called("ccm:dev-install"), 0);
}

#[gpui::test]
fn files_writes_need_confirm_and_app_scope_needs_valid_package(cx: &mut TestAppContext) {
    let fake = Arc::new(
        FakeChannels::default()
            .with("ccm:devfs-list", json!({ "ok": true, "path": "/sdcard", "skipped": 0, "entries": [] }))
            .with("ccm:devfs-mkdir", json!({ "ok": true }))
            .with("ccm:devfs-push", json!({ "ok": true, "files": [], "skipped": [] })),
    );
    globals(cx, fake.clone());
    let sheet = cx.new(|cx| SheetView::new(FilesSheet::new("emu-5554".into(), "Pixel".into()), cx));
    cx.run_until_parked();
    sheet.update(cx, |s, cx| {
        s.set_field("Photos", cx);
        s.trigger("mkdir", None, None, cx);
        s.trigger("push", None, None, cx);
    });
    cx.run_until_parked();
    assert_eq!((fake.called("ccm:devfs-mkdir"), fake.called("ccm:devfs-push")), (0, 0));
    assert!(sheet.read_with(cx, |s, _| s.model().transfer.is_none()));
    sheet.update(cx, |s, cx| {
        s.set_field("not a package", cx);
        s.trigger("openApp", None, None, cx);
    });
    cx.run_until_parked();
    assert!(sheet.read_with(cx, |s, _| s.model().pkg.is_none()));
    sheet.update(cx, |s, cx| {
        s.set_field("com.ex.app", cx);
        s.trigger("openApp", None, None, cx);
    });
    cx.run_until_parked();
    assert_eq!(sheet.read_with(cx, |s, _| s.model().pkg.clone()), Some("com.ex.app".to_owned()));
}
