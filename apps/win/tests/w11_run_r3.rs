use gpui::{AppContext, TestAppContext};
use orrery_win::boot::args::StartOpts;
use orrery_win::features::preview::{LayoutSheet, shot_path};
use orrery_win::features::run::{HistorySheet, LibsSheet, RunTool, RunUiEvent, RunView, ScriptsSheet, ToolchainSheet};
use orrery_win::ui::kit::{SheetModel, SheetView, Step};
use orrery_win::vm::channels::{ChannelError, ChannelEvent, ChannelHub, FakeChannels};
use orrery_win::window::main_win::install_globals;
use serde_json::{Value, json};
use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::Arc;

fn globals(cx: &mut TestAppContext, fake: Arc<FakeChannels>) {
    cx.update(|cx| {
        install_globals(&StartOpts { prefs: false, ..Default::default() }, false, cx);
        cx.set_global(ChannelHub(fake));
    });
}

fn calls(fake: &FakeChannels, channel: &str) -> Vec<Vec<Value>> {
    fake.calls().into_iter().filter(|(c, _)| c == channel).map(|(_, a)| a).collect()
}

fn history() -> Value {
    json!([
        { "id": "h1", "project": "/p", "target": "flutter", "config": "main", "device": "pixel", "start": 1000, "end": 2000, "exitCode": 0, "lines": 10, "bytes": 2048, "pinned": false, "truncated": false },
        { "id": "h2", "project": "/p", "target": "android", "config": "droid", "start": 3000, "end": 4000, "exitCode": 1, "lines": 5, "bytes": 100, "pinned": true, "truncated": true }
    ])
}

#[gpui::test]
fn history_pins_through_core_and_deleting_needs_one_confirm(cx: &mut TestAppContext) {
    let fake = Arc::new(FakeChannels::default().with("ccm:run-history-list", history()).with("ccm:run-history-pin", json!(true)).with("ccm:run-history-delete", json!(true)));
    globals(cx, fake.clone());
    let sheet = cx.new(|cx| SheetView::new(HistorySheet::new("/p".into()), cx));
    cx.run_until_parked();
    let rows = sheet.read_with(cx, |s, cx| s.model().rows(cx));
    assert_eq!((rows[0].id.as_str(), rows[0].badge.is_some(), rows[1].id.as_str()), ("h:h2", true, "h:h1"));
    sheet.update(cx, |s, cx| s.trigger("pin", Some("h:h1"), None, cx));
    cx.run_until_parked();
    assert_eq!(calls(&fake, "ccm:run-history-pin"), vec![vec![json!("/p"), json!("h1"), json!(true)]]);
    assert_eq!(fake.called("ccm:run-history-list"), 2);
    sheet.update(cx, |s, cx| s.trigger("delete", Some("h:h1"), None, cx));
    cx.run_until_parked();
    assert_eq!(fake.called("ccm:run-history-delete"), 0);
    let mut m = HistorySheet::new("/p".into());
    m.parse(&history());
    let Step::Confirm { then, .. } = cx.update(|cx| m.act("delete", Some("h:h1"), &[], "", cx)) else { panic!("delete must confirm") };
    assert_eq!(*then, Step::Call { channel: "ccm:run-history-delete", args: vec![json!("/p"), json!("h1")] });
    assert!(matches!(cx.update(|cx| m.act("delete", Some("h:zzz"), &[], "", cx)), Step::Nothing));
    let Step::Call { args, .. } = cx.update(|cx| m.act("pin", Some("h:h2"), &[], "", cx)) else { panic!("pin") };
    assert_eq!(args[2], json!(false));
}

#[gpui::test]
fn history_refusal_and_failures_show_a_note_not_a_reload(cx: &mut TestAppContext) {
    let fake = Arc::new(FakeChannels::default().with("ccm:run-history-list", history()).with("ccm:run-history-pin", json!(false)));
    globals(cx, fake.clone());
    let sheet = cx.new(|cx| SheetView::new(HistorySheet::new("/p".into()), cx));
    cx.run_until_parked();
    sheet.update(cx, |s, cx| s.trigger("pin", Some("h:h1"), None, cx));
    cx.run_until_parked();
    sheet.read_with(cx, |s, _| assert!(s.note().is_some()));
    assert_eq!(fake.called("ccm:run-history-list"), 1);
}

