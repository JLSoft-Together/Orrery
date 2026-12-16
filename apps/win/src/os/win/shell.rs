use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use windows::Win32::Foundation::HWND;

use super::{taskbar, tray};
use crate::os::dwm;
use crate::os::{Flash, OsEvent, OsShell, TrayItem, TrayLabels, colorref};

pub struct WinShell {
    main: HWND,
    msg: tray::MsgWindow,
    bar: taskbar::Taskbar,
    rx: async_channel::Receiver<OsEvent>,
}

impl WinShell {
    pub fn attach(window: &gpui::Window, key: &str) -> Option<WinShell> {
        let handle = HasWindowHandle::window_handle(window).ok()?;
        let main = match handle.as_raw() {
            RawWindowHandle::Win32(h) => HWND(h.hwnd.get() as *mut core::ffi::c_void),
            _ => return None,
        };
        let (tx, rx) = async_channel::unbounded();
        let msg = tray::MsgWindow::create(key, main, tx)?;
        Some(WinShell { main, msg, bar: taskbar::Taskbar::new(), rx })
    }
}

impl OsShell for WinShell {
    fn set_theme(&self, dark: bool, caption: gpui::Hsla, text: gpui::Hsla) {
        dwm::apply(self.main, dark, colorref(caption), colorref(text));
    }

    fn set_waiting(&self, count: usize, tooltip: &str) {
        self.msg.set_waiting(count, tooltip);
    }

    fn set_menu(&self, labels: &TrayLabels) {
        self.msg.set_menu(labels);
    }

    fn set_badge(&self, count: usize) {
        self.bar.overlay(self.main, count, &count.to_string());
    }

    fn flash(&self, kind: Flash) {
        taskbar::flash(self.main, kind);
    }

    fn set_sessions(&self, items: &[TrayItem]) {
        self.msg.set_sessions(items);
    }

    fn events(&self) -> async_channel::Receiver<OsEvent> {
        self.rx.clone()
    }
}
