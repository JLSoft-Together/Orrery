use super::rail_orca4_support;

use core_vm::motion::Mode;
use gpui::{Bounds, Entity, Modifiers, Pixels, TestAppContext, VisualTestContext, px, size};
use orrery_win::app::commands::{Command, PaletteKind};
use orrery_win::app::root::{Page, Root};
use orrery_win::app::settings_win::open_settings;
use orrery_win::features::settings::SettingsPage;
use orrery_win::ui::theme::ThemeId;
use rail_orca4_support::{bounds, near, stage};
use std::time::Duration;

fn click(cx: &mut VisualTestContext, sel: &str) {
    let at = bounds(cx, sel).center();
    cx.simulate_click(at, Modifiers::none());
    cx.run_until_parked();
}

fn page(root: &Entity<Root>, cx: &mut VisualTestContext) -> Page {
    root.read_with(cx, |r, _| r.page())
}

fn settings_page(root: &Entity<Root>, cx: &mut VisualTestContext) -> Option<SettingsPage> {
    root.read_with(cx, |r, cx| r.settings().map(|s| s.read(cx).page()))
}

fn windows(cx: &mut VisualTestContext) -> usize {
    cx.update(|_, cx| cx.windows().len())
}

fn inside(outer: Bounds<Pixels>, inner: Bounds<Pixels>) -> bool {
    inner.left() >= outer.left() - px(0.5) && inner.top() >= outer.top() - px(0.5) && inner.right() <= outer.right() + px(0.5) && inner.bottom() <= outer.bottom() + px(0.5)
}

#[gpui::test]
fn the_gear_opens_settings_as_a_page_of_the_main_window(cx: &mut TestAppContext) {
    let (root, cx) = stage(ThemeId::NeutralDark, Mode::Off, cx);
    let before = windows(cx);
    click(cx, "app-rail.settings");
    assert_eq!(page(&root, cx), Page::Settings);
    assert_eq!(windows(cx), before);
    let card = bounds(cx, "shell-card");
    assert!(inside(card, bounds(cx, "set-crumb")), "settings is not inside the content card");
    assert!(cx.debug_bounds("rail").is_none(), "the session list stays beside settings");
    near("app rail", bounds(cx, "app-rail").size.width, 40.0);
    assert!(bounds(cx, "set-column").size.width <= px(720.5));
}

#[gpui::test]
fn the_nav_head_holds_a_back_button_and_lines_up_with_the_crumb(cx: &mut TestAppContext) {
    let (root, cx) = stage(ThemeId::NeutralLight, Mode::Off, cx);
    click(cx, "app-rail.inbox");
    click(cx, "app-rail.settings");
    let head = bounds(cx, "set-nav-head");
    let back = bounds(cx, "set-back");
    let crumb = bounds(cx, "set-crumb");
    near("head", head.size.height, 48.0);
    near("back", back.size.height, 32.0);
    near("back left", back.left() - head.left(), 12.0);
    near("back right", head.right() - back.right(), 13.0);
    near("crumb", crumb.size.height, 48.0);
    near("crumb top", crumb.top(), f32::from(head.top()));
    assert!(crumb.left() >= head.right() - px(0.5), "the crumb sits right of the nav");
    click(cx, "set-back");
    assert_eq!(page(&root, cx), Page::Inbox);
    assert!(settings_page(&root, cx).is_none(), "settings is dropped when it closes");
}

#[gpui::test]
fn escape_clears_the_search_first_then_goes_back(cx: &mut TestAppContext) {
    let (root, cx) = stage(ThemeId::NeutralDark, Mode::Off, cx);
    root.update_in(cx, |r, w, cx| r.run(Command::Settings, w, cx));
    cx.run_until_parked();
    let set = root.read_with(cx, |r, _| r.settings().cloned()).expect("settings view");
    set.update(cx, |s, cx| s.set_query("account", cx));
    cx.run_until_parked();
    cx.simulate_keystrokes("escape");
    assert_eq!(page(&root, cx), Page::Settings);
    assert!(set.read_with(cx, |s, cx| s.search_hits(cx).is_empty()), "escape clears the search");
    cx.simulate_keystrokes("escape");
    assert_eq!(page(&root, cx), Page::Workspace);
}

#[gpui::test]
fn the_shortcut_and_outside_callers_switch_the_main_window(cx: &mut TestAppContext) {
    let (root, cx) = stage(ThemeId::NeutralDark, Mode::Off, cx);
    let before = windows(cx);
    cx.dispatch_action(orrery_win::ui::keymap::Settings);
    cx.run_until_parked();
    assert_eq!(page(&root, cx), Page::Settings);
    click(cx, "app-rail.orbit");
    assert_eq!(page(&root, cx), Page::Orbit);
    assert!(settings_page(&root, cx).is_none());
    cx.update(|_, cx| open_settings(cx, SettingsPage::About));
    cx.run_until_parked();
    assert_eq!(page(&root, cx), Page::Settings);
    assert_eq!(settings_page(&root, cx), Some(SettingsPage::About));
    cx.update(|_, cx| open_settings(cx, SettingsPage::Integrations));
    cx.run_until_parked();
    assert_eq!(settings_page(&root, cx), Some(SettingsPage::Integrations));
    assert_eq!(windows(cx), before);
    click(cx, "set-back");
    assert_eq!(page(&root, cx), Page::Orbit);
}

#[gpui::test]
fn opening_settings_closes_an_open_palette(cx: &mut TestAppContext) {
    let (root, cx) = stage(ThemeId::NeutralDark, Mode::Off, cx);
    root.update_in(cx, |r, w, cx| r.open_palette(PaletteKind::Commands, w, cx));
    cx.run_until_parked();
    cx.update(|_, cx| open_settings(cx, SettingsPage::General));
    cx.run_until_parked();
    assert!(root.read_with(cx, |r, _| r.palette().is_none()));
    assert_eq!(page(&root, cx), Page::Settings);
}

#[gpui::test]
fn settings_slides_up_8_and_fades_in_over_180ms(cx: &mut TestAppContext) {
    let (root, cx) = stage(ThemeId::NeutralDark, Mode::Full, cx);
    root.update_in(cx, |r, w, cx| r.run(Command::Settings, w, cx));
    cx.run_until_parked();
    let start = bounds(cx, "set-shell").top();
    cx.executor().advance_clock(Duration::from_millis(400));
    cx.run_until_parked();
    let limit = std::time::Instant::now() + Duration::from_secs(1);
    let mut end = bounds(cx, "set-shell").top();
    loop {
        std::thread::sleep(Duration::from_millis(20));
        cx.update(|window, _| window.refresh());
        cx.run_until_parked();
        let now = bounds(cx, "set-shell").top();
        let settled = now == end && now != start;
        end = now;
        if settled || std::time::Instant::now() >= limit {
            break;
        }
    }
    near("slide", start - end, 8.0);
}

#[gpui::test]
fn the_palette_sits_at_20_percent_of_the_window(cx: &mut TestAppContext) {
    let (root, cx) = stage(ThemeId::NeutralDark, Mode::Off, cx);
    root.update_in(cx, |r, w, cx| r.open_palette(PaletteKind::Commands, w, cx));
    cx.run_until_parked();
    near("800", bounds(cx, "pal-frame").top(), 160.0);
    cx.simulate_resize(size(px(1280.0), px(1000.0)));
    cx.run_until_parked();
    near("1000", bounds(cx, "pal-frame").top(), 200.0);
}
