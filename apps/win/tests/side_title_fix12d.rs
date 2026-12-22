#![cfg(windows)]

use super::rail_orca4_support;

use core_vm::motion::Mode;
use gpui::{Bounds, Entity, Pixels, Point, VisualTestContext, WindowControlArea, point, px, size};
use orrery_win::app::root::{Page, Root};
use orrery_win::ui::theme::ThemeId;
use orrery_win::ui::tokens::shell::Frame;
use orrery_win::window::chrome::Caption;
use rail_orca4_support::{bounds, near, stage};

#[derive(Clone, Copy, Debug, PartialEq)]
enum Hit {
    Area(WindowControlArea),
    Block,
    AreaBlock(WindowControlArea),
}

fn caption_at(p: Point<Pixels>, layers: &[(Bounds<Pixels>, Hit)]) -> Option<WindowControlArea> {
    let mut hit = Vec::new();
    for (i, (b, kind)) in layers.iter().enumerate().rev() {
        if b.contains(&p) {
            hit.push(i);
            if matches!(kind, Hit::Block | Hit::AreaBlock(_)) {
                break;
            }
        }
    }
    layers.iter().enumerate().find_map(|(i, (_, kind))| match kind {
        Hit::Area(a) | Hit::AreaBlock(a) if hit.contains(&i) => Some(*a),
        _ => None,
    })
}

fn find(cx: &mut VisualTestContext, selector: &str) -> Option<Bounds<Pixels>> {
    let name: &'static str = Box::leak(selector.to_owned().into_boxed_str());
    cx.debug_bounds(name)
}

fn open(root: &Entity<Root>, split: bool, cx: &mut VisualTestContext) {
    cx.update(|window, cx| {
        root.update(cx, |r, cx| {
            r.show_page(Page::Workspace, window, cx);
            let ws = r.workspace().clone();
            ws.update(cx, |w, cx| {
                w.open_session("t-rail", window, cx);
                if split {
                    w.open_session_split("t-review", window, cx);
                }
            });
        })
    });
    cx.run_until_parked();
}

fn side_open(cx: &mut VisualTestContext) {
    cx.simulate_keystrokes("ctrl-alt-b");
    cx.run_until_parked();
}

fn resize(width: f32, cx: &mut VisualTestContext) {
    cx.simulate_resize(size(px(width), px(800.0)));
    cx.run_until_parked();
}

fn win_w(cx: &mut VisualTestContext) -> f32 {
    cx.update(|w, _| f32::from(w.viewport_size().width))
}

fn layers(cx: &mut VisualTestContext, tabs: &[&str]) -> Vec<(Bounds<Pixels>, Hit)> {
    let mut out = vec![(bounds(cx, "titlebar"), Hit::Area(WindowControlArea::Drag))];
    for sel in tabs.iter().copied().chain(["titlebar.menu", "titlebar.side"]) {
        if let Some(b) = find(cx, sel) {
            out.push((b, Hit::Block));
        }
    }
    if let Some(b) = find(cx, "side-right.title") {
        out.push((b, Hit::Area(WindowControlArea::Drag)));
        out.push((bounds(cx, "side-right.close"), Hit::Block));
        out.push((bounds(cx, "side-right.handle"), Hit::Block));
    }
    for c in Caption::ALL {
        out.push((bounds(cx, c.id()), Hit::AreaBlock(c.area())));
    }
    out
}

fn column(cx: &mut VisualTestContext) {
    let (side, title, card, win) = (bounds(cx, "side-right"), bounds(cx, "side-right.title"), bounds(cx, "shell-card"), win_w(cx));
    near("sidebar top", side.top(), 0.0);
    near("title top", title.top(), 0.0);
    near("title height", title.size.height, f32::from(Frame::TITLEBAR_H));
    assert!(title.left() >= side.left() && title.left() - side.left() <= px(1.5), "title {title:?} not on the column {side:?}");
    near("title right", title.right(), win);
    near("column bottom", side.bottom(), f32::from(card.bottom()));
    near("column ends on the status bar", side.bottom(), f32::from(bounds(cx, "status-bar").top()));
    near("card sits under the titlebar", card.top(), f32::from(Frame::TITLEBAR_H));
    let bar = bounds(cx, "titlebar");
    near("titlebar top", bar.top(), 0.0);
    near("titlebar stops at the sidebar", bar.right(), f32::from(side.left()));
    assert!(find(cx, "titlebar.side-right").is_none(), "the open sidebar owns its toggle");
    let close = bounds(cx, "side-right.close");
    assert!(close.top() >= title.top() && close.bottom() <= title.bottom(), "close {close:?} leaves the title row");
    for c in Caption::ALL {
        let b = bounds(cx, c.id());
        near(c.id(), b.top(), 0.0);
        assert!(b.left() >= close.right(), "{} {b:?} covers the close button {close:?}", c.id());
        assert!(b.left() >= title.left(), "{} {b:?} leaves the sidebar title", c.id());
    }
    near("close clears the window buttons", bounds(cx, "titlebar.minimize").left() - close.right(), 4.0);
    for tab in ["changes", "files", "log"] {
        let b = bounds(cx, &format!("side-right.tab.{tab}"));
        assert!(b.top() >= title.bottom(), "tab {tab} {b:?} sits in the caption row");
    }
}

