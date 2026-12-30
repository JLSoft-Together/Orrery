use super::rail_orca4_support;

use core_vm::motion::Mode;
use gpui::{Entity, Focusable, Modifiers, MouseButton, MouseDownEvent, Pixels, Point, TestAppContext, VisualTestContext};
use orrery_win::app::root::{Page, Root};
use orrery_win::ui::theme::ThemeId;
use rail_orca4_support::{bounds, stage};

fn two_panes(cx: &mut TestAppContext) -> (Entity<Root>, &mut VisualTestContext) {
    let (root, cx) = stage(ThemeId::NeutralDark, Mode::Off, cx);
    cx.update(|window, cx| {
        root.update(cx, |r, cx| {
            r.show_page(Page::Workspace, window, cx);
            r.workspace().clone().update(cx, |w, cx| {
                w.open_session("t-rail", window, cx);
                w.open_session_split("t-review", window, cx);
            });
        })
    });
    cx.run_until_parked();
    assert_eq!(selected(&root, cx).as_deref(), Some("t-review"));
    (root, cx)
}

fn selected(root: &Entity<Root>, cx: &mut VisualTestContext) -> Option<String> {
    root.read_with(cx, |r, cx| r.workspace().read(cx).active_session())
}

fn click(at: Point<Pixels>, cx: &mut VisualTestContext) {
    cx.simulate_click(at, Modifiers::none());
    cx.run_until_parked();
}

#[gpui::test]
fn a_click_inside_a_terminal_selects_its_pane(cx: &mut TestAppContext) {
    let (root, cx) = two_panes(cx);
    click(bounds(cx, "ws.body.0").center(), cx);
    assert_eq!(selected(&root, cx).as_deref(), Some("t-rail"));
    let term = root.read_with(cx, |r, cx| r.workspace().read(cx).active_terminal()).expect("terminal");
    assert!(cx.update(|window, cx| term.focus_handle(cx).is_focused(window)));
    click(bounds(cx, "ws.body.1").center(), cx);
    assert_eq!(selected(&root, cx).as_deref(), Some("t-review"));
}

#[gpui::test]
fn a_click_on_the_pane_header_or_a_right_click_selects_the_pane(cx: &mut TestAppContext) {
    let (root, cx) = two_panes(cx);
    click(bounds(cx, "ws.head.0.crumb").center(), cx);
    assert_eq!(selected(&root, cx).as_deref(), Some("t-rail"));
    let position = bounds(cx, "ws.body.1").center();
    cx.simulate_event(MouseDownEvent { button: MouseButton::Right, position, click_count: 1, ..Default::default() });
    cx.run_until_parked();
    assert_eq!(selected(&root, cx).as_deref(), Some("t-review"));
}

#[gpui::test]
fn a_click_in_a_chat_selects_its_pane_and_a_header_button_still_works(cx: &mut TestAppContext) {
    let (root, cx) = two_panes(cx);
    cx.update(|window, cx| root.update(cx, |r, cx| r.workspace().clone().update(cx, |w, cx| w.toggle_view(window, cx))));
    cx.run_until_parked();
    click(bounds(cx, "ws.body.0").center(), cx);
    assert_eq!(selected(&root, cx).as_deref(), Some("t-rail"));
    click(bounds(cx, "chat-column").center(), cx);
    assert_eq!(selected(&root, cx).as_deref(), Some("t-review"));
    click(bounds(cx, "ws.head.0.mode").center(), cx);
    assert_eq!(selected(&root, cx).as_deref(), Some("t-rail"));
}
