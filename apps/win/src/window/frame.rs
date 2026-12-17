use std::cell::Cell;
use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;

use gpui::{App, Bounds, Entity, TitlebarOptions, Window, WindowBounds, WindowOptions, point, px, size};

use super::bounds::{self, DEFAULT_SIZE, Debounce, MAIN_MIN, Monitor, PhysRect, Placement};
use super::close::{self, Ask, CloseAction};
use super::deliver::Door;
use super::look::{self, LookStore, SlotRef};
use super::visibility;
use crate::app::root::Root;
use crate::ui::i18n::{I18n, t};
use crate::ui::theme::theme;
use crate::vm::machines::SessionRef;
use crate::vm::notify::{Notification, Notifier};

pub fn app_id() -> &'static str {
    crate::app::os_hub::aumid()
}

#[derive(Clone)]
pub struct MainFrame {
    pub look: LookStore,
    pub slot: SlotRef,
    pub notifier: Arc<dyn Notifier>,
    pub hide_on_close: bool,
}

#[cfg(windows)]
pub fn monitors(cx: &App) -> Vec<Monitor> {
    let physical = super::monitors_win::enumerate();
    let main = cx.primary_display().map(|d| u64::from(d.id()));
    cx.displays()
        .iter()
        .map(|d| {
            let id = u64::from(d.id());
            let Some(p) = physical.get(&id) else {
                let b = d.bounds();
                let rect = PhysRect { x: f32::from(b.origin.x) as i32, y: f32::from(b.origin.y) as i32, w: f32::from(b.size.width) as u32, h: f32::from(b.size.height) as u32 };
                return Monitor { rect, scale: 1.0, primary: main == Some(id) };
            };
            let logical_w = f32::from(d.bounds().size.width);
            let scale = if logical_w > 0.0 { p.rect.w as f32 / logical_w } else { 1.0 };
            Monitor { rect: p.rect, scale, primary: p.primary || main == Some(id) }
        })
        .collect()
}

#[cfg(not(windows))]
pub fn monitors(cx: &App) -> Vec<Monitor> {
    let main = cx.primary_display().map(|d| u64::from(d.id()));
    cx.displays()
        .iter()
        .map(|d| {
            let b = d.bounds();
            let rect = PhysRect { x: f32::from(b.origin.x) as i32, y: f32::from(b.origin.y) as i32, w: f32::from(b.size.width) as u32, h: f32::from(b.size.height) as u32 };
            Monitor { rect, scale: 1.0, primary: main == Some(u64::from(d.id())) }
        })
        .collect()
}

pub fn placement(frame: &MainFrame, monitors: &[Monitor], use_saved: bool) -> Placement {
    let saved = if use_saved { frame.look.saved_bounds() } else { None };
    bounds::place(saved.as_ref(), monitors, DEFAULT_SIZE)
}

pub fn window_bounds(p: &Placement) -> Option<WindowBounds> {
    let l = p.bounds?;
    let b = Bounds { origin: point(px(l.x), px(l.y)), size: size(px(l.w), px(l.h)) };
    Some(if p.maximized { WindowBounds::Maximized(b) } else { WindowBounds::Windowed(b) })
}

pub fn main_options(cx: &App, frame: &MainFrame, use_saved: bool, fallback: (f32, f32)) -> WindowOptions {
    let monitors = monitors(cx);
    let placed = if use_saved { window_bounds(&placement(frame, &monitors, true)) } else { None };
    let window_bounds = placed.unwrap_or_else(|| WindowBounds::Windowed(Bounds::centered(None, size(px(fallback.0), px(fallback.1)), cx)));
    WindowOptions {
        titlebar: Some(TitlebarOptions { title: Some("Orrery".into()), ..Default::default() }),
        window_bounds: Some(window_bounds),
        window_min_size: Some(size(px(MAIN_MIN.0), px(MAIN_MIN.1))),
        app_id: Some(app_id().into()),
        ..Default::default()
    }
}

pub fn snapshot(window: &Window) -> (Option<PhysRect>, bool) {
    let (b, maximized) = match window.window_bounds() {
        WindowBounds::Windowed(b) => (b, false),
        WindowBounds::Maximized(b) => (b, true),
        WindowBounds::Fullscreen(b) => (b, false),
    };
    let l = bounds::Logical { x: f32::from(b.origin.x), y: f32::from(b.origin.y), w: f32::from(b.size.width), h: f32::from(b.size.height) };
    (Some(bounds::to_physical(&l, window.scale_factor())), maximized)
}

