use gpui::{Modifiers, TestAppContext, px, size};
use orrery_win::features::settings::{AboutInfo, SettingsEvent, SettingsPage, SettingsView};
use orrery_win::vm::channels::{ChannelHub, FakeChannels};
use orrery_win::window::main_win::install_globals;
use serde_json::{Value, json};
use std::cell::Cell;
use std::rc::Rc;
use std::sync::Arc;

fn open(cx: &mut TestAppContext, page: SettingsPage, phones: Value) -> (Arc<FakeChannels>, gpui::Entity<SettingsView>, &mut gpui::VisualTestContext) {
    let fake = Arc::new(
        FakeChannels::default()
            .with("ccm:remote-status", json!({ "enabled": true, "devices": phones }))
            .with("ccm:telegram-state", json!({ "configured": false, "keychain": true }))
            .with("ccm:dev-snapshot", json!({ "devices": [] })),
    );
    let hub = fake.clone();
    cx.update(|cx| {
        install_globals(&orrery_win::boot::args::StartOpts { prefs: false, ..Default::default() }, false, cx);
        cx.set_global(ChannelHub(hub));
    });
    let (view, vcx) = cx.add_window_view(move |_, cx| SettingsView::new(page, Vec::new(), AboutInfo::default(), cx));
    vcx.simulate_resize(size(px(1400.0), px(1000.0)));
    vcx.run_until_parked();
    (fake, view, vcx)
}

fn click(cx: &mut gpui::VisualTestContext, id: &'static str) {
    let at = cx.debug_bounds(id).unwrap_or_else(|| panic!("{id} is not drawn")).center();
    cx.simulate_click(at, Modifiers::none());
    cx.run_until_parked();
}

#[gpui::test]
fn the_phone_page_lists_phones_at_once_and_one_click_shows_the_code(cx: &mut TestAppContext) {
    let (_fake, view, cx) = open(cx, SettingsPage::Remote, json!([{ "deviceId": "p1", "name": "Pixel", "state": "idle", "role": "full" }]));
    assert!(cx.debug_bounds("w10-phone-name-0").is_some());
    let asked = Rc::new(Cell::new(0));
    let n = asked.clone();
    cx.update(|_, cx| {
        cx.subscribe(&view, move |_, ev: &SettingsEvent, _| {
            if matches!(ev, SettingsEvent::PairPhone) {
                n.set(n.get() + 1);
            }
        })
        .detach();
    });
    click(cx, "k1-phone-new");
    assert_eq!(asked.get(), 1);
}

#[gpui::test]
fn the_devices_page_can_start_wifi_pairing(cx: &mut TestAppContext) {
    let (_fake, view, cx) = open(cx, SettingsPage::Devices, json!([]));
    let asked = Rc::new(Cell::new(0));
    let n = asked.clone();
    cx.update(|_, cx| {
        cx.subscribe(&view, move |_, ev: &SettingsEvent, _| {
            if matches!(ev, SettingsEvent::PairDevice) {
                n.set(n.get() + 1);
            }
        })
        .detach();
    });
    click(cx, "k1-device-pair");
    assert_eq!(asked.get(), 1);
}

#[gpui::test]
fn every_telegram_tab_offers_connect_until_a_bot_is_saved(cx: &mut TestAppContext) {
    let (fake, _view, cx) = open(cx, SettingsPage::Telegram, json!([]));
    for tab in ["set-tab-times", "set-tab-routes", "set-tab-templates", "set-tab-bot"] {
        click(cx, tab);
        assert!(cx.debug_bounds("k1-notify-tele").is_some(), "{tab}");
    }
    click(cx, "k1-notify-tele");
    assert_eq!(fake.called("ccm:telegram-check-token"), 0);
    assert_eq!(fake.called("ccm:telegram-set"), 0);
}