fn hits(cx: &mut VisualTestContext, tabs: &[&str]) {
    let map = layers(cx, tabs);
    let (title, close, handle) = (bounds(cx, "side-right.title"), bounds(cx, "side-right.close"), bounds(cx, "side-right.handle"));
    let mid = title.center().y;
    let empty = point((handle.right() + close.left()) / 2.0, mid);
    assert_eq!(caption_at(empty, &map), Some(WindowControlArea::Drag), "empty sidebar title {empty:?}");
    assert_eq!(caption_at(close.center(), &map), None, "close button is client");
    assert_eq!(caption_at(handle.center(), &map), None, "resize handle is client");
    assert_eq!(caption_at(bounds(cx, "titlebar.maximize").center(), &map), Some(WindowControlArea::Max));
    assert_eq!(caption_at(bounds(cx, "titlebar.close").center(), &map), Some(WindowControlArea::Close));
    assert_eq!(caption_at(bounds(cx, "titlebar.menu").center(), &map), None);
    for tab in ["changes", "files", "log"] {
        assert_eq!(caption_at(bounds(cx, &format!("side-right.tab.{tab}")).center(), &map), None);
    }
    let bar = bounds(cx, "titlebar");
    let last = tabs.iter().filter_map(|s| find(cx, s)).map(|b| f32::from(b.right())).fold(f32::from(bar.left()) + f32::from(bar.size.width) / 2.0, f32::max);
    let last = px(last);
    let gap = point((last + handle.left()) / 2.0, mid);
    assert!(gap.x > last && gap.x < handle.left(), "no empty titlebar room {gap:?}");
    assert_eq!(caption_at(gap, &map), Some(WindowControlArea::Drag), "empty workspace titlebar {gap:?}");
    for sel in tabs {
        if let Some(b) = find(cx, sel) {
            assert_eq!(caption_at(b.center(), &map), None, "{sel} must stay client");
        }
    }
}

#[gpui::test]
fn one_group_keeps_its_tabs_in_the_titlebar_left_of_a_full_height_sidebar(cx: &mut gpui::TestAppContext) {
    let (root, cx) = stage(ThemeId::NeutralDark, Mode::Off, cx);
    open(&root, false, cx);
    side_open(cx);
    column(cx);
    let (strip, side) = (bounds(cx, "ws.strip.0"), bounds(cx, "side-right"));
    near("strip on the titlebar", strip.top(), 0.0);
    assert!(strip.right() <= side.left() + px(0.5), "strip {strip:?} runs over the sidebar {side:?}");
    assert!(find(cx, "titlebar.name").is_none());
    hits(cx, &["ws.tab.0.0", "ws.add.0"]);
}

#[gpui::test]
fn two_groups_keep_the_name_titlebar_left_of_the_sidebar(cx: &mut gpui::TestAppContext) {
    let (root, cx) = stage(ThemeId::NeutralLight, Mode::Off, cx);
    open(&root, true, cx);
    side_open(cx);
    column(cx);
    let side = bounds(cx, "side-right");
    let name = bounds(cx, "titlebar.name");
    assert!(name.right() <= side.left() + px(0.5), "name {name:?} runs over the sidebar");
    for g in 0..2 {
        let strip = bounds(cx, &format!("ws.strip.{g}"));
        assert!(strip.top() >= px(f32::from(Frame::TITLEBAR_H) - 0.5), "strip {g} {strip:?} climbed into the titlebar");
        assert!(strip.right() <= side.left() + px(0.5), "strip {g} {strip:?} runs over the sidebar");
    }
    hits(cx, &[]);
}

#[gpui::test]
fn a_closed_or_squeezed_sidebar_gives_the_titlebar_back(cx: &mut gpui::TestAppContext) {
    let (root, cx) = stage(ThemeId::NeutralDark, Mode::Off, cx);
    open(&root, false, cx);
    let full = |cx: &mut VisualTestContext| {
        let (bar, win) = (bounds(cx, "titlebar"), win_w(cx));
        near("titlebar spans the window", bar.right(), win);
        assert!(find(cx, "side-right.title").is_none());
        let toggle = bounds(cx, "titlebar.side-right");
        assert!(f32::from(toggle.right()) <= win - f32::from(Frame::CAPTIONS_W) + 0.5, "toggle {toggle:?} under the window buttons");
        assert!(bounds(cx, "ws.strip.0").right() <= px(win - f32::from(Frame::CAPTIONS_W) + 0.5));
    };
    full(cx);
    side_open(cx);
    column(cx);
    resize(800.0, cx);
    assert!(find(cx, "side-right").is_none());
    full(cx);
    resize(900.0, cx);
    column(cx);
    near("squeezed width", bounds(cx, "side-right").size.width, 260.0);
    resize(1280.0, cx);
    column(cx);
    cx.simulate_keystrokes("ctrl-alt-b");
    cx.run_until_parked();
    full(cx);
}

#[test]
fn the_caption_reserve_matches_the_window_buttons() {
    near("captions", Frame::CAPTIONS_W, f32::from(Frame::WIN_BTN_W) * Caption::ALL.len() as f32);
}
