use gpui::{AppContext, TestAppContext};
use orrery_win::boot::args::StartOpts;
use orrery_win::features::settings::{AboutInfo, SettingsPage, SettingsView};
use orrery_win::vm::channels::{ChannelHub, FakeChannels, publish};
use orrery_win::window::main_win::install_globals;
use serde_json::{Value, json};
use std::sync::Arc;

const STATE: &str = "ccm:update-state";

fn available() -> Value {
    json!({"current": "5.0.0", "kind": "win", "canDownload": true, "phase": "available", "autoCheck": true,
        "release": {"version": "5.0.1", "notes": "fixes", "asset": {"name": "Orrery_Setup_5.0.1.exe", "size": 0}}})
}

fn view(cx: &mut TestAppContext, fake: Arc<FakeChannels>) -> gpui::Entity<SettingsView> {
    cx.update(|cx| {
        install_globals(&StartOpts { prefs: false, ..Default::default() }, false, cx);
        cx.set_global(ChannelHub(fake));
    });
    let v = cx.update(|cx| cx.new(|cx| SettingsView::new(SettingsPage::About, Vec::new(), AboutInfo::default(), cx)));
    cx.run_until_parked();
    v
}

#[gpui::test]
fn about_page_loads_update_state_and_check_stores_the_reply(cx: &mut TestAppContext) {
    let fake = Arc::new(FakeChannels::default().with(STATE, json!({"current": "5.0.0", "phase": "idle"})).with("ccm:update-check", available()));
    let v = view(cx, fake.clone());
    assert_eq!(fake.called(STATE), 1);
    assert!(v.read_with(cx, |s, _| s.update_snapshot()).is_some_and(|s| !s.has_release()));
    v.update(cx, |s, cx| s.update_call("ccm:update-check", Vec::new(), cx));
    cx.run_until_parked();
    let snap = v.read_with(cx, |s, _| s.update_snapshot()).unwrap();
    assert!(snap.has_release());
    assert_eq!(snap.version.as_deref(), Some("5.0.1"));
    assert_eq!(snap.percent(), None);
    assert_eq!(fake.called("ccm:update-check"), 1);
}

#[gpui::test]
fn update_event_replaces_the_state(cx: &mut TestAppContext) {
    let fake = Arc::new(FakeChannels::default().with(STATE, available()));
    let v = view(cx, fake);
    cx.update(|cx| {
        publish(
            "ccm:update-event",
            json!({"current": "5.0.0", "phase": "downloading", "release": available()["release"], "progress": {"received": 10, "total": 100, "bps": 5}}),
            cx,
        )
    });
    cx.run_until_parked();
    let snap = v.read_with(cx, |s, _| s.update_snapshot()).unwrap();
    assert!(snap.downloading());
    assert_eq!(snap.percent(), Some(10));
    cx.update(|cx| publish("ccm:other-event", json!({"phase": "idle"}), cx));
    cx.run_until_parked();
    assert!(v.read_with(cx, |s, _| s.update_snapshot()).unwrap().downloading());
}

#[gpui::test]
fn install_needs_ready_then_a_confirm_before_the_channel_is_called(cx: &mut TestAppContext) {
    let mut ready = available();
    ready["phase"] = json!("ready");
    let fake = Arc::new(FakeChannels::default().with(STATE, available()).with("ccm:update-install", json!({"phase": "installing", "release": available()["release"]})));
    let v = view(cx, fake.clone());
    v.update(cx, |s, cx| s.request_install(cx));
    assert!(!v.read_with(cx, |s, _| s.update_confirm_open()));
    cx.update(|cx| publish("ccm:update-event", ready, cx));
    cx.run_until_parked();
    v.update(cx, |s, cx| s.request_install(cx));
    assert!(v.read_with(cx, |s, _| s.update_confirm_open()));
    assert_eq!(fake.called("ccm:update-install"), 0);
    v.update(cx, |s, cx| s.dismiss_install(cx));
    assert!(!v.read_with(cx, |s, _| s.update_confirm_open()));
    assert_eq!(fake.called("ccm:update-install"), 0);
    v.update(cx, |s, cx| {
        s.request_install(cx);
        s.confirm_install(cx);
    });
    cx.run_until_parked();
    assert_eq!(fake.called("ccm:update-install"), 1);
    assert!(!v.read_with(cx, |s, _| s.update_confirm_open()));
    assert!(v.read_with(cx, |s, _| s.update_snapshot()).unwrap().installing());
}

#[gpui::test]
fn page_only_release_never_opens_the_install_confirm(cx: &mut TestAppContext) {
    let mut s = available();
    s["phase"] = json!("ready");
    s["error"] = json!("no-digest");
    let v = view(cx, Arc::new(FakeChannels::default().with(STATE, s)));
    v.update(cx, |s, cx| s.request_install(cx));
    assert!(!v.read_with(cx, |s, _| s.update_confirm_open()));
}

#[gpui::test]
fn second_call_while_one_is_pending_is_ignored(cx: &mut TestAppContext) {
    let fake = Arc::new(FakeChannels::default().with(STATE, available()).with("ccm:update-check", available()).with("ccm:update-download", available()));
    let v = view(cx, fake.clone());
    v.update(cx, |s, cx| {
        s.update_call("ccm:update-check", Vec::new(), cx);
        s.update_call("ccm:update-download", Vec::new(), cx);
    });
    cx.run_until_parked();
    assert_eq!(fake.called("ccm:update-check"), 1);
    assert_eq!(fake.called("ccm:update-download"), 0);
    v.update(cx, |s, cx| s.update_call("ccm:update-download", Vec::new(), cx));
    cx.run_until_parked();
    assert_eq!(fake.called("ccm:update-download"), 1);
}

#[gpui::test]
fn about_page_renders_every_phase_and_the_confirm_dialog(cx: &mut TestAppContext) {
    let fake = Arc::new(FakeChannels::default().with(STATE, available()));
    cx.update(|cx| {
        install_globals(&StartOpts { prefs: false, ..Default::default() }, false, cx);
        cx.set_global(ChannelHub(fake));
    });
    let (v, vcx) = cx.add_window_view(|_, cx| SettingsView::new(SettingsPage::About, Vec::new(), AboutInfo::default(), cx));
    vcx.run_until_parked();
    let release = available()["release"].clone();
    let phases = [
        json!({"phase": "downloading", "release": release, "progress": {"received": 50, "total": 100, "bps": 10}}),
        json!({"phase": "downloading", "release": release, "progress": {"received": 50, "total": 0, "bps": 10}}),
        json!({"phase": "ready", "release": release}),
        json!({"phase": "installing", "release": release}),
        json!({"phase": "error", "error": "signature", "release": release}),
        json!({"phase": "error", "error": "install", "release": release}),
        json!({"phase": "checking"}),
        json!({"phase": "none", "checkedAt": 1_765_800_000_000u64, "kind": "dev"}),
    ];
    for p in phases {
        vcx.update(|_, cx| publish("ccm:update-event", p, cx));
        vcx.run_until_parked();
    }
    vcx.update(|_, cx| publish("ccm:update-event", json!({"phase": "ready", "release": release}), cx));
    vcx.run_until_parked();
    v.update(vcx, |s, cx| s.request_install(cx));
    vcx.run_until_parked();
    assert!(v.read_with(vcx, |s, _| s.update_confirm_open()));
}
