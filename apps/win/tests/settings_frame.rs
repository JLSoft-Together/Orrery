use gpui::{TestAppContext, VisualTestContext};
use orrery_win::boot::args::StartOpts;
use orrery_win::features::settings::{AboutInfo, FLASH_MS, SettingsPage, SettingsView, win_env};
use orrery_win::vm::channels::ChannelHub;
use orrery_win::vm::fixture_channels::sample;
use orrery_win::vm::prefs_store;
use orrery_win::window::main_win::install_globals;
use serde_json::json;
use std::sync::Arc;
use std::time::Duration;

fn open(cx: &mut TestAppContext, page: SettingsPage) -> (gpui::Entity<SettingsView>, &mut VisualTestContext) {
    cx.update(|cx| {
        install_globals(&StartOpts { prefs: false, ..Default::default() }, false, cx);
        cx.set_global(ChannelHub(Arc::new(sample())));
    });
    let (view, vcx) = cx.add_window_view(|_, cx| SettingsView::new(page, Vec::new(), AboutInfo::default(), cx));
    vcx.run_until_parked();
    (view, vcx)
}

#[gpui::test]
fn locked_page_reports_its_lock_and_search_skips_it(cx: &mut TestAppContext) {
    let (set, cx) = open(cx, SettingsPage::General);
    assert!(set.read_with(cx, |s, _| s.lock().is_none()));
    set.update(cx, |s, cx| {
        s.set_env(core_vm::settings::SettingsEnv { remote: false, devices: false, ..win_env() }, cx);
        s.set_page(SettingsPage::Remote, cx);
    });
    let lock = set.read_with(cx, |s, _| s.lock()).expect("remote locked");
    assert_eq!(lock.reason_key, "v117set.lock.remote.reason");
    set.update(cx, |s, cx| s.set_query("adb", cx));
    let ids = set.read_with(cx, |s, cx| s.search_hits(cx).into_iter().map(|h| h.page).collect::<Vec<_>>());
    assert!(!ids.iter().any(|p| p == "devices"));
    assert!(!set.update(cx, |s, cx| s.jump_first(cx)));
    set.update(cx, |s, cx| s.set_page(SettingsPage::General, cx));
    assert!(set.read_with(cx, |s, _| s.lock().is_none()));
}

#[gpui::test]
fn enter_jumps_to_first_hit_and_flash_expires(cx: &mut TestAppContext) {
    let (set, cx) = open(cx, SettingsPage::General);
    set.update(cx, |s, cx| s.set_query("account", cx));
    let first = set.read_with(cx, |s, cx| s.search_hits(cx).into_iter().next()).expect("hit");
    assert!(set.update(cx, |s, cx| s.jump_first(cx)));
    assert_eq!(set.read_with(cx, |s, _| s.page().id()), core_vm::settings::resolve_page(Some(&first.page)).unwrap());
    assert_eq!(set.read_with(cx, |s, _| s.flashing().map(str::to_owned)), Some(first.id));
    cx.executor().advance_clock(Duration::from_millis(u64::from(FLASH_MS) + 50));
    cx.run_until_parked();
    assert_eq!(set.read_with(cx, |s, _| s.flashing().map(str::to_owned)), None);
}

#[gpui::test]
fn last_page_is_remembered_and_alias_loads(cx: &mut TestAppContext) {
    let (set, cx) = open(cx, SettingsPage::General);
    set.update(cx, |s, cx| s.set_page(SettingsPage::Data, cx));
    cx.update(|_, cx| {
        assert_eq!(prefs_store::get(cx).settings_page.as_deref(), Some("data"));
        assert_eq!(SettingsView::remembered_page(cx), SettingsPage::Data);
        prefs_store::update(cx, |p| p.settings_page = Some("zzz".into()));
        assert_eq!(SettingsView::remembered_page(cx), SettingsPage::General);
    });
}

#[gpui::test]
fn the_device_input_switch_is_stored_by_the_core_and_read_back(cx: &mut TestAppContext) {
    let (set, cx) = open(cx, SettingsPage::General);
    let fake = Arc::new(sample().with("ccm:dev-agent-input", json!({ "ok": true })));
    cx.update(|_, cx| cx.set_global(ChannelHub(fake.clone())));
    set.update(cx, |s, cx| s.set_page(SettingsPage::Devices, cx));
    cx.run_until_parked();
    fake.set("ccm:dev-snapshot", json!({ "adb": "/a", "autoConnect": true, "agentInput": false, "devices": [] }));
    let b = cx.debug_bounds("settings-device-agent-input").expect("switch");
    cx.simulate_click(b.center(), gpui::Modifiers::default());
    cx.run_until_parked();
    let sent = |on: bool| fake.calls().into_iter().filter(|(c, a)| c == "ccm:dev-agent-input" && *a == vec![json!(on)]).count();
    assert_eq!((sent(false), sent(true)), (1, 0));
    let b = cx.debug_bounds("settings-device-agent-input").expect("switch");
    cx.simulate_click(b.center(), gpui::Modifiers::default());
    cx.run_until_parked();
    assert_eq!((sent(false), sent(true)), (1, 1));
}
