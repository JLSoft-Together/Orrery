#![allow(dead_code)]

use gpui::{Bounds, Entity, Modifiers, MouseButton, MouseDownEvent, Pixels, Point, TestAppContext, VisualTestContext, point, px};
use orrery_win::boot::args::StartOpts;
use orrery_win::features::files::FilesView;
use orrery_win::ui::kit::code_text_left;
use orrery_win::ui::tokens::Size;
use orrery_win::vm::channels::{ChannelHub, Channels, FakeChannels};
use orrery_win::vm::files::LocalFileSource;
use orrery_win::window::main_win::install_globals;
use serde_json::{Value, json};
use std::sync::Arc;

pub fn text(body: &str) -> Value {
    json!({"kind": "text", "text": body})
}

pub fn fake() -> Arc<FakeChannels> {
    Arc::new(FakeChannels::default().with("ccm:watch", json!(true)).with("ccm:unwatch", json!(true)).with("ccm:list-dir", json!([])))
}

pub fn setup<'a>(f: &Arc<FakeChannels>, cx: &'a mut TestAppContext) -> (Entity<FilesView>, &'a mut VisualTestContext) {
    let hub: Arc<dyn Channels> = f.clone();
    cx.update(|cx| install_globals(&StartOpts { prefs: false, ..Default::default() }, false, cx));
    cx.update(|cx| cx.set_global(ChannelHub(hub)));
    let (view, vcx) = cx.add_window_view(|_, cx| FilesView::new("/r".into(), Arc::new(LocalFileSource), cx));
    vcx.simulate_resize(gpui::size(px(1280.0), px(800.0)));
    vcx.run_until_parked();
    (view, vcx)
}

pub fn paint(cx: &mut VisualTestContext) {
    cx.run_until_parked();
    cx.update(|window, cx| {
        let drawn = window.draw(cx);
        drawn.clear(cx);
    });
}

pub fn open(view: &Entity<FilesView>, path: &str, cx: &mut VisualTestContext) {
    view.update(cx, |v, cx| v.open_file(path, None, cx));
    paint(cx);
}

#[derive(Clone, Copy)]
pub enum Col {
    Start,
    End,
}

pub fn area(view: &Entity<FilesView>, cx: &VisualTestContext) -> Bounds<Pixels> {
    let b = view.read_with(cx, |v, _| v.code_bounds());
    assert!(b.size.width > px(100.0) && b.size.height > px(100.0), "code area was not painted: {b:?}");
    b
}

pub fn spot(view: &Entity<FilesView>, cx: &VisualTestContext, ix: usize, col: Col) -> Point<Pixels> {
    let b = area(view, cx);
    let y = b.origin.y + px(f32::from(Size::CODE_ROW) * (ix as f32 + 0.5));
    let x = match col {
        Col::Start => b.origin.x + code_text_left() + px(1.0),
        Col::End => b.origin.x + b.size.width - px(40.0),
    };
    point(x, y)
}

thread_local! {
    pub static LAST: std::cell::Cell<Point<Pixels>> = const { std::cell::Cell::new(Point { x: px(0.0), y: px(0.0) }) };
}

pub fn down_at(cx: &mut VisualTestContext, at: Point<Pixels>, clicks: usize, mods: Modifiers) {
    LAST.with(|l| l.set(at));
    cx.simulate_event(MouseDownEvent { position: at, modifiers: mods, button: MouseButton::Left, click_count: clicks, first_mouse: false });
}

pub fn down(view: &Entity<FilesView>, cx: &mut VisualTestContext, ix: usize, col: Col, clicks: usize, mods: Modifiers) {
    let at = spot(view, cx, ix, col);
    down_at(cx, at, clicks, mods);
}

pub fn drag_to(cx: &mut VisualTestContext, at: Point<Pixels>) {
    LAST.with(|l| l.set(at));
    cx.simulate_mouse_move(at, MouseButton::Left, Modifiers::none());
}

pub fn drag(view: &Entity<FilesView>, cx: &mut VisualTestContext, ix: usize, col: Col) {
    let at = spot(view, cx, ix, col);
    drag_to(cx, at);
}

pub fn up(cx: &mut VisualTestContext) {
    cx.simulate_mouse_up(LAST.with(|l| l.get()), MouseButton::Left, Modifiers::none());
}

pub fn copied(view: &Entity<FilesView>, cx: &VisualTestContext) -> Option<String> {
    view.read_with(cx, |v, _| v.text_selection_string())
}

pub fn clipboard(cx: &VisualTestContext) -> Option<String> {
    cx.read_from_clipboard().and_then(|c| c.text())
}
