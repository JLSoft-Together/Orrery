use gpui::{AppContext, TestAppContext};
use orrery_win::boot::args::StartOpts;
use orrery_win::features::preview::{FlutterPreviewSheet, LayoutSheet};
use orrery_win::features::run::{ConfigSheet, EnvSheet, I18nSheet, ReleaseSheet};
use orrery_win::ui::kit::{SheetModel, SheetView, Step};
use orrery_win::vm::channels::{ChannelEvent, ChannelHub, FakeChannels};
use orrery_win::window::main_win::install_globals;
use serde_json::{Value, json};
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

fn configs() -> Value {
    json!([
        { "id": "c1", "name": "main", "type": "flutter", "cwd": "/p", "shared": false, "mode": "debug", "flavor": "dev", "env": { "API_KEY": "s3cret", "REGION": "eu" }, "beforeLaunch": [] },
        { "id": "c2", "name": "droid", "type": "android", "module": ":app", "variant": "debug" }
    ])
}

fn detail(rows: &[orrery_win::ui::kit::SheetRow], id: &str) -> String {
    rows.iter().find(|r| r.id == id).and_then(|r| r.detail.clone()).unwrap_or_default()
}

#[gpui::test]
fn config_edit_applies_locally_then_saves_the_whole_config_once(cx: &mut TestAppContext) {
    let fake = Arc::new(FakeChannels::default().with("ccm:run-configs", configs()).with("ccm:run-config-save", json!({ "id": "c1", "name": "main", "type": "flutter", "flavor": "prod", "env": {} })));
    globals(cx, fake.clone());
    let sheet = cx.new(|cx| SheetView::new(ConfigSheet::new("/p".into(), Some("c1".into())), cx));
    cx.run_until_parked();
    assert_eq!(calls(&fake, "ccm:run-configs"), vec![vec![json!("/p")]]);
    sheet.update(cx, |s, cx| s.trigger("edit", Some("f:flavor"), None, cx));
    assert_eq!(sheet.read_with(cx, |s, cx| s.field_text(cx)), "dev");
    sheet.update(cx, |s, cx| {
        s.set_field("prod", cx);
        s.trigger("apply", None, None, cx);
    });
    sheet.read_with(cx, |s, _| assert!(s.model().dirty && !s.model().is_editing()));
    assert_eq!(fake.called("ccm:run-config-save"), 0);
    sheet.update(cx, |s, cx| s.trigger("save", None, None, cx));
    cx.run_until_parked();
    let saves = calls(&fake, "ccm:run-config-save");
    assert_eq!(saves.len(), 1);
    assert_eq!((saves[0][0].clone(), saves[0][1]["flavor"].clone(), saves[0][1]["type"].clone()), (json!("/p"), json!("prod"), json!("flutter")));
    assert_eq!(saves[0][1]["env"]["REGION"], "eu");
    sheet.read_with(cx, |s, _| assert!(!s.model().dirty));
}

#[gpui::test]
fn config_env_values_are_masked_until_revealed_and_edits_never_leak_them(cx: &mut TestAppContext) {
    let fake = Arc::new(FakeChannels::default().with("ccm:run-configs", configs()));
    globals(cx, fake.clone());
    let sheet = cx.new(|cx| SheetView::new(ConfigSheet::new("/p".into(), Some("c1".into())), cx));
    cx.run_until_parked();
    let rows = sheet.read_with(cx, |s, cx| s.model().rows(cx));
    assert_eq!((detail(&rows, "env:API_KEY"), detail(&rows, "env:REGION")), ("********".to_owned(), "********".to_owned()));
    assert!(!rows.iter().any(|r| r.detail.as_deref().is_some_and(|d| d.contains("s3cret"))));
    sheet.update(cx, |s, cx| s.trigger("reveal", Some("env:API_KEY"), None, cx));
    let rows = sheet.read_with(cx, |s, cx| s.model().rows(cx));
    assert_eq!((detail(&rows, "env:API_KEY"), detail(&rows, "env:REGION")), ("s3cret".to_owned(), "********".to_owned()));
    sheet.update(cx, |s, cx| s.trigger("edit", Some("env:API_KEY"), None, cx));
    assert_eq!(sheet.read_with(cx, |s, cx| s.field_text(cx)), "API_KEY=");
    sheet.update(cx, |s, cx| {
        s.set_field("NEW_ONE=1", cx);
        s.trigger("addEnv", None, None, cx);
        s.trigger("envDel", Some("env:REGION"), None, cx);
    });
    let rows = sheet.read_with(cx, |s, cx| s.model().rows(cx));
    assert!(rows.iter().any(|r| r.id == "env:NEW_ONE") && !rows.iter().any(|r| r.id == "env:REGION"));
    sheet.update(cx, |s, cx| s.trigger("hide", Some("env:API_KEY"), None, cx));
    assert_eq!(detail(&sheet.read_with(cx, |s, cx| s.model().rows(cx)), "env:API_KEY"), "********");
}

