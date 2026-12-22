#![cfg(windows)]

use super::rail_orca4_support;

use core_vm::motion::Mode;
use gpui::{Bounds, Entity, Modifiers, Pixels, VisualTestContext, point, px, size};
use orrery_win::app::root::{Page, Root};
use orrery_win::ui::theme::ThemeId;
use rail_orca4_support::{bounds, near, stage};

fn open(root: &Entity<Root>, ids: &[&str], split: Option<&str>, cx: &mut VisualTestContext) {
    cx.update(|window, cx| {
        root.update(cx, |r, cx| {
            r.show_page(Page::Workspace, window, cx);
            let ws = r.workspace().clone();
            ws.update(cx, |w, cx| {
                for id in ids {
                    w.open_session(id, window, cx);
                }
                if let Some(id) = split {
                    w.open_session_split(id, window, cx);
                }
            });
        })
    });
    cx.run_until_parked();
}

fn find(cx: &mut VisualTestContext, selector: &str) -> Option<Bounds<Pixels>> {
    let name: &'static str = Box::leak(selector.to_owned().into_boxed_str());
    cx.debug_bounds(name)
}

fn inside(what: &str, b: Bounds<Pixels>, outer: Bounds<Pixels>) {
    let ok = b.left() >= outer.left() - px(0.5) && b.right() <= outer.right() + px(0.5) && b.top() >= outer.top() - px(0.5) && b.bottom() <= outer.bottom() + px(0.5);
    assert!(ok, "{what} {b:?} leaves {outer:?}");
}

fn resize(width: f32, cx: &mut VisualTestContext) {
    cx.simulate_resize(size(px(width), px(800.0)));
    cx.run_until_parked();
}

fn level(root: &Entity<Root>, g: usize, cx: &mut VisualTestContext) -> u8 {
    root.read_with(cx, |r, cx| {
        let ws = r.workspace().read(cx);
        let tab = ws.layout().groups[g].active_tab().expect("tab").id;
        ws.head_level(tab)
    })
}

fn header_fits(root: &Entity<Root>, width: f32, cx: &mut VisualTestContext) {
    for g in 0..2 {
        let head = bounds(cx, &format!("ws.head.{g}"));
        near("header", head.size.height, 24.0);
        let mode = find(cx, &format!("ws.head.{g}.mode")).unwrap_or_else(|| panic!("{width}: group {g} lost the mode switch"));
        inside(&format!("{width} mode {g}"), mode, head);
        for part in ["crumb", "agent", "lead", "inner", "status", "more"] {
            if let Some(b) = find(cx, &format!("ws.head.{g}.{part}")) {
                inside(&format!("{width} {part} {g}"), b, head);
            }
        }
        let (inner, lead) = (bounds(cx, &format!("ws.head.{g}.inner")), bounds(cx, &format!("ws.head.{g}.lead")));
        assert!(inner.right() <= lead.right() + px(0.5), "{width}: group {g} clips its chips ({inner:?} in {lead:?}, level {})", level(root, g, cx));
        let crumb = bounds(cx, &format!("ws.head.{g}.crumb"));
        assert!(crumb.right() <= bounds(cx, &format!("ws.head.{g}.agent")).left(), "{width}: crumb runs under the tools");
    }
}

#[gpui::test]
fn a_split_header_keeps_the_mode_switch_and_stays_inside_at_1280_and_900(cx: &mut gpui::TestAppContext) {
    let (root, cx) = stage(ThemeId::NeutralDark, Mode::Off, cx);
    open(&root, &["t-rail"], Some("t-review"), cx);
    header_fits(&root, 1280.0, cx);
    assert!(level(&root, 0, cx) >= 1, "1280 split should fold the 7 tools");
    resize(900.0, cx);
    header_fits(&root, 900.0, cx);
    resize(1280.0, cx);
    header_fits(&root, 1280.0, cx);
}

#[gpui::test]
fn a_wide_single_group_keeps_every_tool_in_the_header(cx: &mut gpui::TestAppContext) {
    let (root, cx) = stage(ThemeId::NeutralLight, Mode::Off, cx);
    open(&root, &["t-rail"], None, cx);
    assert_eq!(level(&root, 0, cx), 0);
    assert!(find(cx, "ws.head.0.more").is_none());
    let head = bounds(cx, "ws.head.0");
    inside("mode", bounds(cx, "ws.head.0.mode"), head);
}

