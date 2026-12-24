use super::rail_orca4_support;

use core_vm::motion::Mode;
use gpui::{Focusable, Modifiers};
use orrery_win::app::root::Page;
use orrery_win::ui::theme::ThemeId;
use orrery_win::vm::pane_input::DevPaneInput;
use rail_orca4_support::{bounds, stage};
use std::sync::Arc;

#[gpui::test]
fn a_click_on_the_chat_box_takes_typing_and_enter_sends(cx: &mut gpui::TestAppContext) {
    let (root, cx) = stage(ThemeId::NeutralDark, Mode::Off, cx);
    let input = Arc::new(DevPaneInput::default());
    let sink = input.clone();
    cx.update(|window, cx| {
        root.update(cx, |r, cx| {
            r.show_page(Page::Workspace, window, cx);
            let ws = r.workspace().clone();
            ws.update(cx, |w, cx| {
                w.set_input(sink);
                w.open_session("t-rail", window, cx);
                w.toggle_view(window, cx);
                window.focus(&w.focus_handle(cx), cx);
            });
        })
    });
    cx.run_until_parked();
    let field = bounds(cx, "chat-composer");
    cx.simulate_click(field.center(), Modifiers::none());
    cx.run_until_parked();
    cx.simulate_input("xin");
    cx.simulate_keystrokes("shift-enter");
    cx.simulate_input("ch");
    cx.simulate_keystrokes("ctrl-enter");
    cx.simulate_input("ao");
    assert!(input.sent().is_empty(), "a new line must not send");
    cx.simulate_keystrokes("enter");
    cx.run_until_parked();
    assert_eq!(input.sent(), ["local/t-rail>xin\nch\nao"]);
    cx.simulate_keystrokes("enter");
    cx.run_until_parked();
    assert_eq!(input.sent().len(), 1, "the box is empty after a send");
    cx.simulate_input("nut");
    cx.run_until_parked();
    let send = bounds(cx, "chat-send");
    cx.simulate_click(send.center(), Modifiers::none());
    cx.run_until_parked();
    assert_eq!(input.sent().last().map(String::as_str), Some("local/t-rail>nut"));
}