#[gpui::test]
fn config_invalid_values_are_refused_and_delete_needs_confirm(cx: &mut TestAppContext) {
    globals(cx, Arc::new(FakeChannels::default()));
    let mut m = ConfigSheet::new("/p".into(), None);
    m.parse(&configs());
    let step = cx.update(|cx| m.act("delete", None, &[], "", cx));
    let Step::Confirm { then, .. } = step else { panic!("delete must confirm") };
    assert_eq!(*then, Step::Call { channel: "ccm:run-config-delete", args: vec![json!("/p"), json!("c1")] });
    cx.update(|cx| {
        m.act("edit", Some("f:mode"), &[], "", cx);
        assert!(matches!(m.act("apply", None, &[], "fast", cx), Step::Note(_)));
        m.act("edit", Some("env:API_KEY"), &[], "", cx);
        assert!(matches!(m.act("addEnv", None, &[], "bad key=1", cx), Step::Note(_)));
    });
    assert!(!m.dirty);
}

#[gpui::test]
fn env_check_masks_values_and_reveal_asks_core_for_one_key(cx: &mut TestAppContext) {
    let fake = Arc::new(
        FakeChannels::default()
            .with(
                "ccm:env-check",
                json!({ "ok": true, "template": { "name": ".env.example" }, "files": [{ "name": ".env", "rows": [{ "key": "TOKEN", "status": "ok", "line": 1 }, { "key": "NEW", "status": "missing" }] }] }),
            )
            .with("ccm:env-reveal", json!({ "ok": true, "value": "abc123" })),
    );
    globals(cx, fake.clone());
    let sheet = cx.new(|cx| SheetView::new(EnvSheet::new("/p".into()), cx));
    cx.run_until_parked();
    let id = ".env\u{1f}TOKEN".to_owned();
    let rows = sheet.read_with(cx, |s, cx| s.model().rows(cx));
    assert_eq!(detail(&rows, &id), "********");
    assert_eq!(fake.called("ccm:env-reveal"), 0);
    sheet.update(cx, |s, cx| s.trigger("reveal", Some(&id), None, cx));
    cx.run_until_parked();
    assert_eq!(calls(&fake, "ccm:env-reveal"), vec![vec![json!({ "root": "/p", "file": ".env", "key": "TOKEN" })]]);
    assert_eq!(detail(&sheet.read_with(cx, |s, cx| s.model().rows(cx)), &id), "abc123");
    sheet.update(cx, |s, cx| s.trigger("hide", Some(&id), None, cx));
    assert_eq!(detail(&sheet.read_with(cx, |s, cx| s.model().rows(cx)), &id), "********");
    sheet.update(cx, |s, cx| s.trigger("reload", None, None, cx));
    cx.run_until_parked();
    assert!(sheet.read_with(cx, |s, _| s.model().revealed(&id).is_none()));
}

#[gpui::test]
fn i18n_scan_lists_gaps_and_builds_an_agent_prompt(cx: &mut TestAppContext) {
    let scan = json!({ "ok": true, "sets": [{ "kind": "flutter", "dir": "lib/l10n", "base": { "locale": "en", "keys": 3 }, "locales": [
        { "locale": "vi", "files": ["lib/l10n/app_vi.arb"], "keys": 1, "counts": { "missing": 2, "extra": 0, "same": 0 }, "missing": [{ "key": "title" }, { "key": "save" }] }
    ] }] });
    let fake = Arc::new(FakeChannels::default().with("ccm:i18n-scan", scan));
    globals(cx, fake.clone());
    let sheet = cx.new(|cx| SheetView::new(I18nSheet::new("/p".into()), cx));
    cx.run_until_parked();
    assert_eq!(calls(&fake, "ccm:i18n-scan"), vec![vec![json!("/p")]]);
    let rows = sheet.read_with(cx, |s, cx| s.model().rows(cx));
    assert_eq!((rows.len(), rows[0].title.as_str()), (1, "vi"));
    let mut m = I18nSheet::new("/p".into());
    m.parse(&json!({ "ok": true, "sets": [{ "kind": "flutter", "dir": "lib/l10n", "base": { "locale": "en", "keys": 3 }, "locales": [{ "locale": "vi", "files": ["f"], "counts": { "missing": 2 }, "missing": [{ "key": "title" }, { "key": "save" }] }] }] }));
    let Step::Fill(text) = cx.update(|cx| m.act("agent", Some("l:0:0"), &[], "", cx)) else { panic!("fill") };
    assert!(text.contains("title, save") && text.contains("vi") && text.contains("lib/l10n"));
}