#[gpui::test]
fn the_more_menu_lists_the_folded_tools_and_closes_on_a_second_click(cx: &mut gpui::TestAppContext) {
    let (root, cx) = stage(ThemeId::NeutralDark, Mode::Off, cx);
    open(&root, &["t-rail"], Some("t-review"), cx);
    resize(900.0, cx);
    let more = bounds(cx, "ws.head.1.more").center();
    cx.simulate_click(more, Modifiers::none());
    cx.run_until_parked();
    assert!(root.read_with(cx, |r, cx| r.workspace().read(cx).head_menu_open().is_some()));
    assert!(find(cx, "ws.head.1.menu").is_some());
    assert!(find(cx, "kit.menu.pane-more.agent-turn").is_some(), "the turn review tool moved into the menu");
    cx.simulate_click(more, Modifiers::none());
    cx.run_until_parked();
    assert!(root.read_with(cx, |r, cx| r.workspace().read(cx).head_menu_open().is_none()));
}

#[gpui::test]
fn one_group_puts_its_tabs_in_the_titlebar_and_two_groups_take_them_back(cx: &mut gpui::TestAppContext) {
    let (root, cx) = stage(ThemeId::NeutralLight, Mode::Off, cx);
    open(&root, &["t-rail", "t-log"], None, cx);
    let bar = bounds(cx, "titlebar");
    let strip = bounds(cx, "ws.strip.0");
    near("strip top", strip.top(), f32::from(bar.top()));
    inside("strip", strip, bar);
    assert!(strip.right() <= bounds(cx, "titlebar.minimize").left() + px(0.5), "strip runs under the window buttons");
    near("strip starts at the card", strip.left(), f32::from(bounds(cx, "titlebar.left").right()));
    assert!(find(cx, "titlebar.name").is_none(), "tabs replace the title");
    let tab = bounds(cx, "ws.tab.0.1");
    inside("tab", tab, bar);
    let head = bounds(cx, "ws.head.0");
    assert!(head.top() >= bar.bottom(), "header stays in the card");
    let add = bounds(cx, "ws.add.0");
    let empty = point(add.right() + px(40.0), bar.center().y);
    assert!(empty.x < bounds(cx, "titlebar.minimize").left(), "there is an empty strip area to drag");
    cx.simulate_click(empty, Modifiers::none());
    cx.run_until_parked();
    assert_eq!(root.read_with(cx, |r, cx| r.workspace().read(cx).layout().groups[0].tabs.len()), 2, "a click on the empty area does nothing");
    cx.simulate_click(tab.center(), Modifiers::none());
    cx.run_until_parked();
    assert_eq!(root.read_with(cx, |r, cx| r.workspace().read(cx).layout().groups[0].active), 1, "a tab in the titlebar still takes clicks");
    open(&root, &[], Some("t-review"), cx);
    let strip = bounds(cx, "ws.strip.0");
    assert!(strip.top() >= bar.bottom(), "two groups keep the strip in the card");
    assert!(find(cx, "titlebar.name").is_some());
    near("bar", bounds(cx, "titlebar").size.height, 36.0);
}

#[gpui::test]
fn other_pages_keep_the_title_in_the_bar(cx: &mut gpui::TestAppContext) {
    let (root, cx) = stage(ThemeId::NeutralDark, Mode::Off, cx);
    open(&root, &["t-rail"], None, cx);
    assert!(find(cx, "titlebar.name").is_none());
    root.update_in(cx, |r, window, cx| r.show_page(Page::Inbox, window, cx));
    cx.run_until_parked();
    assert!(find(cx, "titlebar.name").is_some());
    assert!(find(cx, "ws.strip.0").is_none());
    root.update_in(cx, |r, window, cx| r.show_page(Page::Workspace, window, cx));
    cx.run_until_parked();
    assert!(find(cx, "titlebar.name").is_none());
    near("strip", bounds(cx, "ws.strip.0").top(), 0.0);
}
