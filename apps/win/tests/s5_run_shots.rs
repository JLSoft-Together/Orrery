use gpui::{AppContext, TestAppContext};
use orrery_win::boot::args::StartOpts;
use orrery_win::features::run::{BUILD_SETTLE, SETTLE, ShotVariant, ShotsSheet};
use orrery_win::ui::kit::{SheetModel, SheetView, Step};
use orrery_win::vm::channels::{ChannelEvent, ChannelHub, Channels, FakeChannels, Reply};
use orrery_win::vm::status::Status;
use orrery_win::window::main_win::install_globals;
use serde_json::{Value, json};
use std::sync::Arc;
use std::time::Duration;

fn globals(cx: &mut TestAppContext, fake: Arc<FakeChannels>) {
    cx.update(|cx| {
        install_globals(&StartOpts { prefs: false, ..Default::default() }, false, cx);
        cx.set_global(ChannelHub(fake));
    });
}

fn calls(fake: &FakeChannels, channel: &str) -> Vec<Vec<Value>> {
    fake.calls().into_iter().filter(|(c, _)| c == channel).map(|(_, a)| a).collect()
}

fn devices() -> Value {
    json!([
        { "id": "a1", "name": "Pixel", "platform": "android", "state": "ready" },
        { "id": "a2", "name": "Tab", "platform": "android", "state": "ready" },
        { "id": "off", "name": "Old", "platform": "android", "state": "offline" },
        { "id": "ios", "name": "Phone", "platform": "ios", "state": "ready" }
    ])
}

fn shots_fake() -> Arc<FakeChannels> {
    Arc::new(
        FakeChannels::default()
            .with("ccm:run-devices", devices())
            .with("ccm:dev-variant", json!({ "ok": true }))
            .with("ccm:dev-screencap", json!({ "ok": true, "png": "data:image/png;base64,aGVsbG8=", "width": 1, "height": 1 })),
    )
}

fn temp_dir(tag: &str) -> std::path::PathBuf {
    std::env::temp_dir().join(format!("orrery-win-s5-{tag}-{}", std::process::id()))
}

#[gpui::test]
fn shots_capture_each_ready_android_device_without_touching_settings(cx: &mut TestAppContext) {
    let fake = shots_fake();
    globals(cx, fake.clone());
    let dir = temp_dir("plain");
    let sheet = cx.new(|cx| SheetView::new(ShotsSheet::new(fake.clone(), dir.clone(), true), cx));
    cx.run_until_parked();
    assert_eq!(sheet.read_with(cx, |s, _| s.selected()), ["a1", "a2"]);
    sheet.update(cx, |s, cx| s.trigger("capture", None, None, cx));
    cx.run_until_parked();
    assert_eq!(calls(&fake, "ccm:dev-screencap"), vec![vec![json!("a1")], vec![json!("a2")]]);
    assert_eq!(fake.called("ccm:dev-variant"), 0);
    sheet.read_with(cx, |s, cx| {
        assert!(!s.model().running() && !s.busy());
        assert!(s.model().rows(cx).iter().all(|r| r.status.as_ref().is_some_and(|st| st.0 == Status::Done)));
        assert!(s.model().image().is_some());
    });
    let _ = std::fs::remove_dir_all(dir);
}

#[gpui::test]
fn shots_with_a_variant_confirm_then_apply_settle_capture_and_restore(cx: &mut TestAppContext) {
    let fake = shots_fake();
    globals(cx, fake.clone());
    let dir = temp_dir("dark");
    let window = cx.add_window(|_, cx| SheetView::new(ShotsSheet::new(fake.clone(), dir.clone(), true), cx));
    cx.run_until_parked();
    window.update(cx, |s, window, cx| {
        s.set_tab("dark", cx);
        s.toggle("a2", cx);
        s.toggle("a2", cx);
        s.trigger("capture", None, Some(window), cx);
    })
    .expect("window");
    cx.run_until_parked();
    assert_eq!(fake.called("ccm:dev-variant"), 0);
    assert!(cx.has_pending_prompt());
    cx.simulate_prompt_answer("Capture");
    cx.run_until_parked();
    assert_eq!(calls(&fake, "ccm:dev-variant"), vec![vec![json!({ "op": "apply", "id": "a1", "night": true })]]);
    assert_eq!(fake.called("ccm:dev-screencap"), 0);
    for _ in 0..2 {
        cx.executor().advance_clock(SETTLE);
        cx.run_until_parked();
    }
    let ops: Vec<(Value, Value)> = calls(&fake, "ccm:dev-variant").iter().map(|a| (a[0]["op"].clone(), a[0]["id"].clone())).collect();
    assert_eq!(ops, [(json!("apply"), json!("a1")), (json!("restore"), json!("a1")), (json!("apply"), json!("a2")), (json!("restore"), json!("a2"))]);
    assert_eq!(fake.called("ccm:dev-screencap"), 2);
    let _ = std::fs::remove_dir_all(dir);
}