#[gpui::test]
fn release_builds_only_after_a_green_preflight_and_a_confirm(cx: &mut TestAppContext) {
    globals(cx, Arc::new(FakeChannels::default()));
    let plan = |green: bool| json!({ "ok": true, "apps": [{ "dir": "/p", "name": "Demo", "version": "1.2.0", "variants": ["release", "noAds"], "rows": [{ "id": "keystore", "status": if green { "ok" } else { "fail" }, "detail": "" }], "green": green }] });
    let mut red = ReleaseSheet::new("/p".into());
    red.parse(&plan(false));
    for act in ["apk", "aab"] {
        assert!(matches!(cx.update(|cx| red.act(act, None, &[], "", cx)), Step::Note(_)), "{act} must not build on a red preflight");
    }
    let foot = cx.update(|cx| red.foot(&[], "", cx));
    assert!(foot.iter().filter(|a| a.id == "apk" || a.id == "aab").all(|a| !a.enabled));
    let mut green = ReleaseSheet::new("/p".into());
    green.parse(&plan(true));
    let Step::Confirm { then, .. } = cx.update(|cx| green.act("apk", None, &[], "", cx)) else { panic!("apk must confirm first") };
    assert_eq!(*then, Step::Call { channel: "ccm:release-build-start", args: vec![json!({ "root": "/p", "variant": "release", "artifact": "apk", "app": "/p" })] });
    green.set_tab("noAds");
    let Step::Confirm { then, .. } = cx.update(|cx| green.act("aab", None, &[], "", cx)) else { panic!("aab must confirm first") };
    assert!(matches!(*then, Step::Call { channel: "ccm:release-build-start", ref args } if args[0]["variant"] == "noAds" && args[0]["artifact"] == "aab"));
}

#[gpui::test]
fn layout_preview_renders_through_core_and_reports_failures(cx: &mut TestAppContext) {
    let fake = Arc::new(
        FakeChannels::default()
            .with("ccm:layout-status", json!({ "jar": true, "bundle": { "state": "ready" }, "jdk": { "ok": true }, "daemon": "ready" }))
            .with(
                "ccm:layout-render",
                json!({ "ok": true, "width": 540, "height": 1200, "renderMs": 90, "cached": false, "pngUrl": "http://127.0.0.1:9/t/a.png", "diagnostics": [{ "severity": "error", "message": "bad attr" }] }),
            ),
    );
    globals(cx, fake.clone());
    let sheet = cx.new(|cx| SheetView::new(LayoutSheet::new("/p".into(), "/p/res/layout/a.xml".into(), false), cx));
    cx.run_until_parked();
    assert_eq!(sheet.read_with(cx, |s, cx| s.field_text(cx)), "/p/res/layout/a.xml");
    sheet.update(cx, |s, cx| s.trigger("render", None, None, cx));
    cx.run_until_parked();
    let r = calls(&fake, "ccm:layout-render");
    assert_eq!((r.len(), r[0][0]["file"].clone(), r[0][0]["device"]["width"].clone()), (1, json!("/p/res/layout/a.xml"), json!(1080)));
    let rows = sheet.read_with(cx, |s, cx| s.model().rows(cx));
    assert!(rows.iter().any(|r| r.id == "image") && rows.iter().any(|r| r.id == "diag:0"));
    fake.set("ccm:layout-render", json!({ "ok": false, "code": "bundle-missing" }));
    sheet.update(cx, |s, cx| s.trigger("render", None, None, cx));
    cx.run_until_parked();
    sheet.read_with(cx, |s, _| assert_eq!(s.model().error.as_ref().map(|e| e.0.as_str()), Some("bundle-missing")));
    assert_eq!(fake.called("ccm:layout-download"), 0);
}

