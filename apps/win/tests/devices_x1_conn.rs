use gpui::{AppContext, Entity, Modifiers, TestAppContext, VisualTestContext};
use orrery_win::boot::args::StartOpts;
use orrery_win::features::devices::{CaptureSheet, DevicesView, release_capture};
use orrery_win::ui::kit::SheetView;
use orrery_win::vm::channels::{ChannelHub, FakeChannels};
use orrery_win::vm::devices_conn::RowAction;
use orrery_win::vm::fixture_channels::sample;
use orrery_win::window::main_win::install_globals;
use serde_json::{Value, json};
use std::sync::Arc;

fn globals(cx: &mut TestAppContext, fake: Arc<FakeChannels>) {
    cx.update(|cx| {
        install_globals(&StartOpts { prefs: false, ..Default::default() }, false, cx);
        cx.set_global(ChannelHub(fake));
    });
}

fn snap() -> Value {
    json!({ "adb": "/a", "autoConnect": false, "devices": [
        { "id": "R58M", "state": "ready", "transport": "usb", "name": "Desk", "online": true },
        { "id": "10.0.0.2:5555", "state": "offline", "transport": "wifi", "name": "Shelf", "alias": "Shelf", "online": false }
    ] })
}

fn fake() -> FakeChannels {
    sample()
        .with("ccm:dev-snapshot", snap())
        .with("ccm:avd-list", json!({ "ok": true, "avds": [] }))
        .with("ccm:dev-hold", json!(true))
        .with("ccm:dev-alias", json!({ "ok": true }))
        .with("ccm:dev-auto-connect", json!({ "ok": true }))
        .with("ccm:dev-discover", json!({ "ok": false, "error": "mdns-unavailable" }))
        .with("ccm:dev-connect-many", json!([{ "id": "10.0.0.2:5555", "result": { "ok": false, "error": "connect-failed" } }]))
        .with("ccm:dev-disconnect", json!([{ "id": "x", "result": { "ok": true } }]))
        .with("ccm:dev-to-wifi", json!({ "ok": false, "error": "no-ip" }))
        .with("ccm:dev-remove", json!({ "ok": false, "error": "cancelled" }))
}

fn show(cx: &mut TestAppContext, fake: Arc<FakeChannels>) -> (Entity<DevicesView>, &mut VisualTestContext) {
    globals(cx, fake);
    let (v, cx) = cx.add_window_view(|_, cx| DevicesView::new(cx));
    cx.run_until_parked();
    (v, cx)
}

fn sent(fake: &FakeChannels, channel: &str) -> Vec<Vec<Value>> {
    fake.calls().into_iter().filter(|(c, _)| c == channel).map(|(_, a)| a).collect()
}

#[gpui::test]
fn the_page_holds_the_watcher_only_while_shown(cx: &mut TestAppContext) {
    let fake = Arc::new(fake());
    let (v, cx) = show(cx, fake.clone());
    assert_eq!(sent(&fake, "ccm:dev-hold"), [vec![json!(true)]]);
    v.update(cx, |v, cx| {
        v.set_shown(true, cx);
        v.set_shown(false, cx);
    });
    cx.run_until_parked();
    v.update(cx, |v, cx| v.set_shown(true, cx));
    cx.run_until_parked();
    assert_eq!(sent(&fake, "ccm:dev-hold"), [vec![json!(true)], vec![json!(false)], vec![json!(true)]]);
}

#[gpui::test]
fn rename_sends_only_a_changed_name(cx: &mut TestAppContext) {
    let fake = Arc::new(fake());
    let (v, cx) = show(cx, fake.clone());
    v.update(cx, |v, cx| {
        v.begin_rename("10.0.0.2:5555", None, cx);
        v.commit_rename(cx);
        v.begin_rename("R58M", None, cx);
        v.set_rename_text(&"n".repeat(65), cx);
        v.commit_rename(cx);
    });
    cx.run_until_parked();
    assert_eq!(fake.called("ccm:dev-alias"), 0);
    let at = cx.debug_bounds("devices.rename.R58M").expect("rename").center();
    cx.simulate_click(at, Modifiers::none());
    cx.run_until_parked();
    assert_eq!(v.read_with(cx, |v, _| v.renaming().map(str::to_owned)).as_deref(), Some("R58M"));
    cx.simulate_input("Bench");
    cx.simulate_keystrokes("enter");
    cx.run_until_parked();
    assert_eq!(sent(&fake, "ccm:dev-alias"), [vec![json!("R58M"), json!("Bench")]]);
}

#[gpui::test]
fn row_actions_send_core_shapes_and_report_the_first_failure(cx: &mut TestAppContext) {
    let fake = Arc::new(fake());
    let (v, cx) = show(cx, fake.clone());
    let run = |cx: &mut VisualTestContext, a: RowAction, id: &str| {
        v.update(cx, |v, cx| v.row_action(a, id, cx));
        cx.run_until_parked();
        v.read_with(cx, |v, _| v.note().map(str::to_owned))
    };
    assert!(run(cx, RowAction::ToWifi, "R58M").is_some_and(|n| n.contains("Wi-Fi address")));
    assert_eq!(run(cx, RowAction::Disconnect, "10.0.0.2:5555"), None);
    assert_eq!(run(cx, RowAction::Forget, "10.0.0.2:5555"), None);
    assert!(run(cx, RowAction::Reconnect, "10.0.0.2:5555").is_some_and(|n| n.contains("Could not connect")));
    assert!(!cx.has_pending_prompt());
    assert_eq!(sent(&fake, "ccm:dev-to-wifi"), [vec![json!("R58M")]]);
    assert_eq!(sent(&fake, "ccm:dev-disconnect"), [vec![json!(["10.0.0.2:5555"])]]);
    assert_eq!(sent(&fake, "ccm:dev-remove"), [vec![json!(["10.0.0.2:5555"])]]);
    assert!(!v.read_with(cx, |v, _| v.row_busy("R58M")));
}