#[gpui::test]
fn toolchain_loads_settings_then_report_and_sdk_set_confirms_and_validates(cx: &mut TestAppContext) {
    let fake = Arc::new(
        FakeChannels::default()
            .with("ccm:run-settings", json!({ "flutterSdk": "/f", "flutterSdkProjects": {}, "layoutAutoCompile": false }))
            .with("ccm:run-toolchain", json!({ "kind": "flutter", "checks": [{ "name": "Flutter", "status": "ok", "summary": "3.x", "messages": [] }], "at": 1 }))
            .with("ccm:run-project-sdk-set", json!({ "flutterSdk": "/f", "flutterSdkProjects": { "/p": "/x" } })),
    );
    globals(cx, fake.clone());
    let sheet = cx.new(|cx| SheetView::new(ToolchainSheet::new("/p".into(), "flutter"), cx));
    cx.run_until_parked();
    assert_eq!(calls(&fake, "ccm:run-toolchain"), vec![vec![json!("/p"), json!("flutter")]]);
    let rows = sheet.read_with(cx, |s, cx| s.model().rows(cx));
    assert!(rows.iter().any(|r| r.id == "sdk:flutter" && r.detail.as_deref() == Some("/f")) && rows.iter().any(|r| r.id == "chk:0"));
    sheet.update(cx, |s, cx| s.set_tab("android", cx));
    cx.run_until_parked();
    assert_eq!(calls(&fake, "ccm:run-toolchain")[1], vec![json!("/p"), json!("android")]);
    let mut m = ToolchainSheet::new("/p".into(), "flutter");
    assert!(matches!(cx.update(|cx| m.act("setsdk", None, &[], "relative/dir", cx)), Step::Note(_)));
    let Step::Confirm { then, .. } = cx.update(|cx| m.act("setsdk", None, &[], "/sdk/flutter", cx)) else { panic!("set must confirm") };
    assert_eq!(*then, Step::Call { channel: "ccm:run-project-sdk-set", args: vec![json!("/p"), json!("/sdk/flutter")] });
    assert!(matches!(cx.update(|cx| m.act("clear", None, &[], "", cx)), Step::Call { ref args, .. } if args[1].is_null()));
}

#[gpui::test]
fn scripts_only_paste_the_command_and_never_run_it(cx: &mut TestAppContext) {
    let fake = Arc::new(FakeChannels::default().with("ccm:scripts", json!({ "dir": "/p", "groups": [{ "source": "package.json", "file": "package.json", "items": [{ "name": "build", "run": "npm run build" }] }] })));
    globals(cx, fake.clone());
    let sheet = cx.new(|cx| SheetView::new(ScriptsSheet::new("/p".into()), cx));
    cx.run_until_parked();
    assert_eq!(sheet.read_with(cx, |s, cx| s.model().rows(cx)).len(), 1);
    let mut m = ScriptsSheet::new("/p".into());
    m.parse(&json!({ "groups": [{ "source": "package.json", "file": "package.json", "items": [{ "name": "build", "run": "npm run build" }] }] }));
    assert_eq!(cx.update(|cx| m.act("paste", Some("s:0:0"), &[], "", cx)), Step::Fill("npm run build".into()));
    assert_eq!(cx.update(|cx| m.act("open", Some("s:0:0"), &[], "", cx)), Step::Open("/p/package.json".into()));
    m.parse(&json!({ "groups": [{ "source": "make", "file": null, "items": [{ "name": "ci", "run": "a\nb" }] }] }));
    assert!(matches!(cx.update(|cx| m.act("paste", Some("s:0:0"), &[], "", cx)), Step::Note(_)));
    let foot_row = cx.update(|cx| m.rows(cx));
    assert!(foot_row[0].actions.iter().any(|a| a.id == "paste" && !a.enabled));
    assert_eq!(fake.calls().len(), 1);
}

