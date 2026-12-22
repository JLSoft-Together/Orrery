use super::rail_orca4_support;

use core_vm::motion::Mode;
use gpui::{Bounds, Focusable, Modifiers, Pixels, TestAppContext, VisualTestContext, px, size};
use orrery_win::app::app_rail::STOPS;
use orrery_win::app::root::Page;
use orrery_win::app::toasts::{ToastPort, ToastPorts, parse};
use orrery_win::ui::theme::{ThemeId, contrast_ratio, set_theme, theme};
use orrery_win::ui::tokens::shell::AppRail;
use parking_lot::Mutex;
use rail_orca4_support::{bounds, near, stage};
use serde_json::json;
use std::sync::Arc;

fn viewport(cx: &mut VisualTestContext) -> Bounds<Pixels> {
    let s = cx.update(|w, _| w.viewport_size());
    Bounds { origin: Default::default(), size: s }
}

#[derive(Default)]
struct Port(Mutex<Vec<String>>);

impl ToastPort for Port {
    fn dismiss(&self, id: &str) {
        self.0.lock().push(format!("dismiss:{id}"));
    }
    fn hold(&self, id: &str, on: bool) {
        self.0.lock().push(format!("hold:{id}:{on}"));
    }
    fn act(&self, id: &str, action: &str) {
        self.0.lock().push(format!("act:{id}:{action}"));
    }
}

#[gpui::test]
fn the_app_rail_is_40_wide_with_28_buttons_every_42(cx: &mut TestAppContext) {
    let (_root, cx) = stage(ThemeId::NeutralDark, Mode::Off, cx);
    let rail = bounds(cx, "app-rail");
    near("width", rail.size.width, 40.0);
    near("left", rail.left(), 0.0);
    for (i, s) in STOPS.iter().enumerate() {
        let b = bounds(cx, s.id);
        near(s.id, b.size.width, 28.0);
        near(s.id, b.size.height, 28.0);
        near(s.id, b.left() - rail.left(), 6.0);
        near(s.id, b.top() - rail.top(), 8.0 + 42.0 * i as f32);
    }
    let gear = bounds(cx, "app-rail.settings");
    near("foot", rail.bottom() - gear.bottom(), 4.0);
    let line = bounds(cx, "app-rail.line");
    near("line", line.size.width, 1.0);
    near("line right", line.right(), 40.0);
    near("line top", line.top() - rail.top(), 10.0);
    near("line bottom", rail.bottom() - line.bottom(), 10.0);
    near("tree", bounds(cx, "rail").left(), 40.0);
    let dot = bounds(cx, "app-rail.unread");
    let inbox = bounds(cx, "app-rail.inbox");
    near("dot", dot.size.width, 11.0);
    near("dot top", dot.top() - inbox.top(), 3.0);
    near("dot right", inbox.right() - dot.right(), 3.0);
}

#[gpui::test]
fn every_rail_button_opens_its_page_and_leaves_typing_focus_alone(cx: &mut TestAppContext) {
    let (root, cx) = stage(ThemeId::NeutralLight, Mode::Off, cx);
    for s in STOPS.iter().rev() {
        let at = bounds(cx, s.id).center();
        cx.simulate_click(at, Modifiers::none());
        cx.run_until_parked();
        assert_eq!(root.read_with(cx, |r, _| r.page()), s.page, "{}", s.id);
    }
    assert_eq!(root.read_with(cx, |r, _| r.page()), Page::Workspace);
    let ws = root.read_with(cx, |r, _| r.workspace().clone());
    let h = cx.update(|_, cx| ws.focus_handle(cx));
    assert!(cx.update(|w, cx| h.contains_focused(w, cx)));
}

#[gpui::test]
fn the_content_is_a_card_between_the_tree_and_a_six_pixel_frame(cx: &mut TestAppContext) {
    let (root, cx) = stage(ThemeId::NeutralDark, Mode::Off, cx);
    let (card, win) = (bounds(cx, "shell-card"), viewport(cx));
    near("left", card.left() - bounds(cx, "rail").right(), 0.0);
    near("right", win.right() - card.right(), 6.0);
    near("bottom", bounds(cx, "status-bar").top() - card.bottom(), 0.0);
    root.update_in(cx, |r, window, cx| r.set_compact(true, window, cx));
    cx.run_until_parked();
    let card = bounds(cx, "shell-card");
    near("compact left", card.left(), 6.0);
    near("compact right", win.right() - card.right(), 6.0);
    near("compact bottom", win.bottom() - card.bottom(), 6.0);
    assert!(cx.debug_bounds("app-rail").is_none() && cx.debug_bounds("status-bar").is_none());
}

#[gpui::test]
fn the_status_bar_is_24_tall_and_stays_inside_a_narrow_window(cx: &mut TestAppContext) {
    let (_root, cx) = stage(ThemeId::NeutralDark, Mode::Off, cx);
    let (bar, win) = (bounds(cx, "status-bar"), viewport(cx));
    near("height", bar.size.height, 24.0);
    near("bottom", win.bottom() - bar.bottom(), 0.0);
    near("pad left", bounds(cx, "status-bar.usage").left() - bar.left(), 14.0);
    near("pad right", bar.right() - bounds(cx, "status-bar.theme").right(), 14.0);
    cx.simulate_resize(size(px(420.0), px(480.0)));
    cx.run_until_parked();
    let (bar, facts, usage) = (bounds(cx, "status-bar"), bounds(cx, "status-bar.facts"), bounds(cx, "status-bar.usage"));
    near("narrow", bar.size.width, 420.0);
    near("narrow height", bar.size.height, 24.0);
    assert!(facts.right() <= bar.right() && facts.left() - usage.left() >= px(64.0), "{facts:?} {usage:?}");
}

