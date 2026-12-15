use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use windows::Win32::Foundation::HWND;

use super::{dwm, tray};
use crate::os::{OsEvent, OsShell, TrayLabels, colorref};

pub struct WinShell {
    main: HWND,
    msg: tray::MsgWindow,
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
        Some(WinShell { main, msg, rx })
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

    fn events(&self) -> async_channel::Receiver<OsEvent> {
        self.rx.clone()
    }
}
