#![cfg(all(windows, feature = "host"))]

use super::rail_orca4_support;

use core_vm::motion::Mode;
use gpui::{Modifiers, TestAppContext, px, size};
use orrery_win::app::commands::PaletteKind;
use orrery_win::app::root::Page;
use orrery_win::app::titlebar::caption_ink;
use orrery_win::ui::theme::{Theme, ThemeId, contrast_ratio, mix};
use orrery_win::vm::notify::RecordingNotifier;
use orrery_win::vm::prefs::RailMode;
use orrery_win::window::compact;
use orrery_win::window::frame::{MainFrame, main_options};
use orrery_win::window::look::LookStore;
use rail_orca4_support::{bounds, near, rail_of, stage};
use std::path::Path;
use std::sync::Arc;

#[gpui::test]
fn the_bar_is_36_tall_with_three_46_by_36_buttons_in_the_corner(cx: &mut TestAppContext) {
    let (root, cx) = stage(ThemeId::NeutralDark, Mode::Off, cx);
    let win = cx.update(|w, _| w.viewport_size());
    let bar = bounds(cx, "titlebar");
    near("height", bar.size.height, 36.0);
    near("width", bar.size.width, f32::from(win.width));
    for (i, id) in ["titlebar.minimize", "titlebar.maximize", "titlebar.close"].iter().enumerate() {
        let b = bounds(cx, id);
        near(id, b.size.width, 46.0);
        near(id, b.size.height, 36.0);
        near(id, b.top(), 0.0);
        near(id, win.width - b.right(), 46.0 * (2 - i) as f32);
    }
    near("rail", bounds(cx, "app-rail").top(), 36.0);
    near("card", bounds(cx, "shell-card").top(), 36.0);
    near("left", bounds(cx, "titlebar.left").right(), f32::from(bounds(cx, "shell-card").left()));
    assert!(bounds(cx, "titlebar.name").right() <= bounds(cx, "titlebar.minimize").left());
    root.update_in(cx, |r, window, cx| r.set_compact(true, window, cx));
    cx.simulate_resize(size(px(320.0), px(360.0)));
    cx.run_until_parked();
    near("compact", bounds(cx, "titlebar").size.height, 36.0);
    near("compact close", bounds(cx, "titlebar.close").right(), 320.0);
    assert!(cx.debug_bounds("titlebar.side").is_none());
    assert!(bounds(cx, "titlebar.name").right() <= bounds(cx, "titlebar.minimize").left());
}

#[gpui::test]
fn bar_buttons_open_commands_and_step_the_tree(cx: &mut TestAppContext) {
    let (root, cx) = stage(ThemeId::NeutralLight, Mode::Off, cx);
    let side = bounds(cx, "titlebar.side").center();
    cx.simulate_click(side, Modifiers::none());
    cx.run_until_parked();
    let rail = rail_of(&root, cx);
    assert_eq!(rail.read_with(cx, |r, _| r.mode()), RailMode::Compact);
    near("left", bounds(cx, "titlebar.left").right(), f32::from(bounds(cx, "shell-card").left()));
    let menu = bounds(cx, "titlebar.menu").center();
    cx.simulate_click(menu, Modifiers::none());
    cx.run_until_parked();
    assert_eq!(root.read_with(cx, |r, _| r.palette_kind()), Some(PaletteKind::Commands));
    let bar = bounds(cx, "titlebar.name").center();
    cx.simulate_click(bar, Modifiers::none());
    cx.run_until_parked();
    assert_eq!(root.read_with(cx, |r, _| r.palette_kind()), None);
}

#[gpui::test]
fn the_bar_stays_on_every_page(cx: &mut TestAppContext) {
    let (root, cx) = stage(ThemeId::NeutralDark, Mode::Off, cx);
    for page in [Page::Inbox, Page::Orbit, Page::Usage, Page::Run, Page::Devices, Page::Disk, Page::History, Page::Workspace] {
        root.update_in(cx, |r, window, cx| r.show_page(page, window, cx));
        cx.run_until_parked();
        near("bar", bounds(cx, "titlebar").size.height, 36.0);
        near("close", bounds(cx, "titlebar.close").size.width, 46.0);
    }
}

#[gpui::test]
fn both_windows_hide_the_system_bar_but_keep_the_title(cx: &mut TestAppContext) {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("titlebar-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("dir");
    let frame = MainFrame { look: LookStore::new(&dir, None), slot: None, notifier: Arc::new(RecordingNotifier::default()), hide_on_close: true };
    cx.update(|cx| {
        for o in [main_options(cx, &frame, false, (1200.0, 800.0)), compact::options(cx)] {
            let t = o.titlebar.expect("titlebar");
            assert!(t.appears_transparent);
            assert_eq!(t.title.as_deref(), Some("Orrery"));
            assert!(o.is_movable && o.is_resizable && o.is_minimizable);
        }
    });
}

#[test]
fn the_bar_stays_readable_when_the_window_is_not_in_front() {
    for id in [ThemeId::NeutralLight, ThemeId::NeutralDark] {
        let th = Theme::load(id);
        let seen = |active: bool| {
            let c = caption_ink(&th, active);
            contrast_ratio(mix(th.chrome, c.alpha(1.0), c.a), th.chrome)
        };
        assert!(seen(true) >= 4.5, "{} {}", id.as_str(), seen(true));
        assert!(seen(false) >= 3.0 && seen(false) < seen(true), "{} {}", id.as_str(), seen(false));
    }
}