#[gpui::test]
fn libs_walks_read_check_vulns_and_the_agent_gets_an_upgrade_prompt(cx: &mut TestAppContext) {
    let fake = Arc::new(
        FakeChannels::default()
            .with("ccm:read-file", json!({ "kind": "text", "text": "dependencies:\n  http: ^1.0.0\n" }))
            .with("ccm:libs-check", json!({ "ok": true, "results": [{ "eco": "pub", "name": "http", "ok": true, "stable": "2.0.0", "registry": "pub" }] }))
            .with("ccm:libs-vulns", json!({ "ok": true, "results": [{ "eco": "pub", "name": "http", "version": "1.0.0", "ok": true, "vulns": [] }] })),
    );
    globals(cx, fake.clone());
    let sheet = cx.new(|cx| SheetView::new(LibsSheet::new("/p".into(), "flutter"), cx));
    cx.run_until_parked();
    assert_eq!(fake.calls().len(), 0);
    assert_eq!(sheet.read_with(cx, |s, cx| s.field_text(cx)), "/p/pubspec.yaml");
    sheet.update(cx, |s, cx| s.trigger("check", None, None, cx));
    cx.run_until_parked();
    let order: Vec<String> = fake.calls().into_iter().map(|(c, _)| c).collect();
    assert_eq!(order, ["ccm:read-file", "ccm:libs-check", "ccm:libs-vulns"]);
    assert_eq!(calls(&fake, "ccm:libs-check")[0][0]["queries"][0]["name"], "http");
    let rows = sheet.read_with(cx, |s, cx| s.model().rows(cx));
    assert_eq!(rows.len(), 1);
    let foot = sheet.read_with(cx, |s, cx| s.model().foot(&[], "/p/pubspec.yaml", cx));
    assert!(foot.iter().any(|a| a.id == "agent" && a.enabled));
    sheet.update(cx, |s, cx| s.trigger("check", None, None, cx));
    cx.run_until_parked();
    assert_eq!(fake.called("ccm:read-file"), 2);
    let mut m = LibsSheet::new("/p".into(), "flutter");
    assert!(matches!(cx.update(|cx| m.act("check", None, &[], "/p/readme.md", cx)), Step::Note(_)));
}

fn png() -> Vec<u8> {
    let mut out = Vec::new();
    let img = image::RgbaImage::from_pixel(4, 3, image::Rgba([9, 9, 9, 255]));
    image::DynamicImage::ImageRgba8(img).write_to(&mut std::io::Cursor::new(&mut out), image::ImageFormat::Png).unwrap();
    out
}

fn serve_once(body: Vec<u8>) -> String {
    let l = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = l.local_addr().unwrap().port();
    std::thread::spawn(move || {
        if let Ok((mut c, _)) = l.accept() {
            let mut buf = [0u8; 512];
            let _ = c.read(&mut buf);
            let _ = c.write_all(b"HTTP/1.0 200 OK\r\nContent-Type: image/png\r\n\r\n");
            let _ = c.write_all(&body);
        }
    });
    format!("http://127.0.0.1:{port}/f/a.png?r=1")
}

fn layout_fake(url: &str) -> Arc<FakeChannels> {
    Arc::new(
        FakeChannels::default()
            .with("ccm:layout-status", json!({ "jar": true, "bundle": { "state": "ready" }, "jdk": { "ok": true }, "daemon": "ready" }))
            .with("ccm:layout-render", json!({ "ok": true, "width": 540, "height": 1200, "renderMs": 9, "cached": false, "pngUrl": url })),
    )
}