#[gpui::test]
fn toasts_are_416_wide_in_the_corner_with_actions_under_the_copy(cx: &mut TestAppContext) {
    let port = Arc::new(Port::default());
    cx.update(|cx| cx.set_global(ToastPorts(port.clone())));
    let (root, cx) = stage(ThemeId::NeutralDark, Mode::Off, cx);
    let rows = parse(&json!({ "toasts": [
        { "id": "q", "input": { "kind": "warning", "title": "Allow?", "text": "rm build", "actions": [{ "id": "yes", "label": "Allow", "primary": true }, { "id": "no", "label": "Deny", "primary": false }] } },
        { "id": "i", "input": { "kind": "info", "text": "Saved" } }
    ] }));
    root.update(cx, |r, cx| r.set_toasts(rows, cx));
    cx.run_until_parked();
    let front = bounds(cx, "app-toast.1").center();
    cx.simulate_mouse_move(front, None, Modifiers::none());
    cx.run_until_parked();
    let (win, q, i) = (viewport(cx), bounds(cx, "app-toast.0"), bounds(cx, "app-toast.1"));
    near("width", q.size.width, 416.0);
    near("width", i.size.width, 416.0);
    near("right", win.right() - i.right(), 16.0);
    near("bottom", win.bottom() - i.bottom(), 40.0);
    near("gap", i.top() - q.bottom(), 14.0);
    let (copy, yes, no, close) = (bounds(cx, "app-toast.0.copy"), bounds(cx, "app-toast.0.act.0"), bounds(cx, "app-toast.0.act.1"), bounds(cx, "app-toast.0.close"));
    near("copy", copy.left() - q.left(), 1.0 + 16.0 + 16.0 + 10.0);
    near("action left", yes.left(), f32::from(copy.left()));
    near("action height", yes.size.height, 32.0);
    near("action gap", no.left() - yes.right(), 10.0);
    near("close", close.size.width, 24.0);
    near("close left", close.left() - q.left(), -9.0);
    near("close top", close.top() - q.top(), -9.0);
    cx.simulate_mouse_move(copy.center(), None, Modifiers::none());
    cx.simulate_click(no.center(), Modifiers::none());
    cx.run_until_parked();
    let close = bounds(cx, "app-toast.0.close");
    cx.simulate_click(close.center(), Modifiers::none());
    cx.run_until_parked();
    assert!(root.read_with(cx, |r, _| r.toasts().is_empty()));
    let calls = port.0.lock().clone();
    assert_eq!(calls.iter().filter(|c| !c.starts_with("hold:i")).map(String::as_str).take(3).collect::<Vec<_>>(), ["hold:q:true", "act:q:no", "dismiss:q"]);
    assert_eq!(calls.last().map(String::as_str), Some("dismiss:i"));
}

#[gpui::test]
fn a_toast_fits_a_narrow_window_and_the_compact_window(cx: &mut TestAppContext) {
    let (root, cx) = stage(ThemeId::NeutralLight, Mode::Off, cx);
    cx.simulate_resize(size(px(420.0), px(480.0)));
    root.update(cx, |r, cx| r.note_toast("x".repeat(400), cx));
    cx.run_until_parked();
    let t = bounds(cx, "app-toast.0");
    near("narrow", t.size.width, 388.0);
    near("narrow bottom", px(480.0) - t.bottom(), 40.0);
    root.update_in(cx, |r, window, cx| r.set_compact(true, window, cx));
    cx.run_until_parked();
    near("compact bottom", px(480.0) - bounds(cx, "app-toast.0").bottom(), 16.0);
}

#[gpui::test]
fn idle_rail_icons_stay_readable_in_every_theme(cx: &mut TestAppContext) {
    let (_root, cx) = stage(ThemeId::NeutralDark, Mode::Off, cx);
    cx.update(|_, cx| {
        for id in [ThemeId::NeutralLight, ThemeId::NeutralDark] {
            set_theme(id, cx);
            let th = theme(cx);
            let idle = orrery_win::ui::theme::mix(th.chrome, th.ink_muted, AppRail::IDLE);
            assert!(contrast_ratio(idle, th.chrome) >= 3.0, "{}", id.as_str());
        }
    });
}

#[gpui::test]
fn the_peek_card_opens_beside_the_tree_in_every_mode(cx: &mut TestAppContext) {
    use orrery_win::vm::prefs::RailMode;
    let (root, cx) = stage(ThemeId::NeutralDark, Mode::Off, cx);
    let rail = rail_orca4_support::rail_of(&root, cx);
    for mode in [RailMode::Full, RailMode::Compact, RailMode::Icons] {
        rail.update(cx, |r, cx| {
            r.set_mode(mode, cx);
            r.show_peek("t-rail", cx);
        });
        cx.run_until_parked();
        let (tree, card) = (bounds(cx, "rail"), bounds(cx, "kit.floating"));
        near(mode.key(), card.left(), f32::from(tree.right()));
    }
}