#[gpui::test]
fn drawable_tab_uses_the_drawable_channel_and_download_needs_confirm(cx: &mut TestAppContext) {
    let fake = Arc::new(
        FakeChannels::default()
            .with("ccm:layout-status", json!({ "jar": true, "bundle": { "state": "missing" }, "jdk": { "ok": true }, "daemon": "" }))
            .with("ccm:drawable-render", json!({ "ok": true, "kind": "vector", "width": 1080, "height": 2400, "renderMs": 5, "swatches": [{ "state": "pressed", "color": "#ff0000" }] })),
    );
    globals(cx, fake.clone());
    let sheet = cx.new(|cx| SheetView::new(LayoutSheet::new("/p".into(), "/p/d.xml".into(), false), cx));
    cx.run_until_parked();
    sheet.update(cx, |s, cx| s.set_tab("drawable", cx));
    cx.run_until_parked();
    let mut m = LayoutSheet::new("/p".into(), "/p/d.xml".into(), true);
    m.parse(&json!({ "jar": true, "bundle": { "state": "missing" } }));
    let Step::Confirm { then, .. } = cx.update(|cx| m.act("download", None, &[], "", cx)) else { panic!("download must confirm") };
    assert_eq!(*then, Step::Call { channel: "ccm:layout-download", args: Vec::new() });
    let step = cx.update(|cx| m.act("render", None, &[], "/p/d.xml", cx));
    assert!(matches!(step, Step::Call { channel: "ccm:drawable-render", .. }));
    assert_eq!(fake.called("ccm:drawable-render") + fake.called("ccm:layout-download"), 0);
}

#[gpui::test]
fn flutter_preview_lists_entries_and_starts_only_after_a_confirm(cx: &mut TestAppContext) {
    let scan = json!({ "flutter": true, "root": "/p", "entries": [{ "id": "w1", "file": "lib/a.dart", "line": 3, "symbol": "A", "label": "A" }, { "id": "w2", "file": "lib/b.dart", "line": 9, "symbol": "B", "label": "B", "skipped": "needs-args" }] });
    let fake = Arc::new(FakeChannels::default().with("ccm:fwp-scan", scan).with("ccm:fwp-show", json!({ "ok": true })));
    globals(cx, fake.clone());
    let sheet = cx.new(|cx| SheetView::new(FlutterPreviewSheet::new("/p".into()), cx));
    cx.run_until_parked();
    assert_eq!(calls(&fake, "ccm:fwp-scan"), vec![vec![json!("/p"), json!(true)]]);
    assert_eq!(sheet.read_with(cx, |s, cx| s.model().rows(cx)).len(), 2);
    let mut m = FlutterPreviewSheet::new("/p".into());
    let Step::Confirm { then, .. } = cx.update(|cx| m.act("start", None, &[], "emulator-5554", cx)) else { panic!("start must confirm") };
    assert_eq!(*then, Step::Call { channel: "ccm:fwp-start", args: vec![json!("/p"), json!("emulator-5554"), Value::Null] });
    assert!(matches!(cx.update(|cx| m.act("start", None, &[], "bad id", cx)), Step::Note(_)));
    assert_eq!(fake.called("ccm:fwp-start"), 0);
    let ev = ChannelEvent { name: "ccm:fwp-state".into(), payload: json!({ "state": "ready", "current": "w1", "entries": [] }) };
    cx.update(|cx| m.event(&ev, cx));
    assert_eq!(m.snap.current.as_deref(), Some("w1"));
    sheet.update(cx, |s, cx| s.trigger("show", Some("w1"), None, cx));
    cx.run_until_parked();
    assert_eq!(calls(&fake, "ccm:fwp-show"), vec![vec![json!("w1")]]);
}

#[gpui::test]
fn only_one_secret_is_revealed_at_a_time(cx: &mut TestAppContext) {
    let fake = Arc::new(
        FakeChannels::default()
            .with("ccm:env-check", json!({ "ok": true, "files": [{ "name": ".env", "rows": [{ "key": "A", "status": "ok" }, { "key": "B", "status": "ok" }] }] }))
            .with("ccm:env-reveal", json!({ "ok": true, "value": "v" })),
    );
    globals(cx, fake.clone());
    let sheet = cx.new(|cx| SheetView::new(EnvSheet::new("/p".into()), cx));
    cx.run_until_parked();
    for k in ["A", "B"] {
        sheet.update(cx, |s, cx| s.trigger("reveal", Some(&format!(".env\u{1f}{k}")), None, cx));
        cx.run_until_parked();
    }
    let rows = sheet.read_with(cx, |s, cx| s.model().rows(cx));
    assert_eq!((detail(&rows, ".env\u{1f}A"), detail(&rows, ".env\u{1f}B")), ("********".to_owned(), "v".to_owned()));

    let cfg = cx.new(|cx| SheetView::new(ConfigSheet::new("/p".into(), Some("c1".into())), cx));
    fake.set("ccm:run-configs", configs());
    cfg.update(cx, |s, cx| s.reload(cx));
    cx.run_until_parked();
    for k in ["API_KEY", "REGION"] {
        cfg.update(cx, |s, cx| s.trigger("reveal", Some(&format!("env:{k}")), None, cx));
    }
    let rows = cfg.read_with(cx, |s, cx| s.model().rows(cx));
    assert_eq!((detail(&rows, "env:API_KEY"), detail(&rows, "env:REGION")), ("********".to_owned(), "eu".to_owned()));
}

