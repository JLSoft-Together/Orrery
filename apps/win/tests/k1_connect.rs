use gpui::{Modifiers, TestAppContext, px, size};
use orrery_win::features::settings::{AboutInfo, SettingsPage, SettingsView};
use orrery_win::vm::channels::{ChannelHub, FakeChannels};
use orrery_win::window::main_win::install_globals;
use serde_json::json;
use std::sync::Arc;

fn connections(cx: &mut TestAppContext) -> (Arc<FakeChannels>, &mut gpui::VisualTestContext) {
    let fake = Arc::new(
        FakeChannels::default()
            .with("ccm:remote-status", json!({ "enabled": false, "devices": [] }))
            .with("ccm:telegram-state", json!({ "configured": false, "keychain": true }))
            .with("ccm:dev-snapshot", json!({ "devices": [] }))
            .with("ccm:gh-accounts", json!({ "accounts": [] })),
    );
    let hub = fake.clone();
    cx.update(|cx| {
        install_globals(&orrery_win::boot::args::StartOpts { prefs: false, ..Default::default() }, false, cx);
        cx.set_global(ChannelHub(hub));
    });
    let (_view, vcx) = cx.add_window_view(move |_, cx| SettingsView::new(SettingsPage::Remote, Vec::new(), AboutInfo::default(), cx));
    vcx.simulate_resize(size(px(1400.0), px(3000.0)));
    vcx.run_until_parked();
    (fake, vcx)
}

fn click(cx: &mut gpui::VisualTestContext, id: &'static str) {
    let at = cx.debug_bounds(id).unwrap_or_else(|| panic!("{id} is not drawn")).center();
    cx.simulate_click(at, Modifiers::none());
    cx.run_until_parked();
}

#[gpui::test]
fn connections_show_four_cards_and_keep_the_old_parts_folded(cx: &mut TestAppContext) {
    let (_fake, cx) = connections(cx);
    for id in ["k1-card-phone", "k1-card-telegram", "k1-card-devices", "k1-card-github", "k1-manage"] {
        assert!(cx.debug_bounds(id).is_some(), "{id}");
    }
    assert!(cx.debug_bounds("k1-tele-more").is_none());
}

#[gpui::test]
fn the_telegram_card_opens_the_three_step_sheet_without_reading_anything(cx: &mut TestAppContext) {
    let (fake, cx) = connections(cx);
    click(cx, "k1-card-telegram");
    assert!(cx.debug_bounds("k1-tele-more").is_none());
    assert_eq!(fake.called("ccm:telegram-check-token"), 0);
    assert_eq!(fake.called("ccm:telegram-set"), 0);
}
