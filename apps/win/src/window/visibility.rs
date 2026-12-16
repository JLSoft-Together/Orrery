use std::sync::Mutex;

use gpui::Window;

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

#[cfg(windows)]
fn show_hwnd(window: &Window, show: bool) {
    use windows::Win32::UI::WindowsAndMessaging::{IsIconic, IsWindowVisible, SW_HIDE, SW_RESTORE, SW_SHOW, ShowWindow};
    let Some(hwnd) = crate::os::dwm::hwnd_of(window) else { return };
    if !show {
        let _ = unsafe { ShowWindow(hwnd, SW_HIDE) };
    } else if unsafe { IsIconic(hwnd) }.as_bool() {
        let _ = unsafe { ShowWindow(hwnd, SW_RESTORE) };
    } else if !unsafe { IsWindowVisible(hwnd) }.as_bool() {
        let _ = unsafe { ShowWindow(hwnd, SW_SHOW) };
    }
}

#[cfg(windows)]
pub fn hide(window: &mut Window) {
    crate::ui::motion::set_visible(false);
    window.refresh();
    show_hwnd(window, false);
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
    show_hwnd(window, true);
    window.activate_window();
    crate::ui::motion::set_visible(true);
    window.refresh();
    report(true);
}