#[gpui::test]
fn closing_shots_mid_run_restores_the_device(cx: &mut TestAppContext) {
    let fake = shots_fake();
    globals(cx, fake.clone());
    let mut model = ShotsSheet::new(fake.clone(), temp_dir("close"), true);
    model.variant = ShotVariant::Dark;
    model.parse(&devices());
    cx.update(|cx| {
        model.act("capture", None, &["a1".to_owned()], "", cx);
        model.replied("go", &Ok(Value::Null), cx);
    });
    drop(model);
    for _ in 0..200 {
        if fake.called("ccm:dev-variant") > 0 {
            break;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    assert_eq!(calls(&fake, "ccm:dev-variant"), vec![vec![json!({ "op": "restore", "id": "a1" })]]);
}

fn dark_run(cx: &mut TestAppContext, fake: Arc<FakeChannels>, tag: &str) -> ShotsSheet {
    let mut model = ShotsSheet::new(fake, temp_dir(tag), true);
    model.variant = ShotVariant::Dark;
    model.parse(&devices());
    cx.update(|cx| {
        model.act("capture", None, &["a1".to_owned()], "", cx);
        model.replied("go", &Ok(Value::Null), cx);
    });
    model
}

fn reply(cx: &mut TestAppContext, model: &mut ShotsSheet, v: Value) -> Step {
    cx.update(|cx| model.replied("capture", &Ok(v), cx))
}

fn row(cx: &mut TestAppContext, model: &ShotsSheet) -> orrery_win::ui::kit::SheetRow {
    cx.update(|cx| model.rows(cx).into_iter().find(|r| r.id == "a1").expect("row"))
}

#[gpui::test]
fn shots_apply_errors_that_changed_nothing_skip_restore(cx: &mut TestAppContext) {
    let fake = shots_fake();
    globals(cx, fake.clone());
    for error in [json!({ "ok": false, "error": "not-connected" }), json!({ "ok": false, "error": "apply-failed", "detail": "restored" })] {
        let mut model = dark_run(cx, fake.clone(), "skip");
        assert!(matches!(reply(cx, &mut model, error), Step::Note(_)));
        let r = row(cx, &model);
        assert!(!model.running() && model.stuck.is_empty() && r.wrap);
        let detail = r.detail.unwrap_or_default();
        assert!(!detail.contains("not-connected") && !detail.contains("apply-failed"), "{detail}");
    }
    let mut model = dark_run(cx, fake.clone(), "retry");
    let step = reply(cx, &mut model, json!({ "ok": false, "error": "apply-failed", "detail": "restore-failed" }));
    assert!(matches!(&step, Step::Call { args, .. } if args[0]["op"] == "restore"));
}

#[gpui::test]
fn shots_unplugged_device_is_marked_not_restored(cx: &mut TestAppContext) {
    let fake = shots_fake();
    globals(cx, fake.clone());
    let mut model = dark_run(cx, fake.clone(), "unplug");
    reply(cx, &mut model, json!({ "ok": true }));
    cx.update(|cx| model.replied("settle", &Ok(Value::Null), cx));
    let step = reply(cx, &mut model, json!({ "ok": false, "error": "not-connected" }));
    assert!(matches!(&step, Step::Call { args, .. } if args[0]["op"] == "restore"));
    let note = reply(cx, &mut model, json!({ "ok": false, "error": "not-connected" }));
    assert!(matches!(&note, Step::Note(n) if n.contains("Pixel")));
    assert_eq!(model.stuck, ["a1"]);
    assert_eq!(row(cx, &model).status.map(|s| s.0), Some(Status::Error));
}

#[gpui::test]
fn shots_unknown_error_codes_are_not_shown_raw_and_send_needs_an_agent(cx: &mut TestAppContext) {
    let fake = shots_fake();
    globals(cx, fake.clone());
    let mut model = dark_run(cx, fake.clone(), "unknown");
    reply(cx, &mut model, json!({ "ok": false, "error": "zz-new" }));
    assert!(!row(cx, &model).detail.unwrap_or_default().contains("zz-new"));
    let mut alone = ShotsSheet::new(fake, temp_dir("alone"), false);
    alone.parse(&devices());
    alone.shots.insert("a1".into(), orrery_win::features::run::Shot::Done("/tmp/x.png".into()));
    let r = row(cx, &alone);
    assert!(r.actions.iter().any(|a| a.id == "agent" && !a.enabled));
    assert!(matches!(cx.update(|cx| alone.act("agent", Some("a1"), &[], "", cx)), Step::Nothing));
}

struct Held {
    inner: Arc<FakeChannels>,
    entered: std::sync::Mutex<std::sync::mpsc::Sender<()>>,
    go: std::sync::Mutex<std::sync::mpsc::Receiver<()>>,
}

impl Channels for Held {
    fn call(&self, channel: &str, args: &[Value]) -> Reply {
        if args[0]["op"] == "apply" {
            let _ = self.entered.lock().expect("lock").send(());
            let _ = self.go.lock().expect("lock").recv();
        }
        self.inner.call(channel, args)
    }
}

#[test]
fn shots_closed_while_apply_is_in_flight_restores_after_it() {
    let fake = shots_fake();
    let model = ShotsSheet::new(fake.clone(), temp_dir("flight"), true);
    let (entered_tx, entered_rx) = std::sync::mpsc::channel();
    let (go_tx, go_rx) = std::sync::mpsc::channel();
    let hub = model.wrap_hub(Arc::new(Held { inner: fake.clone(), entered: entered_tx.into(), go: go_rx.into() }));
    let again = hub.clone();
    let apply = std::thread::spawn(move || hub.call("ccm:dev-variant", &[json!({ "op": "apply", "id": "a1", "night": true })]));
    entered_rx.recv().expect("entered");
    drop(model);
    go_tx.send(()).expect("go");
    apply.join().expect("join").expect("reply");
    let ops: Vec<Value> = calls(&fake, "ccm:dev-variant").iter().map(|a| a[0]["op"].clone()).collect();
    assert_eq!(ops, [json!("apply"), json!("restore")]);
    again.call("ccm:dev-variant", &[json!({ "op": "apply", "id": "a1", "night": true })]).expect("cancelled");
    assert_eq!(fake.called("ccm:dev-variant"), 2);
}

fn build_fake(install: Value) -> Arc<FakeChannels> {
    Arc::new(
        FakeChannels::default()
            .with("ccm:run-devices", devices())
            .with("ccm:run-configs", json!([{ "id": "c1", "name": "App debug", "type": "android" }]))
            .with("ccm:run-start", json!({ "ok": true, "sessionId": "s1" }))
            .with("ccm:run-stop", json!({ "ok": true }))
            .with("ccm:dev-install", install)
            .with("ccm:dev-open-app", json!({ "ok": true }))
            .with("ccm:dev-screencap", json!({ "ok": true, "png": "data:image/png;base64,aGVsbG8=", "width": 1, "height": 1 })),
    )
}

fn built(session: &str, state: &str) -> ChannelEvent {
    ChannelEvent {
        name: "ccm:run-event".into(),
        payload: json!({ "type": "session", "session": { "id": session, "state": state, "apk": { "path": "/b/app.apk", "applicationId": "com.ex" } } }),
    }
}

fn start_build(cx: &mut TestAppContext, fake: &Arc<FakeChannels>, tag: &str) -> gpui::WindowHandle<SheetView<ShotsSheet>> {
    let hub = fake.clone();
    let dir = temp_dir(tag);
    let window = cx.add_window(|_, cx| SheetView::new(ShotsSheet::new(hub, dir, true).with_build("/p".into(), Some("c1".into())), cx));
    cx.run_until_parked();
    window.update(cx, |s, window, cx| s.trigger("build", None, Some(window), cx)).expect("window");
    cx.run_until_parked();
    assert_eq!(fake.called("ccm:run-start"), 0);
    assert!(cx.has_pending_prompt());
    cx.simulate_prompt_answer("Build and install");
    cx.run_until_parked();
    assert_eq!(calls(fake, "ccm:run-start"), vec![vec![json!({ "root": "/p", "configId": "c1", "deviceId": "a1", "buildOnly": true })]]);
    assert_eq!(fake.called("ccm:dev-install"), 0);
    window
}

fn publish(cx: &mut TestAppContext, event: ChannelEvent) {
    cx.update(|cx| orrery_win::vm::channels::publish(&event.name.clone(), event.payload, cx));
    cx.run_until_parked();
}

fn no_destructive_calls(fake: &FakeChannels) {
    for channel in ["ccm:dev-reinstall", "ccm:dev-clear-data", "ccm:dev-uninstall"] {
        assert_eq!(fake.called(channel), 0, "{channel}");
    }
}

#[gpui::test]
fn build_shots_install_and_open_every_device_then_capture(cx: &mut TestAppContext) {
    let fake = build_fake(json!({ "ok": true }));
    globals(cx, fake.clone());
    let window = start_build(cx, &fake, "build");
    publish(cx, built("other", "stopped"));
    publish(cx, built("s1", "building"));
    assert_eq!(fake.called("ccm:dev-install"), 0);
    publish(cx, built("s1", "stopped"));
    assert_eq!(calls(&fake, "ccm:dev-install"), vec![vec![json!("a1"), json!("/b/app.apk")], vec![json!("a2"), json!("/b/app.apk")]]);
    assert_eq!(calls(&fake, "ccm:dev-open-app"), vec![vec![json!("a1"), json!("com.ex")], vec![json!("a2"), json!("com.ex")]]);
    assert_eq!(fake.called("ccm:dev-screencap"), 0);
    cx.executor().advance_clock(BUILD_SETTLE);
    cx.run_until_parked();
    assert_eq!(fake.called("ccm:dev-screencap"), 2);
    window.update(cx, |s, _, cx| {
        assert!(!s.model().running() && !s.busy());
        assert!(s.model().rows(cx).iter().all(|r| r.status.as_ref().is_some_and(|st| st.0 == Status::Done)));
    })
    .expect("window");
    no_destructive_calls(&fake);
}

#[gpui::test]
fn build_shots_report_a_signature_mismatch_and_never_remove_the_app(cx: &mut TestAppContext) {
    let fake = build_fake(json!({ "ok": false, "error": "signature" }));
    globals(cx, fake.clone());
    let window = start_build(cx, &fake, "sig");
    publish(cx, built("s1", "stopped"));
    cx.executor().advance_clock(BUILD_SETTLE);
    cx.run_until_parked();
    assert_eq!(fake.called("ccm:dev-install"), 2);
    assert_eq!((fake.called("ccm:dev-open-app"), fake.called("ccm:dev-screencap")), (0, 0));
    window.update(cx, |s, _, cx| {
        assert!(!s.model().running() && !s.busy());
        let rows = s.model().rows(cx);
        assert!(rows.iter().all(|r| r.detail.as_deref().is_some_and(|d| d.contains("signed with another key"))), "{rows:?}");
    })
    .expect("window");
    no_destructive_calls(&fake);
}

#[gpui::test]
fn build_shots_closed_while_building_stop_the_build_and_install_nothing(cx: &mut TestAppContext) {
    let fake = build_fake(json!({ "ok": true }));
    globals(cx, fake.clone());
    let window = start_build(cx, &fake, "stop");
    window.update(cx, |_, window, _| window.remove_window()).expect("window");
    cx.run_until_parked();
    for _ in 0..200 {
        if fake.called("ccm:run-stop") > 0 {
            break;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    assert_eq!(calls(&fake, "ccm:run-stop"), vec![vec![json!("s1")]]);
    publish(cx, built("s1", "stopped"));
    assert_eq!(fake.called("ccm:dev-install"), 0);
}
