use super::rail_orca4_support;

use core_vm::motion::Mode;
use gpui::{TestAppContext, px, size};
use orrery_win::app::root::Page;
use orrery_win::ui::theme::ThemeId;
use orrery_win::ui::tokens::Size;
use rail_orca4_support::{bounds, near, stage};

const PAGES: [(Page, &str); 7] = [
    (Page::Inbox, "inbox"),
    (Page::Orbit, "orbit"),
    (Page::Usage, "usage"),
    (Page::Run, "run"),
    (Page::Devices, "devices"),
    (Page::Disk, "disk"),
    (Page::History, "history"),
];

#[gpui::test]
fn every_page_stays_inside_a_375_wide_window(cx: &mut TestAppContext) {
    let (root, cx) = stage(ThemeId::NeutralDark, Mode::Off, cx);
    cx.simulate_resize(size(px(375.0), px(800.0)));
    root.update_in(cx, |r, window, cx| r.set_compact(true, window, cx));
    cx.run_until_parked();
    for (page, name) in PAGES {
        root.update_in(cx, |r, window, cx| r.show_page(page, window, cx));
        cx.run_until_parked();
        for part in ["", ".head"] {
            let b = bounds(cx, &format!("page.{name}{part}"));
            assert!(f32::from(b.origin.x) >= -0.5 && f32::from(b.right()) <= 375.5, "{name}{part}: {b:?}");
        }
        near(name, bounds(cx, &format!("page.{name}.head")).size.height, f32::from(Size::PAGE_HEAD));
    }
}

#[gpui::test]
fn every_page_keeps_one_header_height_at_full_width(cx: &mut TestAppContext) {
    let (root, cx) = stage(ThemeId::NeutralLight, Mode::Off, cx);
    for (page, name) in PAGES {
        root.update_in(cx, |r, window, cx| r.show_page(page, window, cx));
        cx.run_until_parked();
        near(name, bounds(cx, &format!("page.{name}.head")).size.height, f32::from(Size::PAGE_HEAD));
        let (page_b, card) = (bounds(cx, &format!("page.{name}")), bounds(cx, "shell-card"));
        assert!(page_b.right() <= card.right() + px(0.5) && page_b.origin.x >= card.origin.x - px(0.5), "{name}: {page_b:?} {card:?}");
    }
}
