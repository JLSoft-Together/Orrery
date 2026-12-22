use super::rail_orca4_support;

use core_vm::motion::Mode;
use gpui::{Context, Entity, IntoElement, Modifiers, MouseButton, Render, TestAppContext, VisualTestContext, Window, div, point, prelude::*, px, size};
use orrery_win::app::commands::PaletteKind;
use orrery_win::app::toasts::{ToastPort, ToastPorts, parse};
use orrery_win::ui::kit::{self, CodeEditor, CodeScroll};
use orrery_win::ui::theme::{Theme, ThemeId};
use rail_orca4_support::{bounds, near, stage};
use serde_json::json;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

fn draw_twice<V: Render>(view: &Entity<V>, w: f32, h: f32, cx: &mut VisualTestContext) {
    for _ in 0..2 {
        cx.run_until_parked();
        let v = view.clone();
        cx.draw(point(px(0.0), px(0.0)), size(px(w), px(h)), move |_, _| gpui::IntoElement::into_any_element(v));
    }
    cx.run_until_parked();
}

#[gpui::test]
fn jump_palette_is_900_wide_at_10_percent_capped_at_64_and_commands_keep_660_at_20(cx: &mut TestAppContext) {
    let (root, cx) = stage(ThemeId::NeutralDark, Mode::Off, cx);
    root.update_in(cx, |r, w, cx| r.open_palette(PaletteKind::Jump, w, cx));
    cx.run_until_parked();
    let f = bounds(cx, "pal-frame");
    near("jump width", f.size.width, 900.0);
    near("jump top at 800", f.top(), 64.0);
    near("jump centered", f.center().x, 640.0);
    cx.simulate_resize(size(px(1280.0), px(500.0)));
    cx.run_until_parked();
    near("jump top at 500", bounds(cx, "pal-frame").top(), 50.0);
    cx.simulate_resize(size(px(700.0), px(800.0)));
    cx.run_until_parked();
    near("jump narrow", bounds(cx, "pal-frame").size.width, 672.0);
    root.update_in(cx, |r, w, cx| r.open_palette(PaletteKind::Jump, w, cx));
    root.update_in(cx, |r, w, cx| r.open_palette(PaletteKind::Commands, w, cx));
    cx.simulate_resize(size(px(1280.0), px(800.0)));
    cx.run_until_parked();
    let c = bounds(cx, "pal-frame");
    near("commands width", c.size.width, 660.0);
    near("commands top", c.top(), 160.0);
}

struct Holds(AtomicUsize);

impl ToastPort for Holds {
    fn dismiss(&self, _: &str) {}
    fn hold(&self, _: &str, _: bool) {
        self.0.fetch_add(1, Ordering::SeqCst);
    }
    fn act(&self, _: &str, _: &str) {}
}

#[gpui::test]
fn hovering_the_peeking_ghost_fans_the_stack_out(cx: &mut TestAppContext) {
    let (root, cx) = stage(ThemeId::NeutralDark, Mode::Off, cx);
    let port = Arc::new(Holds(AtomicUsize::new(0)));
    cx.update(|_, cx| cx.set_global(ToastPorts(port.clone())));
    let rows = parse(&json!({ "toasts": [
        { "id": "a", "input": { "kind": "info", "text": "first" } },
        { "id": "b", "input": { "kind": "info", "text": "second" } },
        { "id": "c", "input": { "kind": "info", "text": "third" } }
    ] }));
    root.update(cx, |r, cx| r.set_toasts(rows, cx));
    cx.run_until_parked();
    let (mid, front) = (bounds(cx, "app-toast.1"), bounds(cx, "app-toast.2"));
    cx.simulate_mouse_move(point(px(5.0), px(5.0)), None, Modifiers::none());
    assert_eq!(port.0.load(Ordering::SeqCst), 0, "collapsed ghosts never hold a toast");
    assert!(mid.top() < front.top(), "the mid ghost peeks above the front card");
    let over = point(mid.center().x, mid.top() + (front.top() - mid.top()) / 2.0);
    cx.simulate_mouse_move(over, None, Modifiers::none());
    cx.run_until_parked();
    near("fanned out by the peek", bounds(cx, "app-toast.1").size.width, 416.0);
    cx.simulate_mouse_move(point(px(5.0), px(5.0)), None, Modifiers::none());
    cx.run_until_parked();
    assert!(f32::from(bounds(cx, "app-toast.1").size.width) < 416.0, "collapsed again once the pointer leaves");
}

fn wide_text(n: usize) -> String {
    let mut s: String = (0..n).map(|i| format!("let line_{i} = {i};\n")).collect();
    s.push_str(&"x".repeat(900));
    s
}