pub fn apply_zoom(cx: &mut App, level: f64) {
    let rem = px(look::rem_px(level));
    cx.defer(move |cx| {
        for handle in cx.windows() {
            let _ = handle.update(cx, |_, window, _| window.set_rem_size(rem));
        }
    });
}

pub fn zoom_action(cx: &mut App, frame: &MainFrame, action: &str) -> Option<f64> {
    let next = look::step_zoom(frame.look.zoom(), action)?;
    frame.look.set_zoom(next);
    apply_zoom(cx, next);
    Some(next)
}

pub fn hidden_notice(frame: &MainFrame, cx: &App) {
    let en = cx.try_global::<I18n>().is_none_or(|i| i.locale() == ui_base::i18n::Locale::En);
    let Some((title, body)) = look::notice_text(en) else { return };
    frame.notifier.post(&Notification {
        id: "hidden-notice".into(),
        thread: "app".into(),
        title,
        body,
        session: SessionRef::new("local", ""),
        security: false,
        open_label: t(cx, "os.trayOpen").to_string(),
        actions: Vec::new(),
        reply: None,
    });
}

fn on_should_close(frame: &MainFrame, window: &mut Window, cx: &mut App) -> bool {
    let (rect, maximized) = snapshot(window);
    frame.look.save_bounds(rect, maximized);
    match close::decide(close::quitting() || !frame.hide_on_close, || frame.look.first_hide()) {
        CloseAction::Allow => true,
        CloseAction::Hide { notice } => {
            visibility::hide(window);
            if close::notice_allowed(notice, cfg!(windows)) {
                hidden_notice(frame, cx);
            }
            false
        }
    }
}

fn pump_asks(frame: MainFrame, window: &mut Window, cx: &mut App) {
    let (asked, door) = (close::requested(), Door::of(window, cx));
    window
        .spawn(cx, async move |cx| {
            while let Ok(ask) = asked.recv().await {
                let done = door.deliver(cx, |window, cx| match ask {
                    Ask::Activate => window.activate_window(),
                    Ask::Close if on_should_close(&frame, window, cx) => window.remove_window(),
                    Ask::Close => {}
                });
                if done.await.is_err() {
                    break;
                }
            }
        })
        .detach();
}

fn reapply_caption(window: &Window, cx: &App) {
    let th = theme(cx);
    crate::os::dwm::apply_to_window(window, th.is_dark(), crate::os::colorref(th.chrome), crate::os::colorref(th.ink));
}

pub fn install_main(root: &Entity<Root>, window: &mut Window, cx: &mut App, frame: &MainFrame) {
    visibility::bind(frame.slot.clone());
    window.set_rem_size(px(look::rem_px(frame.look.zoom())));
    let f = frame.clone();
    window.on_window_should_close(cx, move |window, cx| on_should_close(&f, window, cx));
    pump_asks(frame.clone(), window, cx);
    if frame.hide_on_close {
        close::watch_main(cx, window.window_handle().window_id(), |cx| cx.quit());
    }
    window.observe_window_appearance(|window, cx| reapply_caption(window, cx)).detach();

    let last: Rc<Cell<(Option<PhysRect>, bool)>> = Rc::new(Cell::new(snapshot(window)));
    let gate = Debounce::default();
    let (f, l, g) = (frame.clone(), last.clone(), gate);
    root.update(cx, |_, cx| {
        cx.observe_window_bounds(window, move |_, window, cx| {
            l.set(snapshot(window));
            let n = g.bump();
            let (f, l, g) = (f.clone(), l.clone(), g.clone());
            cx.spawn(async move |_, cx| {
                cx.background_executor().timer(Duration::from_millis(bounds::SAVE_DEBOUNCE_MS)).await;
                if g.is_latest(n) {
                    let (rect, maximized) = l.get();
                    f.look.save_bounds(rect, maximized);
                }
            })
            .detach();
        })
        .detach();
    });
    let f = frame.clone();
    cx.on_app_quit(move |_| {
        close::mark_quitting();
        let (rect, maximized) = last.get();
        f.look.save_bounds(rect, maximized);
        async {}
    })
    .detach();
}
