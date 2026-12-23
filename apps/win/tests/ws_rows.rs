use super::rail_orca4_support;

use core_vm::motion::Mode;
use gpui::{Entity, Modifiers, MouseButton, Pixels, Point, TestAppContext, VisualTestContext, point, px};
use orrery_win::app::root::{Page, Root};
use orrery_win::ui::theme::ThemeId;
use orrery_win::vm::prefs_store;
use rail_orca4_support::{bounds, near, stage};

fn open(root: &Entity<Root>, ids: &[&str], cx: &mut VisualTestContext) {
    cx.update(|window, cx| {
        root.update(cx, |r, cx| {
            r.show_page(Page::Workspace, window, cx);
            r.workspace().clone().update(cx, |w, cx| {
                for id in ids {
                    w.open_session(id, window, cx);
                }
            });
        })
    });
    cx.run_until_parked();
}

fn drag(from: Point<Pixels>, to: Point<Pixels>, cx: &mut VisualTestContext) {
    cx.simulate_mouse_down(from, MouseButton::Left, Modifiers::none());
    cx.simulate_mouse_move(from + point(px(12.0), px(4.0)), Some(MouseButton::Left), Modifiers::none());
    cx.run_until_parked();
    cx.simulate_mouse_move(to, Some(MouseButton::Left), Modifiers::none());
    cx.run_until_parked();
}

fn drop_at(to: Point<Pixels>, cx: &mut VisualTestContext) {
    cx.simulate_mouse_up(to, MouseButton::Left, Modifiers::none());
    cx.run_until_parked();
}

fn columns(root: &Entity<Root>, cx: &mut VisualTestContext) -> Vec<usize> {
    root.read_with(cx, |r, cx| r.workspace().read(cx).layout().columns().iter().map(|c| c.len()).collect())
}

#[gpui::test]
fn dragging_a_tab_to_the_bottom_of_a_pane_stacks_it_and_the_line_between_resizes(cx: &mut TestAppContext) {
    let (root, cx) = stage(ThemeId::NeutralDark, Mode::Off, cx);
    open(&root, &["t-rail", "t-log"], cx);
    let body = bounds(cx, "ws.body.0");
    let to = point(body.center().x, body.bottom() - px(20.0));
    let tab = bounds(cx, "ws.tab.0.1").center();
    drag(tab, to, cx);
    let mark = bounds(cx, "ws-drop");
    near("the mark covers the lower half", mark.size.height, f32::from(body.size.height) / 2.0);
    near("the mark spans the pane", mark.size.width, f32::from(body.size.width));
    drop_at(to, cx);
    assert_eq!(columns(&root, cx), [2]);
    assert!(cx.debug_bounds("ws-drop").is_none());
    let (top, low) = (bounds(cx, "ws.group.0"), bounds(cx, "ws.group.1"));
    assert!(low.top() > top.top() && low.left() == top.left() && low.size.width == top.size.width);
    near("equal halves", low.size.height, f32::from(top.size.height));

    let seam = bounds(cx, "ws.seam.row.1").center();
    let to = seam + point(px(0.0), px(80.0));
    drag(seam, to, cx);
    drop_at(to, cx);
    let grown = bounds(cx, "ws.group.0").size.height;
    assert!((f32::from(grown - top.size.height) - 80.0).abs() < 4.0, "{grown:?} from {:?}", top.size.height);
}

#[gpui::test]
fn a_pane_can_be_dragged_beside_or_on_top_and_the_middle_joins_tabs(cx: &mut TestAppContext) {
    let (root, cx) = stage(ThemeId::NeutralDark, Mode::Off, cx);
    open(&root, &["t-rail", "t-log"], cx);
    let body = bounds(cx, "ws.body.0");
    let right = point(body.right() - px(20.0), body.center().y);
    let tab = bounds(cx, "ws.tab.0.1").center();
    drag(tab, right, cx);
    drop_at(right, cx);
    assert_eq!(columns(&root, cx), [1, 1]);
    let left = bounds(cx, "ws.body.0");
    let top = point(left.center().x, left.top() + px(20.0));
    let tab = bounds(cx, "ws.tab.1.0").center();
    drag(tab, top, cx);
    drop_at(top, cx);
    assert_eq!(columns(&root, cx), [2]);
    let first = root.read_with(cx, |r, cx| r.workspace().read(cx).layout().find_session("t-log"));
    assert_eq!(first, Some((0, 0)));
    let mid = bounds(cx, "ws.body.1").center();
    let tab = bounds(cx, "ws.tab.0.0").center();
    drag(tab, mid, cx);
    drop_at(mid, cx);
    assert_eq!(columns(&root, cx), [1]);
}

#[gpui::test]
fn the_split_down_command_opens_a_shell_below(cx: &mut TestAppContext) {
    let (root, cx) = stage(ThemeId::NeutralDark, Mode::Off, cx);
    open(&root, &["t-rail"], cx);
    root.update_in(cx, |r, window, cx| r.run_cmd("wsSplitDown", window, cx));
    cx.run_until_parked();
    assert_eq!(columns(&root, cx), [2]);
    assert_eq!(root.read_with(cx, |r, cx| r.workspace().read(cx).shell_count()), 1);
}

#[gpui::test]
fn the_pane_limit_follows_the_setting_at_once(cx: &mut TestAppContext) {
    let (root, cx) = stage(ThemeId::NeutralDark, Mode::Off, cx);
    open(&root, &["t-rail"], cx);
    let limit = |root: &Entity<Root>, cx: &mut VisualTestContext| root.read_with(cx, |r, cx| r.workspace().read(cx).layout().max);
    assert_eq!(limit(&root, cx), 12);
    cx.update(|_, cx| prefs_store::update(cx, |p| p.set_count("maxPanes", 4)));
    cx.run_until_parked();
    assert_eq!(limit(&root, cx), 4);
    for _ in 0..6 {
        root.update_in(cx, |r, window, cx| r.run_cmd("wsSplitDown", window, cx));
        cx.run_until_parked();
    }
    assert_eq!(columns(&root, cx), [4]);
    cx.update(|_, cx| prefs_store::update(cx, |p| p.set_count("maxPanes", 6)));
    cx.run_until_parked();
    root.update_in(cx, |r, window, cx| r.run_cmd("wsSplitDown", window, cx));
    cx.run_until_parked();
    assert_eq!(columns(&root, cx), [5]);
}
