use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::core::BOOL;
use windows::Win32::UI::Input::KeyboardAndMouse::{VK_DOWN, VK_ESCAPE, VK_RETURN};
use windows::Win32::UI::WindowsAndMessaging::{
    EnumWindows, GetClassNameW, GetWindowTextW, GetWindowThreadProcessId, IsWindowVisible, PostMessageW, WM_KEYDOWN, WM_KEYUP, WM_LBUTTONUP, WM_RBUTTONUP,
};

pub const WM_USER_TRAYICON: u32 = 6002;

struct Search {
    class: &'static str,
    title: Option<String>,
    visible_only: bool,
    found: Option<HWND>,
}

unsafe extern "system" fn each(hwnd: HWND, lparam: LPARAM) -> BOOL {
    let s = unsafe { &mut *(lparam.0 as *mut Search) };
    let mut pid = 0u32;
    unsafe { GetWindowThreadProcessId(hwnd, Some(&mut pid)) };
    if pid != std::process::id() {
        return true.into();
    }
    if s.visible_only && !unsafe { IsWindowVisible(hwnd) }.as_bool() {
        return true.into();
    }
    let mut buf = [0u16; 256];
    if !s.class.is_empty() {
        let n = unsafe { GetClassNameW(hwnd, &mut buf) } as usize;
        if String::from_utf16_lossy(&buf[..n]) != s.class {
            return true.into();
        }
    }
    if let Some(title) = &s.title {
        let n = unsafe { GetWindowTextW(hwnd, &mut buf) } as usize;
        if &String::from_utf16_lossy(&buf[..n]) != title {
            return true.into();
        }
    }
    s.found = Some(hwnd);
    false.into()
}

fn find(class: &'static str, title: Option<&str>, visible_only: bool) -> Option<HWND> {
    let mut s = Search { class, title: title.map(str::to_owned), visible_only, found: None };
    unsafe {
        let _ = EnumWindows(Some(each), LPARAM(&mut s as *mut Search as isize));
    }
    s.found
}

pub fn own_window(title: &str) -> Option<HWND> {
    find("", Some(title), true)
}

pub fn tray_window() -> Option<HWND> {
    find("tray_icon_app", None, false)
}

pub fn popup_menu() -> Option<HWND> {
    find("#32768", None, true)
}

pub fn fake_tray_click(right: bool) -> bool {
    let Some(h) = tray_window() else { return false };
    let msg = if right { WM_RBUTTONUP } else { WM_LBUTTONUP };
    unsafe { PostMessageW(Some(h), WM_USER_TRAYICON, WPARAM(0), LPARAM(msg as isize)).is_ok() }
}

pub fn menu_keys(downs: usize, enter: bool) -> bool {
    let Some(h) = popup_menu() else { return false };
    let key = |vk: u16, w: &mut bool| unsafe {
        *w &= PostMessageW(Some(h), WM_KEYDOWN, WPARAM(vk as usize), LPARAM(0)).is_ok();
        *w &= PostMessageW(Some(h), WM_KEYUP, WPARAM(vk as usize), LPARAM(0)).is_ok();
    };
    let mut ok = true;
    for _ in 0..downs {
        key(VK_DOWN.0, &mut ok);
    }
    key(if enter { VK_RETURN.0 } else { VK_ESCAPE.0 }, &mut ok);
    ok
}
