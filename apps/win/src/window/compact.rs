use gpui::{App, AppContext, Bounds, Global, TitlebarOptions, WindowBounds, WindowHandle, WindowOptions, px, size};

use super::bounds::{self, COMPACT_MIN, COMPACT_SIZE};
use super::frame::{app_id, monitors};
use crate::app::root::Root;
use crate::vm::model::VmModel;
use crate::vm::services::Services;

struct CompactSlot(Option<WindowHandle<Root>>, bool);

impl Global for CompactSlot {}

pub fn options(cx: &App) -> WindowOptions {
    let monitors = monitors(cx);
    let window_bounds = match bounds::primary(&monitors) {
        Some(m) => {
            let l = bounds::centered(COMPACT_SIZE, m);
            WindowBounds::Windowed(Bounds { origin: gpui::point(px(l.x), px(l.y)), size: size(px(l.w), px(l.h)) })
        }
        None => WindowBounds::Windowed(Bounds::centered(None, size(px(COMPACT_SIZE.0), px(COMPACT_SIZE.1)), cx)),
    };
    WindowOptions {
        titlebar: Some(TitlebarOptions { title: Some("Orrery".into()), ..Default::default() }),
        window_bounds: Some(window_bounds),
        window_min_size: Some(size(px(COMPACT_MIN.0), px(COMPACT_MIN.1))),
        app_id: Some(app_id().into()),
        ..Default::default()
    }
}

pub fn open(cx: &mut App, vm: gpui::Entity<VmModel>, services: Services) {
    let current = cx.try_global::<CompactSlot>().map(|s| (s.0, s.1)).unwrap_or((None, false));
    if let Some(h) = current.0
        && h.update(cx, |_, window, _| window.activate_window()).is_ok()
    {
        return;
    }
    if current.1 {
        return;
    }
    cx.set_global(CompactSlot(None, true));
    let task = cx.open_window(options(cx), move |window, cx| {
        let root = cx.new(|cx| Root::new(vm, services, window, cx));
        root.update(cx, |r, cx| r.set_compact(true, window, cx));
        root
    });
    cx.spawn(async move |cx| {
        let handle = task.await.ok();
        cx.update(|cx| cx.set_global(CompactSlot(handle, false)));
    })
    .detach();
}

pub fn handle(cx: &App) -> Option<WindowHandle<Root>> {
    cx.try_global::<CompactSlot>().and_then(|s| s.0)
}
