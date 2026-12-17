use gpui::{TestAppContext, VisualTestContext, px, size};
use orrery_win::boot::args::StartOpts;
use orrery_win::features::settings::{AboutInfo, SettingsPage, SettingsView};
use orrery_win::vm::channels::ChannelHub;
use orrery_win::vm::fixture_channels::sample;
use orrery_win::vm::prefs_store;
use orrery_win::window::main_win::install_globals;
use std::sync::Arc;

fn open(cx: &mut TestAppContext, page: SettingsPage, w: f32) -> (gpui::Entity<SettingsView>, &mut VisualTestContext) {
    cx.update(|cx| {
        install_globals(&StartOpts { prefs: false, ..Default::default() }, false, cx);
        cx.set_global(ChannelHub(Arc::new(sample())));
    });
    let (view, vcx) = cx.add_window_view(|_, cx| SettingsView::new(page, Vec::new(), AboutInfo::default(), cx));
    vcx.simulate_resize(size(px(w), px(900.0)));
    vcx.run_until_parked();
    (view, vcx)
}

fn wh(cx: &mut VisualTestContext, sel: &'static str) -> gpui::Bounds<gpui::Pixels> {
    cx.debug_bounds(sel).unwrap_or_else(|| panic!("{sel} is not on screen"))
}

fn near(what: &str, got: gpui::Pixels, want: f32) {
    let got = f32::from(got);
    assert!((got - want).abs() <= 0.5, "{what}: {got} is not {want}");
}

#[gpui::test]
fn column_is_720_wide_and_centered_in_the_body(cx: &mut TestAppContext) {
    let (_, cx) = open(cx, SettingsPage::General, 1400.0);
    let col = wh(cx, "set-column");
    near("column width", col.size.width, 720.0);
    let body = wh(cx, "set-body");
    near("column centre", col.center().x - body.center().x, 0.0);
}

#[gpui::test]
fn column_keeps_a_32px_margin_when_the_window_is_narrow(cx: &mut TestAppContext) {
    let (_, cx) = open(cx, SettingsPage::General, 700.0);
    let col = wh(cx, "set-column");
    let body = wh(cx, "set-body");
    assert!(f32::from(col.left() - body.left()) >= 31.5, "left margin");
    assert!(f32::from(body.right() - col.right()) >= 31.5, "right margin");
    assert!(col.size.width < px(720.0));
}

#[gpui::test]
fn setting_rows_are_at_least_44_and_cards_are_stacked_groups(cx: &mut TestAppContext) {
    let (_, cx) = open(cx, SettingsPage::General, 1400.0);
    assert!(wh(cx, "set-cell").size.height >= px(43.5));
    let card = wh(cx, "set-card");
    let col = wh(cx, "set-column");
    assert!(card.size.width <= col.size.width + px(0.5));
}

#[gpui::test]
fn crumb_bar_is_48_and_nav_rows_are_at_least_32(cx: &mut TestAppContext) {
    let (_, cx) = open(cx, SettingsPage::General, 1400.0);
    near("crumb", wh(cx, "set-crumb").size.height, 48.0);
    assert!(wh(cx, "set-nav-active").size.height >= px(31.5));
}

#[gpui::test]
fn every_page_stays_inside_the_window_and_changes_no_saved_value(cx: &mut TestAppContext) {
    let (view, cx) = open(cx, SettingsPage::General, 1000.0);
    let snap = |cx: &mut VisualTestContext| {
        cx.update(|_, cx| {
            let mut p = prefs_store::get(cx).clone();
            p.settings_page = None;
            p
        })
    };
    let before = snap(cx);
    for p in SettingsPage::ALL {
        view.update(cx, |v, cx| v.set_page(p, cx));
        cx.run_until_parked();
        let col = wh(cx, "set-column");
        assert!(col.right() <= px(1000.5), "{} overflows: {:?}", p.id(), col);
        assert!(col.size.width <= px(720.5), "{}", p.id());
    }
    assert_eq!(before, snap(cx));
}

#[gpui::test]
fn about_shows_the_shipped_version(cx: &mut TestAppContext) {
    assert_eq!(orrery_win::app::settings_win::about_info().version, orrery_win::boot::single::version());
    let _ = cx;
}
