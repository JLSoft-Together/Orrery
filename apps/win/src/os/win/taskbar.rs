use windows::Win32::Foundation::HWND;
use windows::Win32::System::Com::{CLSCTX_INPROC_SERVER, CoCreateInstance};
use windows::Win32::UI::Shell::{ITaskbarList3, TaskbarList};
use windows::Win32::UI::WindowsAndMessaging::{FLASHWINFO, FLASHWINFO_FLAGS, FlashWindowEx, HICON};
use windows::core::{HSTRING, PCWSTR};

use super::icon::badge_icon;
use crate::os::{Flash, flash_flags};

pub struct Taskbar {
    list: Option<ITaskbarList3>,
}

impl Taskbar {
    pub fn new() -> Taskbar {
        let list = unsafe { CoCreateInstance::<_, ITaskbarList3>(&TaskbarList, None, CLSCTX_INPROC_SERVER) }.ok();
        let list = list.filter(|l| unsafe { l.HrInit() }.is_ok());
        if list.is_none() {
            eprintln!("orrery-win: taskbar list unavailable");
        }
        Taskbar { list }
    }

    pub fn overlay(&self, hwnd: HWND, count: usize, label: &str) {
        let Some(list) = &self.list else { return };
        let icon = (count > 0).then(|| badge_icon(count)).flatten();
        let handle = icon.as_ref().map(|i| i.0).unwrap_or(HICON::default());
        let desc = HSTRING::from(label);
        let res = unsafe { list.SetOverlayIcon(hwnd, handle, if count > 0 { PCWSTR(desc.as_ptr()) } else { PCWSTR::null() }) };
        if let Err(e) = res {
            eprintln!("orrery-win: taskbar overlay: {e}");
        }
        drop(icon);
    }
}

pub fn flash(hwnd: HWND, kind: Flash) {
    let (flags, count) = flash_flags(kind);
    let info = FLASHWINFO { cbSize: size_of::<FLASHWINFO>() as u32, hwnd, dwFlags: FLASHWINFO_FLAGS(flags), uCount: count, dwTimeout: 0 };
    let _ = unsafe { FlashWindowEx(&info) };
}
