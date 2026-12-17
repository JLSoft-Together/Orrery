use std::sync::Mutex;

use gpui::{App, Window};

use super::bounds::{self, Monitor, PhysRect};
use super::look::SlotRef;

static SLOT: Mutex<Option<SlotRef>> = Mutex::new(None);

pub fn bind(slot: SlotRef) {
    if let Ok(mut g) = SLOT.lock() {
        *g = Some(slot);
    }
}

#[cfg(feature = "host")]
pub fn live_core() -> Option<std::sync::Arc<host_core::facade::HostCore>> {
    let slot = SLOT.lock().ok().and_then(|g| g.clone()).flatten();
    slot.filter(|s| !s.stopped()).and_then(|s| s.core().cloned())
}

#[cfg(feature = "host")]
fn report(visible: bool) {
    let slot = SLOT.lock().ok().and_then(|g| g.clone()).flatten();
    if let Some(core) = slot.filter(|s| !s.stopped()).and_then(|s| s.core().cloned()) {
        host_core::facade::vm(&core).set_visible(visible);
    }
}

#[cfg(not(feature = "host"))]
fn report(_visible: bool) {}

pub fn rescued(rect: &PhysRect, monitors: &[Monitor]) -> Option<PhysRect> {
    if bounds::on_screen(rect, monitors) {
        return None;
    }
    let m = bounds::primary(monitors)?.rect;
    let (w, h) = (rect.w.min(m.w), rect.h.min(m.h));
    Some(PhysRect { x: m.x + (m.w - w) as i32 / 2, y: m.y + (m.h - h) as i32 / 2, w, h })
}

#[cfg(windows)]
mod native {
    use std::sync::atomic::{AtomicIsize, Ordering};

    use windows::Win32::Foundation::{HWND, LPARAM, RECT, WPARAM};
    use windows::Win32::UI::WindowsAndMessaging::{
        GetWindowRect, IsIconic, IsWindowVisible, IsZoomed, PostMessageW, SW_HIDE, SW_MAXIMIZE, SW_RESTORE, SW_SHOW, SWP_NOACTIVATE, SWP_NOZORDER, SetForegroundWindow, SetWindowPos,
        ShowWindow, WM_APP,
    };

    use super::{Monitor, PhysRect, rescued};
    use crate::window::close::{self, Ask};

    pub const WM_PRESENT: u32 = WM_APP + 0x52;

    static PRESENTER: AtomicIsize = AtomicIsize::new(0);

    pub fn set_presenter(hwnd: Option<HWND>) {
        PRESENTER.store(hwnd.map_or(0, |h| h.0 as isize), Ordering::SeqCst);
    }

    pub fn present_later() -> bool {
        let raw = PRESENTER.load(Ordering::SeqCst);
        raw != 0 && unsafe { PostMessageW(Some(HWND(raw as *mut _)), WM_PRESENT, WPARAM(0), LPARAM(0)) }.is_ok()
    }

    fn rect_of(hwnd: HWND) -> Option<PhysRect> {
        let mut r = RECT::default();
        unsafe { GetWindowRect(hwnd, &mut r) }.ok()?;
        Some(PhysRect { x: r.left, y: r.top, w: (r.right - r.left).max(0) as u32, h: (r.bottom - r.top).max(0) as u32 })
    }

    fn rescue(hwnd: HWND) {
        let monitors: Vec<Monitor> = crate::window::monitors_win::enumerate().into_values().map(|p| Monitor { rect: p.rect, scale: 1.0, primary: p.primary }).collect();
        let lost = || rect_of(hwnd).and_then(|r| rescued(&r, &monitors));
        if lost().is_none() {
            return;
        }
        let zoomed = unsafe { IsZoomed(hwnd) }.as_bool();
        if zoomed {
            let _ = unsafe { ShowWindow(hwnd, SW_RESTORE) };
        }
        if let Some(to) = lost() {
            let _ = unsafe { SetWindowPos(hwnd, None, to.x, to.y, to.w as i32, to.h as i32, SWP_NOZORDER | SWP_NOACTIVATE) };
        }
        if zoomed {
            let _ = unsafe { ShowWindow(hwnd, SW_MAXIMIZE) };
        }
    }

    pub fn present(hwnd: HWND) {
        if unsafe { IsIconic(hwnd) }.as_bool() {
            let _ = unsafe { ShowWindow(hwnd, SW_RESTORE) };
        } else if !unsafe { IsWindowVisible(hwnd) }.as_bool() {
            let _ = unsafe { ShowWindow(hwnd, SW_SHOW) };
        }
        rescue(hwnd);
        let _ = unsafe { SetForegroundWindow(hwnd) };
        close::request(Ask::Activate);
    }

    pub fn conceal(window: &gpui::Window) {
        if let Some(hwnd) = crate::os::dwm::hwnd_of(window) {
            let _ = unsafe { ShowWindow(hwnd, SW_HIDE) };
        }
    }

    pub fn show(window: &gpui::Window) {
        if present_later() {
            return;
        }
        if let Some(hwnd) = crate::os::dwm::hwnd_of(window) {
            present(hwnd);
        }
        window.activate_window();
    }
}

#[cfg(windows)]
pub use native::{WM_PRESENT, present, set_presenter};

pub fn conceal_all(cx: &mut App) {
    for handle in cx.windows() {
        let _ = handle.update(cx, |_, _window, _| {
            #[cfg(windows)]
            native::conceal(_window);
        });
    }
}

#[cfg(windows)]
pub fn hide(window: &mut Window) {
    crate::ui::motion::set_visible(false);
    window.refresh();
    native::conceal(window);
    report(false);
}

#[cfg(not(windows))]
pub fn hide(window: &mut Window) {
    crate::ui::motion::set_visible(false);
    window.refresh();
    window.minimize_window();
    report(false);
}

pub fn reveal(window: &mut Window) {
    #[cfg(windows)]
    native::show(window);
    #[cfg(not(windows))]
    window.activate_window();
    crate::ui::motion::set_visible(true);
    window.refresh();
    report(true);
}
