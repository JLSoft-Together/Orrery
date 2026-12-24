use std::cell::Cell;

use gpui::{App, DispatchPhase, Element, Global, IntoElement, ScrollDelta, ScrollEvent, Styled, Window, actions, canvas};

use super::look::{self, LookStore};

actions!(zoom, [ZoomIn, ZoomOut, ZoomReset]);

pub const BASE_DPI: f32 = 96.0;
const PIXELS_PER_STEP: f32 = 60.0;

struct Zoom {
    look: LookStore,
    wheel: Cell<f32>,
}

impl Global for Zoom {}

pub fn dpi_for(monitor: u32, level: f64) -> u32 {
    (monitor as f32 * look::zoom_scale(level)).round().max(1.0) as u32
}

pub fn wheel_action(rest: f32, delta: &ScrollDelta) -> (f32, Option<&'static str>) {
    let sum = match delta {
        ScrollDelta::Lines(p) => p.y.signum() * PIXELS_PER_STEP * f32::from(u8::from(p.y != 0.0)),
        ScrollDelta::Pixels(p) => rest + f32::from(p.y),
    };
    if sum >= PIXELS_PER_STEP {
        (0.0, Some("in"))
    } else if sum <= -PIXELS_PER_STEP {
        (0.0, Some("out"))
    } else {
        (sum, None)
    }
}

pub fn install(look: LookStore, window: &mut Window, cx: &mut App) {
    cx.set_global(Zoom { look, wheel: Cell::new(0.0) });
    sync(window, cx);
}

pub fn percent(cx: &App) -> Option<u32> {
    let z = cx.try_global::<Zoom>()?;
    Some((100.0 * look::zoom_scale(z.look.zoom())).round() as u32)
}

pub fn act(action: &str, window: &mut Window, cx: &mut App) {
    let Some(z) = cx.try_global::<Zoom>() else { return };
    let now = z.look.zoom();
    let Some(next) = look::step_zoom(now, action).filter(|n| *n != now) else { return };
    z.look.set_zoom(next);
    sync(window, cx);
    window.refresh();
}

#[cfg(windows)]
pub fn sync(window: &mut Window, cx: &mut App) {
    let Some(hwnd) = crate::os::dwm::hwnd_of(window) else { return };
    let Some(want) = cx.try_global::<Zoom>().and_then(|z| native::wanted(hwnd, z.look.zoom())) else { return };
    if (window.scale_factor() * BASE_DPI).round() as u32 == want {
        return;
    }
    let raw = hwnd.0 as isize;
    cx.spawn(async move |cx| {
        let level = cx.update(|cx| cx.try_global::<Zoom>().map(|z| z.look.zoom()));
        if let Some(level) = level {
            native::apply(raw, level);
        }
    })
    .detach();
}

#[cfg(not(windows))]
pub fn sync(_window: &mut Window, _cx: &mut App) {}

pub fn wheel_layer() -> impl IntoElement {
    canvas(
        |_, _, _| {},
        |_, _, window, _| {
            window.on_mouse_event(|ev: &ScrollEvent, phase, window, cx| {
                if phase != DispatchPhase::Capture || !ev.modifiers.control || ev.modifiers.alt {
                    return;
                }
                let Some(z) = cx.try_global::<Zoom>() else { return };
                let (rest, action) = wheel_action(z.wheel.get(), &ev.delta);
                z.wheel.set(rest);
                cx.stop_propagation();
                if let Some(action) = action {
                    act(action, window, cx);
                }
            });
        },
    )
    .absolute()
    .size_full()
    .into_any()
}

#[cfg(windows)]
mod native {
    use windows::Win32::Foundation::{HWND, LPARAM, RECT, WPARAM};
    use windows::Win32::UI::HiDpi::GetDpiForWindow;
    use windows::Win32::UI::WindowsAndMessaging::{
        GetClientRect, GetWindowRect, IsIconic, IsWindow, IsZoomed, SIZE_MAXIMIZED, SIZE_RESTORED, SWP_NOACTIVATE, SWP_NOZORDER, SendMessageW, SetWindowPos, WM_DPICHANGED, WM_SIZE,
    };

    pub fn wanted(hwnd: HWND, level: f64) -> Option<u32> {
        let monitor = unsafe { GetDpiForWindow(hwnd) };
        (monitor > 0 && !unsafe { IsIconic(hwnd) }.as_bool()).then(|| super::dpi_for(monitor, level))
    }

    pub fn apply(raw: isize, level: f64) {
        let hwnd = HWND(raw as *mut _);
        if !unsafe { IsWindow(Some(hwnd)) }.as_bool() {
            return;
        }
        let Some(dpi) = wanted(hwnd, level) else { return };
        let mut at = RECT::default();
        if unsafe { GetWindowRect(hwnd, &mut at) }.is_err() {
            return;
        }
        let packed = (dpi & 0xffff) as usize;
        unsafe { SendMessageW(hwnd, WM_DPICHANGED, Some(WPARAM(packed | packed << 16)), Some(LPARAM(&raw const at as isize))) };
        let mut client = RECT::default();
        unsafe {
            let _ = SetWindowPos(hwnd, None, at.left, at.top, at.right - at.left, at.bottom - at.top, SWP_NOZORDER | SWP_NOACTIVATE);
            if GetClientRect(hwnd, &mut client).is_ok() {
                let kind = if IsZoomed(hwnd).as_bool() { SIZE_MAXIMIZED } else { SIZE_RESTORED };
                let size = (client.right & 0xffff) as isize | ((client.bottom & 0xffff) as isize) << 16;
                SendMessageW(hwnd, WM_SIZE, Some(WPARAM(kind as usize)), Some(LPARAM(size)));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{point, px};

    #[test]
    fn one_wheel_notch_is_one_step_and_a_touchpad_adds_up() {
        let lines = |y| ScrollDelta::Lines(point(0.0, y));
        assert_eq!(wheel_action(0.0, &lines(3.0)), (0.0, Some("in")));
        assert_eq!(wheel_action(50.0, &lines(-1.0)), (0.0, Some("out")));
        assert_eq!(wheel_action(5.0, &lines(0.0)).1, None);
        let pixels = |y: f32| ScrollDelta::Pixels(point(px(0.0), px(y)));
        assert_eq!(wheel_action(0.0, &pixels(20.0)), (20.0, None));
        assert_eq!(wheel_action(45.0, &pixels(20.0)), (0.0, Some("in")));
        assert_eq!(wheel_action(-45.0, &pixels(-20.0)), (0.0, Some("out")));
    }

    #[cfg(feature = "host")]
    #[test]
    fn the_monitor_scale_is_kept_and_multiplied() {
        assert_eq!(dpi_for(96, 0.0), 96);
        assert_eq!(dpi_for(144, 1.0), 173);
        assert_eq!(dpi_for(96, -3.0), 56);
    }
}
