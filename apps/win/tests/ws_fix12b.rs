use super::rail_orca4_support;

use core_vm::motion::Mode;
use gpui::{Entity, Modifiers, VisualTestContext, point, px, size};
use orrery_win::app::root::{Page, Root};
use orrery_win::ui::theme::ThemeId;
use rail_orca4_support::{bounds, near, stage};
use std::time::Duration;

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

fn has(cx: &mut VisualTestContext, selector: &str) -> bool {
    let name: &'static str = Box::leak(selector.to_owned().into_boxed_str());
    cx.debug_bounds(name).is_some()
}

fn tab_id(root: &Entity<Root>, g: usize, i: usize, cx: &mut VisualTestContext) -> u64 {
    root.read_with(cx, |r, cx| r.workspace().read(cx).layout().groups[g].tabs[i].id.0)
}

fn chat_mode(root: &Entity<Root>, cx: &mut VisualTestContext) {
    cx.update(|window, cx| {
        root.update(cx, |r, cx| {
            let ws = r.workspace().clone();
            ws.update(cx, |w, cx| w.toggle_view(window, cx));
        })
    });
    cx.run_until_parked();
}

#[gpui::test]
fn the_header_row_stays_reserved_over_the_terminal_in_both_modes(cx: &mut gpui::TestAppContext) {
    let (root, cx) = stage(ThemeId::NeutralDark, Mode::Off, cx);
    open(&root, &["t-rail"], None, cx);
    let (head, body) = (bounds(cx, "ws.head.0"), bounds(cx, "ws.body.0"));
    near("terminal starts under the header", body.top() - head.bottom(), 0.0);
    near("header", head.size.height, 24.0);
    let term_h = body.size.height;
    chat_mode(&root, cx);
    let (head, body) = (bounds(cx, "ws.head.0"), bounds(cx, "ws.body.0"));
    near("chat starts under the header", body.top() - head.bottom(), 0.0);
    near("body height unchanged by the mode", body.size.height, f32::from(term_h));
}

#[gpui::test]
fn hovering_the_right_neighbour_hides_the_tab_divider(cx: &mut gpui::TestAppContext) {
    let (root, cx) = stage(ThemeId::NeutralDark, Mode::Off, cx);
    open(&root, &["t-rail", "t-log", "t-review", "t-rail"], None, cx);
    let t1 = tab_id(&root, 0, 1, cx);
    let divider = format!("tab-{t1}.divider");
    assert!(has(cx, &divider), "divider after tab 1 is missing at rest");
    let b2 = bounds(cx, "ws.tab.0.2");
    cx.simulate_mouse_move(point(b2.center().x, b2.center().y), None, Modifiers::none());
    cx.run_until_parked();
    assert!(!has(cx, &divider), "divider still shown while the right tab is hovered");
    let b1 = bounds(cx, "ws.tab.0.1");
    cx.simulate_mouse_move(point(b1.center().x, b1.center().y), None, Modifiers::none());
    cx.run_until_parked();
    assert!(!has(cx, &divider), "divider still shown while the left tab is hovered");
    cx.simulate_mouse_move(point(px(1000.0), px(700.0)), None, Modifiers::none());
    cx.run_until_parked();
    assert!(has(cx, &divider), "divider did not come back after the pointer left");
}

#[gpui::test]
fn the_seam_highlight_waits_200ms_for_a_resting_pointer(cx: &mut gpui::TestAppContext) {
    let (root, cx) = stage(ThemeId::NeutralDark, Mode::Off, cx);
    open(&root, &["t-rail"], Some("t-review"), cx);
    let seam = bounds(cx, "ws.seam.0");
    let at = point(seam.center().x, seam.center().y);
    assert!(!has(cx, "ws.seam.0.hot"));
    cx.simulate_mouse_move(at, None, Modifiers::none());
    cx.run_until_parked();
    assert!(!has(cx, "ws.seam.0.hot"), "highlight shown at once");
    cx.executor().advance_clock(Duration::from_millis(150));
    cx.run_until_parked();
    assert!(!has(cx, "ws.seam.0.hot"), "highlight shown before 200ms");
    cx.executor().advance_clock(Duration::from_millis(60));
    cx.run_until_parked();
    assert!(has(cx, "ws.seam.0.hot"), "highlight missing after 200ms");
    cx.simulate_mouse_move(point(px(10.0), px(700.0)), None, Modifiers::none());
    cx.run_until_parked();
    assert!(!has(cx, "ws.seam.0.hot"), "highlight stays after the pointer left");
}

#[gpui::test]
fn a_pointer_that_crosses_the_seam_never_arms_the_highlight(cx: &mut gpui::TestAppContext) {
    let (root, cx) = stage(ThemeId::NeutralDark, Mode::Off, cx);
    open(&root, &["t-rail"], Some("t-review"), cx);
    let seam = bounds(cx, "ws.seam.0");
    cx.simulate_mouse_move(point(seam.center().x, seam.center().y), None, Modifiers::none());
    cx.executor().advance_clock(Duration::from_millis(100));
    cx.simulate_mouse_move(point(px(10.0), px(700.0)), None, Modifiers::none());
    cx.executor().advance_clock(Duration::from_millis(400));
    cx.run_until_parked();
    assert!(!has(cx, "ws.seam.0.hot"), "left timer still fired");
}

#[gpui::test]
fn chat_gutter_is_16_from_a_640_viewport_and_12_below(cx: &mut gpui::TestAppContext) {
    let (root, cx) = stage(ThemeId::NeutralDark, Mode::Off, cx);
    open(&root, &["t-rail"], None, cx);
    chat_mode(&root, cx);
    for (w, gutter) in [(700.0, 16.0), (640.0, 16.0), (639.0, 12.0), (520.0, 12.0)] {
        cx.simulate_resize(size(px(w), px(800.0)));
        cx.run_until_parked();
        let (turns, col, composer) = (bounds(cx, "chat-turns"), bounds(cx, "chat-column"), bounds(cx, "chat-composer"));
        assert!(f32::from(col.size.width) < 735.5, "column should fill the pane at {w}: {:?}", col.size.width);
        near(&format!("turns gutter at {w}"), col.left() - turns.left(), gutter);
        near(&format!("composer gutter at {w}"), composer.left() - turns.left(), gutter);
    }
}
