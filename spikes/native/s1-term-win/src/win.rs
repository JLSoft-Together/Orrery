use std::mem::size_of;
use windows_sys::Win32::Foundation::{CloseHandle, FILETIME, HWND, LPARAM, RECT};
use windows_sys::Win32::System::ProcessStatus::{GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS_EX};
use windows_sys::Win32::System::Threading::{GetProcessTimes, OpenProcess};
use windows_sys::Win32::UI::WindowsAndMessaging::*;

pub const PROCESS_QUERY_LIMITED_INFORMATION: u32 = 0x1000;

struct Find {
    pid: u32,
    found: HWND,
}

unsafe extern "system" fn each(hwnd: HWND, lp: LPARAM) -> i32 {
    let find = unsafe { &mut *(lp as *mut Find) };
    let mut pid = 0u32;
    unsafe { GetWindowThreadProcessId(hwnd, &mut pid) };
    if pid == find.pid && unsafe { IsWindowVisible(hwnd) } != 0 {
        let mut buf = [0u16; 128];
        let n = unsafe { GetWindowTextW(hwnd, buf.as_mut_ptr(), 128) } as usize;
        let title = String::from_utf16_lossy(&buf[..n]);
        let mut class = [0u16; 32];
        let cn = unsafe { GetClassNameW(hwnd, class.as_mut_ptr(), 32) } as usize;
        let class = String::from_utf16_lossy(&class[..cn]);
        if class == "Zed::Window" && title.starts_with("Orrery S1") {
            find.found = hwnd;
            return 0;
        }
    }
    1
}

pub fn find_hwnd(pid: u32) -> Option<HWND> {
    let mut find = Find { pid, found: std::ptr::null_mut() };
    unsafe { EnumWindows(Some(each), &mut find as *mut Find as LPARAM) };
    (!find.found.is_null()).then_some(find.found)
}

#[derive(Clone, Copy)]
pub struct Hwnd(pub HWND);
unsafe impl Send for Hwnd {}
unsafe impl Sync for Hwnd {}

fn lparam_xy(x: i32, y: i32) -> LPARAM {
    (((y as u32 & 0xFFFF) << 16) | (x as u32 & 0xFFFF)) as LPARAM
}

impl Hwnd {
    pub fn key(&self, vk: u16, repeat: bool) {
        self.vk(vk, repeat);
    }

    pub fn chr(&self, unit: u16) {
        unsafe { PostMessageW(self.0, WM_CHAR, unit as usize, 1) };
    }

    pub fn vk(&self, vk: u16, repeat: bool) {
        let scan = unsafe { windows_sys::Win32::UI::Input::KeyboardAndMouse::MapVirtualKeyW(vk as u32, 0) };
        let flags = if repeat { 1 | (scan << 16) | (1 << 30) } else { 1 | (scan << 16) };
        unsafe { PostMessageW(self.0, WM_KEYDOWN, vk as usize, flags as LPARAM) };
        let up = 1 | (scan << 16) | (1 << 30) | (1 << 31);
        unsafe { PostMessageW(self.0, WM_KEYUP, vk as usize, up as LPARAM) };
    }

    pub fn wheel(&self, delta: i16, x: i32, y: i32) {
        let screen = self.client_to_screen(x, y);
        let wparam = ((delta as u16 as usize) << 16) as usize;
        unsafe { PostMessageW(self.0, WM_MOUSEWHEEL, wparam, lparam_xy(screen.0, screen.1)) };
    }

    pub fn mouse(&self, msg: u32, x: i32, y: i32, left_held: bool) {
        let w = if left_held { 0x0001 } else { 0 };
        unsafe { PostMessageW(self.0, msg, w, lparam_xy(x, y)) };
    }

    pub fn client_to_screen(&self, x: i32, y: i32) -> (i32, i32) {
        let mut p = windows_sys::Win32::Foundation::POINT { x, y };
        unsafe { windows_sys::Win32::Graphics::Gdi::ClientToScreen(self.0, &mut p) };
        (p.x, p.y)
    }

    pub fn move_size(&self, x: i32, y: i32, w: i32, h: i32) {
        unsafe { SetWindowPos(self.0, std::ptr::null_mut(), x, y, w, h, SWP_NOZORDER | SWP_NOACTIVATE) };
    }

    pub fn redraw_now(&self) {
        use windows_sys::Win32::Graphics::Gdi::{RDW_INVALIDATE, RDW_UPDATENOW, RedrawWindow};
        unsafe { RedrawWindow(self.0, std::ptr::null(), std::ptr::null_mut(), RDW_INVALIDATE | RDW_UPDATENOW) };
    }

    pub fn rect(&self) -> (i32, i32, i32, i32) {
        let mut r = RECT { left: 0, top: 0, right: 0, bottom: 0 };
        unsafe { GetWindowRect(self.0, &mut r) };
        (r.left, r.top, r.right - r.left, r.bottom - r.top)
    }

    pub fn focus(&self) {
        use windows_sys::Win32::UI::Input::KeyboardAndMouse::{keybd_event, KEYEVENTF_KEYUP, VK_MENU};
        unsafe {
            keybd_event(VK_MENU as u8, 0, 0, 0);
            keybd_event(VK_MENU as u8, 0, KEYEVENTF_KEYUP, 0);
        }
        unsafe {
            ShowWindow(self.0, SW_RESTORE);
            SetForegroundWindow(self.0);
        }
    }
}

pub struct ProcStats {
    pub private_bytes: u64,
    pub cpu_ms: f64,
}

fn ft(f: FILETIME) -> f64 {
    ((f.dwHighDateTime as u64) << 32 | f.dwLowDateTime as u64) as f64 / 10_000.0
}

pub fn proc_stats(pid: u32) -> Option<ProcStats> {
    unsafe {
        let h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if h.is_null() {
            return None;
        }
        let mut mem: PROCESS_MEMORY_COUNTERS_EX = std::mem::zeroed();
        mem.cb = size_of::<PROCESS_MEMORY_COUNTERS_EX>() as u32;
        GetProcessMemoryInfo(h, &mut mem as *mut _ as *mut _, mem.cb);
        let (mut c, mut e, mut k, mut u) = (std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        GetProcessTimes(h, &mut c, &mut e, &mut k, &mut u);
        CloseHandle(h);
        Some(ProcStats { private_bytes: mem.PrivateUsage as u64, cpu_ms: ft(k) + ft(u) })
    }
}

pub fn send_ctrl_c() {
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::*;
    let key = |vk: u16, up: bool| INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 { ki: KEYBDINPUT { wVk: vk, wScan: 0, dwFlags: if up { KEYEVENTF_KEYUP } else { 0 }, time: 0, dwExtraInfo: 0 } },
    };
    let inputs = [key(VK_CONTROL, false), key(0x43, false), key(0x43, true), key(VK_CONTROL, true)];
    unsafe { SendInput(inputs.len() as u32, inputs.as_ptr(), size_of::<INPUT>() as i32) };
}

pub fn refresh_hz() -> f64 {
    use windows_sys::Win32::Graphics::Gdi::{DEVMODEW, ENUM_CURRENT_SETTINGS, EnumDisplaySettingsW};
    unsafe {
        let mut dm: DEVMODEW = std::mem::zeroed();
        dm.dmSize = size_of::<DEVMODEW>() as u16;
        if EnumDisplaySettingsW(std::ptr::null(), ENUM_CURRENT_SETTINGS, &mut dm) != 0 && dm.dmDisplayFrequency > 1 {
            return f64::from(dm.dmDisplayFrequency);
        }
    }
    60.0
}