#[gpui::test]
fn the_editor_has_a_horizontal_scrollbar_for_long_lines_and_dragging_it_scrolls_x(cx: &mut TestAppContext) {
    cx.update(|cx| cx.set_global(Theme::load(ThemeId::NeutralDark)));
    let (v, vcx) = cx.add_window_view(|_, cx| CodeEditor::new("a.txt", &wide_text(5), cx));
    vcx.simulate_resize(size(px(600.0), px(400.0)));
    draw_twice(&v, 600.0, 400.0, vcx);
    let track = bounds(vcx, "ce-sbh");
    let thumb = bounds(vcx, "ce-sbh-thumb");
    near("track height", track.size.height, 14.0);
    near("track bottom", track.bottom(), 400.0);
    assert!(f32::from(thumb.size.width) < f32::from(track.size.width) * 0.6, "thumb is proportional: {thumb:?} in {track:?}");
    assert!(vcx.debug_bounds("ce-sb").is_none(), "5 short rows need no vertical bar");
    let to = thumb.center() + point(px(80.0), px(0.0));
    vcx.simulate_mouse_move(thumb.center(), None, Modifiers::none());
    vcx.simulate_mouse_down(thumb.center(), MouseButton::Left, Modifiers::none());
    vcx.simulate_mouse_move(to, MouseButton::Left, Modifiers::none());
    vcx.simulate_mouse_up(to, MouseButton::Left, Modifiers::none());
    draw_twice(&v, 600.0, 400.0, vcx);
    let (x, _) = v.read_with(vcx, |e, _| e.scroll_offset());
    assert!(x < -100.0, "dragging 80px scrolled the text left: {x}");
    near("thumb followed", bounds(vcx, "ce-sbh-thumb").left() - thumb.left(), 80.0);
}

#[gpui::test]
fn a_file_without_long_lines_has_no_horizontal_scrollbar(cx: &mut TestAppContext) {
    cx.update(|cx| cx.set_global(Theme::load(ThemeId::NeutralLight)));
    let (v, vcx) = cx.add_window_view(|_, cx| CodeEditor::new("a.txt", "short\nlines\n", cx));
    vcx.simulate_resize(size(px(600.0), px(400.0)));
    draw_twice(&v, 600.0, 400.0, vcx);
    assert!(vcx.debug_bounds("ce-sbh").is_none());
}

struct Viewer {
    scroll: CodeScroll,
    rows: usize,
    wrap: bool,
}

impl Viewer {
    fn new(rows: usize, wrap: bool) -> Self {
        let mut scroll = CodeScroll::default();
        scroll.sync(rows);
        Viewer { scroll, rows, wrap }
    }
}

impl Render for Viewer {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (rows, wrap) = (self.rows, self.wrap);
        let body = kit::code_view("t-view", rows.saturating_sub(1), wrap, &mut self.scroll, cx, move |_, ix, _, _| {
            let w = if ix + 1 == rows { px(1500.0) } else { px(300.0) };
            div().h(px(18.0)).w(w).flex_none().child(format!("line {ix}")).into_any_element()
        });
        div().size_full().child(body)
    }
}

#[gpui::test]
fn the_read_only_viewer_draws_a_vertical_thumb_that_drags_the_rows(cx: &mut TestAppContext) {
    cx.update(|cx| cx.set_global(Theme::load(ThemeId::NeutralDark)));
    let (v, vcx) = cx.add_window_view(|_, _| Viewer::new(400, false));
    vcx.simulate_resize(size(px(600.0), px(400.0)));
    draw_twice(&v, 600.0, 400.0, vcx);
    let track = bounds(vcx, "ce-sb");
    let thumb = bounds(vcx, "ce-sb-thumb");
    near("track width", track.size.width, 14.0);
    near("track right", track.right(), 600.0);
    let before = v.read_with(vcx, |v, _| v.scroll.visible(false).start);
    let to = thumb.center() + point(px(0.0), px(100.0));
    vcx.simulate_mouse_move(thumb.center(), None, Modifiers::none());
    vcx.simulate_mouse_down(thumb.center(), MouseButton::Left, Modifiers::none());
    vcx.simulate_mouse_move(to, MouseButton::Left, Modifiers::none());
    vcx.simulate_mouse_up(to, MouseButton::Left, Modifiers::none());
    draw_twice(&v, 600.0, 400.0, vcx);
    let after = v.read_with(vcx, |v, _| v.scroll.visible(false).start);
    assert!(after > before + 20, "dragging 100px moved from {before} to {after}");
    near("thumb followed", bounds(vcx, "ce-sb-thumb").top() - thumb.top(), 100.0);
}

#[gpui::test]
fn the_viewer_thumb_also_exists_when_wrapped(cx: &mut TestAppContext) {
    cx.update(|cx| cx.set_global(Theme::load(ThemeId::NeutralLight)));
    let (v, vcx) = cx.add_window_view(|_, _| Viewer::new(400, true));
    vcx.simulate_resize(size(px(600.0), px(400.0)));
    draw_twice(&v, 600.0, 400.0, vcx);
    assert!(vcx.debug_bounds("ce-sb-thumb").is_some(), "wrapped viewer keeps its thumb");
    assert!(vcx.debug_bounds("ce-sbh").is_none(), "wrapped text has no horizontal bar");
}

#[gpui::test]
fn the_viewer_shows_a_horizontal_thumb_for_a_long_row(cx: &mut TestAppContext) {
    cx.update(|cx| cx.set_global(Theme::load(ThemeId::NeutralDark)));
    let (v, vcx) = cx.add_window_view(|_, _| Viewer::new(5, false));
    vcx.simulate_resize(size(px(600.0), px(400.0)));
    draw_twice(&v, 600.0, 400.0, vcx);
    assert!(vcx.debug_bounds("ce-sbh-thumb").is_some());
    assert!(vcx.debug_bounds("ce-sb").is_none(), "5 rows fit");
}