#[gpui::test]
fn preview_draws_the_png_in_the_sheet_after_a_background_fetch(cx: &mut TestAppContext) {
    let url = serve_once(png());
    let fake = layout_fake(&url);
    globals(cx, fake.clone());
    let dir = std::env::temp_dir().join(format!("orrery-r3-shot-{}", std::process::id()));
    let sheet = cx.new(|cx| {
        let mut m = LayoutSheet::new("/p".into(), "/p/res/layout/a.xml".into(), false);
        m.dir = dir.clone();
        SheetView::new(m, cx)
    });
    cx.run_until_parked();
    assert!(sheet.read_with(cx, |s, _| s.model().image().is_none()));
    sheet.update(cx, |s, cx| s.trigger("render", None, None, cx));
    for _ in 0..50 {
        cx.run_until_parked();
        if sheet.read_with(cx, |s, _| s.model().image().is_some()) {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    let want = shot_path(&dir, &url);
    assert_eq!(sheet.read_with(cx, |s, _| s.model().image()), Some(want.clone()));
    assert_eq!(sheet.read_with(cx, |s, _| s.model().shot.as_ref().map(|x| (x.1, x.2))), Some((4, 3)));
    assert!(want.exists());
    sheet.update(cx, |s, cx| s.trigger("render", None, None, cx));
    sheet.read_with(cx, |s, _| assert!(s.model().image().is_none()));
    let _ = std::fs::remove_dir_all(&dir);
}

#[gpui::test]
fn preview_fetch_failure_is_a_row_and_never_a_panic(cx: &mut TestAppContext) {
    let fake = layout_fake(&serve_once(b"not a png".to_vec()));
    globals(cx, fake);
    let dir = std::env::temp_dir().join(format!("orrery-r3-bad-{}", std::process::id()));
    let sheet = cx.new(|cx| {
        let mut m = LayoutSheet::new("/p".into(), "/p/a.xml".into(), false);
        m.dir = dir.clone();
        SheetView::new(m, cx)
    });
    cx.run_until_parked();
    sheet.update(cx, |s, cx| s.trigger("render", None, None, cx));
    for _ in 0..50 {
        cx.run_until_parked();
        if sheet.read_with(cx, |s, _| s.model().shot_error.is_some()) {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    let rows = sheet.read_with(cx, |s, cx| s.model().rows(cx));
    assert!(rows.iter().any(|r| r.id == "shot:err") && sheet.read_with(cx, |s, _| s.model().image().is_none()));
    let _ = std::fs::remove_dir_all(&dir);
}

#[gpui::test]
fn preview_device_theme_locale_go_into_the_render_request(cx: &mut TestAppContext) {
    let fake = layout_fake("http://127.0.0.1:9/x.png");
    globals(cx, fake.clone());
    let sheet = cx.new(|cx| SheetView::new(LayoutSheet::new("/p".into(), "/p/a.xml".into(), false), cx));
    cx.run_until_parked();
    for id in ["opt:device", "opt:theme", "opt:locale", "opt:locale"] {
        sheet.update(cx, |s, cx| s.trigger("opt", Some(id), None, cx));
    }
    sheet.update(cx, |s, cx| s.trigger("render", None, None, cx));
    cx.run_until_parked();
    let req = calls(&fake, "ccm:layout-render")[0][0].clone();
    assert_eq!((req["device"]["width"].clone(), req["device"]["density"].clone(), req["night"].clone(), req["locale"].clone()), (json!(720), json!(320), json!(true), json!("vi")));
}

fn session_event(apk: Value) -> ChannelEvent {
    ChannelEvent { name: "ccm:run-event".into(), payload: json!({ "type": "session", "session": { "id": "run-1", "configId": "c", "type": "android", "state": "running", "startedAt": 1, "apk": apk } }) }
}

#[gpui::test]
fn apk_is_offered_only_when_the_owner_clicks(cx: &mut TestAppContext) {
    let fake = Arc::new(FakeChannels::default().with("ccm:remote-offer-apk", json!({ "ok": true, "sent": 1 })));
    globals(cx, fake.clone());
    let run = cx.new(|cx| RunView::new(Some("/p".into()), cx));
    cx.run_until_parked();
    run.update(cx, |v, cx| v.offer_apk(cx));
    cx.run_until_parked();
    assert_eq!(fake.called("ccm:remote-offer-apk"), 0);
    run.update(cx, |v, cx| v.on_event(&session_event(json!({ "path": "/a/app.apk", "size": 1048576, "applicationId": "a.b", "variant": "debug" })), cx));
    cx.run_until_parked();
    assert_eq!(fake.called("ccm:remote-offer-apk"), 0);
    run.update(cx, |v, cx| v.offer_apk(cx));
    cx.run_until_parked();
    assert_eq!(calls(&fake, "ccm:remote-offer-apk"), vec![vec![json!("run-1")]]);
    run.update(cx, |v, cx| v.on_event(&session_event(Value::Null), cx));
    run.update(cx, |v, cx| v.offer_apk(cx));
    cx.run_until_parked();
    assert_eq!(fake.called("ccm:remote-offer-apk"), 1);
}

#[gpui::test]
fn apk_offer_refusal_is_kept_as_a_note(cx: &mut TestAppContext) {
    let fake = Arc::new(FakeChannels::default().failing("ccm:remote-offer-apk", ChannelError::Failed("boom".into())));
    globals(cx, fake.clone());
    let run = cx.new(|cx| RunView::new(Some("/p".into()), cx));
    run.update(cx, |v, cx| v.on_event(&session_event(json!({ "path": "/a/app.apk", "size": 1 })), cx));
    run.update(cx, |v, cx| v.offer_apk(cx));
    cx.run_until_parked();
    run.read_with(cx, |v, _| assert!(v.apk_note().is_some()));
}

#[gpui::test]
fn new_tools_emit_with_the_project_kind_hint(cx: &mut TestAppContext) {
    globals(cx, Arc::new(FakeChannels::default()));
    let run = cx.new(|cx| RunView::new(Some("/p".into()), cx));
    let seen = Arc::new(std::sync::Mutex::new(Vec::new()));
    let s2 = seen.clone();
    let _sub = cx.update(|cx| cx.subscribe(&run, move |_, ev: &RunUiEvent, _| s2.lock().unwrap().push(ev.clone())));
    run.update(cx, |v, cx| {
        v.open_tool(RunTool::Toolchain, cx);
        v.open_tool(RunTool::History, cx);
    });
    let got = seen.lock().unwrap().clone();
    assert_eq!(got[0], RunUiEvent::Tool(RunTool::Toolchain, "/p".into(), Some("flutter".into())));
    assert!(matches!(&got[1], RunUiEvent::Tool(RunTool::History, r, None) if r == "/p"));
}