#[gpui::test]
fn discover_remembered_and_auto_connect(cx: &mut TestAppContext) {
    let fake = Arc::new(fake());
    let (v, cx) = show(cx, fake.clone());
    v.update(cx, |v, cx| {
        v.discover(cx);
        v.discover(cx);
    });
    cx.run_until_parked();
    assert_eq!(fake.called("ccm:dev-discover"), 1);
    assert!(v.read_with(cx, |v, _| v.note().is_some_and(|n| n.contains("mDNS")) && !v.discovering()));
    v.update(cx, |v, cx| v.connect_remembered(cx));
    cx.run_until_parked();
    assert_eq!(sent(&fake, "ccm:dev-connect-many"), [vec![json!(["10.0.0.2:5555"])]]);
    v.update(cx, |v, cx| v.set_auto_connect(true, cx));
    cx.run_until_parked();
    assert!(v.read_with(cx, |v, _| v.auto_connect()));
    fake.set("ccm:dev-auto-connect", json!({ "ok": false, "error": "denied" }));
    v.update(cx, |v, cx| v.set_auto_connect(false, cx));
    cx.run_until_parked();
    assert!(v.read_with(cx, |v, _| v.auto_connect() && v.note().is_some()));
}

#[gpui::test]
fn emulator_wipe_leaves_the_question_to_the_core(cx: &mut TestAppContext) {
    let fake = Arc::new(fake().with("ccm:avd-list", json!({ "ok": true, "avds": [{ "name": "P", "displayName": "Pixel" }] })).with("ccm:avd-start", json!({ "ok": true })));
    let (v, cx) = show(cx, fake.clone());
    v.update(cx, |v, cx| v.start_avd("P", orrery_win::vm::devices::AvdMode::Wipe, cx));
    cx.run_until_parked();
    assert!(!cx.has_pending_prompt());
    assert_eq!(sent(&fake, "ccm:avd-start"), [vec![json!("P"), json!("wipe")]]);
}

fn capture(cx: &mut TestAppContext, fake: &Arc<FakeChannels>) -> Entity<SheetView<CaptureSheet>> {
    globals(cx, fake.clone());
    let sheet = cx.new(|cx| SheetView::new(CaptureSheet::new("emu-1".into(), "Pixel".into(), std::env::temp_dir().join("orrery-x1-cap")), cx));
    cx.update(|cx| release_capture(&sheet, cx));
    sheet
}

fn press(cx: &mut TestAppContext, sheet: &Entity<SheetView<CaptureSheet>>, act: &str) {
    sheet.update(cx, |s, cx| s.trigger(act, None, None, cx));
    cx.run_until_parked();
}

fn recorder() -> FakeChannels {
    FakeChannels::default()
        .with("ccm:dev-rec-start", json!({ "ok": true, "limitMs": 180000 }))
        .with("ccm:dev-rec-stop", json!({ "ok": true, "token": "t1", "durationMs": 1000 }))
        .with("ccm:dev-rec-cancel", json!({ "ok": true }))
        .with("ccm:dev-rec-discard", json!(true))
}

#[gpui::test]
fn recording_can_be_cancelled_and_a_clip_discarded(cx: &mut TestAppContext) {
    let fake = Arc::new(recorder());
    let sheet = capture(cx, &fake);
    press(cx, &sheet, "recStart");
    press(cx, &sheet, "recCancel");
    assert_eq!(sent(&fake, "ccm:dev-rec-cancel"), [vec![json!("emu-1")]]);
    assert!(sheet.read_with(cx, |s, _| !s.model().recording && s.model().token.is_none()));
    press(cx, &sheet, "recStart");
    press(cx, &sheet, "recStop");
    press(cx, &sheet, "recDiscard");
    assert_eq!(sent(&fake, "ccm:dev-rec-discard"), [vec![json!("t1")]]);
    assert!(sheet.read_with(cx, |s, _| s.model().token.is_none()));
    press(cx, &sheet, "recStart");
    press(cx, &sheet, "recStop");
    press(cx, &sheet, "recStart");
    assert_eq!(fake.called("ccm:dev-rec-discard"), 2);
    assert_eq!(fake.called("ccm:dev-rec-start"), 4);
    assert!(sheet.read_with(cx, |s, _| s.model().recording && s.model().token.is_none()));
}

#[gpui::test]
fn closing_the_capture_sheet_cancels_a_running_recording(cx: &mut TestAppContext) {
    let fake = Arc::new(recorder());
    let sheet = capture(cx, &fake);
    press(cx, &sheet, "recStart");
    cx.update(|_| drop(sheet));
    cx.update(|_| {});
    cx.run_until_parked();
    assert_eq!(sent(&fake, "ccm:dev-rec-cancel"), [vec![json!("emu-1")]]);
}