#[gpui::test]
fn dirty_config_asks_before_pick_or_reload_and_cancel_keeps_the_draft(cx: &mut TestAppContext) {
    globals(cx, Arc::new(FakeChannels::default()));
    let mut m = ConfigSheet::new("/p".into(), Some("c1".into()));
    m.parse(&configs());
    cx.update(|cx| {
        m.act("edit", Some("f:flavor"), &[], "", cx);
        assert!(matches!(m.act("apply", None, &[], "prod", cx), Step::Seq(_)));
    });
    assert!(m.dirty);
    let Step::Confirm { then, .. } = cx.update(|cx| m.act("pick", Some("cfg:1"), &[], "", cx)) else { panic!("pick must confirm") };
    assert_eq!(*then, Step::Call { channel: "ccm:run-configs", args: vec![json!("/p")] });
    assert_eq!((m.sel, m.dirty), (0, true));
    let Step::Confirm { then, .. } = cx.update(|cx| m.act("reload", None, &[], "", cx)) else { panic!("reload must confirm") };
    assert_eq!(*then, Step::Reload);
    assert!(m.dirty);
    cx.update(|cx| m.act("pick", Some("cfg:1"), &[], "", cx));
    let reply = Ok(configs());
    cx.update(|cx| m.replied("pick", &reply, cx));
    assert_eq!((m.sel, m.dirty), (1, false));
    let step = cx.update(|cx| m.act("pick", Some("cfg:0"), &[], "", cx));
    assert_eq!((step, m.sel), (Step::Nothing, 0));
}

#[gpui::test]
fn a_config_changed_elsewhere_is_not_overwritten_on_the_first_save(cx: &mut TestAppContext) {
    let fake = Arc::new(FakeChannels::default().with("ccm:run-configs", configs()).with("ccm:run-config-save", json!({ "id": "c1", "name": "main", "type": "flutter", "flavor": "prod" })));
    globals(cx, fake.clone());
    let sheet = cx.new(|cx| SheetView::new(ConfigSheet::new("/p".into(), Some("c1".into())), cx));
    cx.run_until_parked();
    sheet.update(cx, |s, cx| {
        s.trigger("edit", Some("f:flavor"), None, cx);
        s.set_field("prod", cx);
        s.trigger("apply", None, None, cx);
    });
    let mut moved = configs();
    moved[0]["args"] = json!("--from-elsewhere");
    fake.set("ccm:run-configs", moved);
    let save = |cx: &mut TestAppContext| {
        sheet.update(cx, |s, cx| s.trigger("save", None, None, cx));
        cx.run_until_parked();
    };
    save(cx);
    assert_eq!(fake.called("ccm:run-config-save"), 0);
    sheet.read_with(cx, |s, _| assert!(s.model().dirty));
    save(cx);
    assert_eq!(fake.called("ccm:run-config-save"), 1);
    sheet.read_with(cx, |s, _| assert!(!s.model().dirty));
}

#[gpui::test]
fn closing_the_flutter_sheet_stops_a_started_preview_once(cx: &mut TestAppContext) {
    let fake = Arc::new(FakeChannels::default().with("ccm:fwp-stop", json!({ "ok": true })));
    globals(cx, fake.clone());
    let mut m = FlutterPreviewSheet::new("/p".into());
    assert!(m.shutdown().is_none());
    cx.update(|cx| m.act("start", None, &[], "emulator-5554", cx));
    let reply = Ok(json!({ "ok": true }));
    cx.update(|cx| m.replied("start", &reply, cx));
    m.shutdown().expect("started preview is stopped").join().expect("join");
    assert_eq!(fake.called("ccm:fwp-stop"), 1);
    assert!(m.shutdown().is_none());
    drop(m);
    assert_eq!(fake.called("ccm:fwp-stop"), 1);
}
