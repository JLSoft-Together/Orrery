use std::sync::OnceLock;
use std::time::Instant;

use s5core::geom::IRect;
use windows::Win32::Foundation::{CloseHandle, FILETIME, HWND, POINT, RECT};
use windows::Win32::Graphics::Gdi::{
    BI_RGB, BITMAPINFO, BITMAPINFOHEADER, BitBlt, CombineRgn, CreateCompatibleBitmap, CreateCompatibleDC,
    CreateRectRgn, DIB_RGB_COLORS, DeleteDC, DeleteObject, GetDC, GetDIBits, HGDIOBJ, RGN_OR, ReleaseDC,
    SRCCOPY, SelectObject, ClientToScreen, SetWindowRgn,
};
use windows::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, PROCESSENTRY32W, Process32FirstW, Process32NextW, TH32CS_SNAPPROCESS,
};
use windows::Win32::System::ProcessStatus::{GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS_EX};
use windows::Win32::System::Threading::{
    GetProcessTimes, OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_TERMINATE, TerminateProcess,
};
use windows::Win32::UI::HiDpi::GetDpiForWindow;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetFocus, INPUT, INPUT_0, INPUT_KEYBOARD, INPUT_MOUSE, KEYBD_EVENT_FLAGS, KEYBDINPUT, KEYEVENTF_KEYUP,
    MOUSEEVENTF_LEFTDOWN, MOUSEEVENTF_LEFTUP, MOUSEINPUT, SendInput, VkKeyScanW,
};
use windows::Win32::UI::WindowsAndMessaging::{
    GWLP_HWNDPARENT, GetClientRect, GetForegroundWindow, GetWindowRect, HWND_NOTOPMOST,
    HWND_TOPMOST, IsWindowVisible, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SWP_NOZORDER, SetCursorPos,
    SetForegroundWindow, SetWindowLongPtrW, SetWindowPos,
};

static START: OnceLock<Instant> = OnceLock::new();

pub fn now_ms() -> f64 {
    START.get_or_init(Instant::now).elapsed().as_secs_f64() * 1000.0
}

pub fn hwnd(raw: isize) -> HWND {
    HWND(raw as *mut _)
}

pub fn set_size(h: HWND, w: i32, ht: i32) {
    unsafe {
        let _ = SetWindowPos(h, None, 0, 0, w, ht, SWP_NOMOVE | SWP_NOZORDER | SWP_NOACTIVATE);
    }
}

pub fn set_rect(h: HWND, x: i32, y: i32, w: i32, ht: i32) {
    unsafe {
        let _ = SetWindowPos(h, None, x, y, w, ht, SWP_NOZORDER | SWP_NOACTIVATE);
    }
}

pub fn set_topmost(h: HWND, on: bool) {
    unsafe {
        let _ = SetWindowPos(h, Some(if on { HWND_TOPMOST } else { HWND_NOTOPMOST }), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE);
    }
}

pub fn set_owner(popup: HWND, owner: HWND) {
    unsafe {
        SetWindowLongPtrW(popup, GWLP_HWNDPARENT, owner.0 as isize);
    }
}

pub fn client_size(h: HWND) -> (i32, i32) {
    let mut r = RECT::default();
    unsafe {
        let _ = GetClientRect(h, &mut r);
    }
    (r.right - r.left, r.bottom - r.top)
}

pub fn client_origin(h: HWND) -> (i32, i32) {
    let mut p = POINT { x: 0, y: 0 };
    unsafe {
        let _ = ClientToScreen(h, &mut p);
    }
    (p.x, p.y)
}

pub fn window_rect(h: HWND) -> IRect {
    let mut r = RECT::default();
    unsafe {
        let _ = GetWindowRect(h, &mut r);
    }
    IRect { l: r.left, t: r.top, r: r.right, b: r.bottom }
}

pub fn dpi(h: HWND) -> u32 {
    unsafe { GetDpiForWindow(h) }
}

pub fn is_visible(h: HWND) -> bool {
    unsafe { IsWindowVisible(h).as_bool() }
}

pub fn foreground() -> isize {
    unsafe { GetForegroundWindow().0 as isize }
}

pub fn focus_hwnd() -> isize {
    unsafe { GetFocus().0 as isize }
}

pub fn bring_front(h: HWND) {
    unsafe {
        let _ = SetForegroundWindow(h);
    }
}

pub fn set_region(h: HWND, rects: &[IRect]) {
    unsafe {
        let rgn = CreateRectRgn(0, 0, 0, 0);
        for r in rects.iter().filter(|r| r.w() > 0 && r.h() > 0) {
            let piece = CreateRectRgn(r.l, r.t, r.r, r.b);
            CombineRgn(Some(rgn), Some(rgn), Some(piece), RGN_OR);
            let _ = DeleteObject(HGDIOBJ(piece.0));
        }
        SetWindowRgn(h, Some(rgn), true);
    }
}

pub fn clear_region(h: HWND) {
    unsafe {
        SetWindowRgn(h, None, true);
    }
}

fn mouse(flags: windows::Win32::UI::Input::KeyboardAndMouse::MOUSE_EVENT_FLAGS) -> INPUT {
    INPUT {
        r#type: INPUT_MOUSE,
        Anonymous: INPUT_0 { mi: MOUSEINPUT { dwFlags: flags, ..Default::default() } },
    }
}

fn key(vk: u16, up: bool) -> INPUT {
    INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: windows::Win32::UI::Input::KeyboardAndMouse::VIRTUAL_KEY(vk),
                dwFlags: if up { KEYEVENTF_KEYUP } else { KEYBD_EVENT_FLAGS(0) },
                ..Default::default()
            },
        },
    }
}

pub fn click_screen(x: i32, y: i32) {
    unsafe {
        let _ = SetCursorPos(x, y);
        SendInput(&[mouse(MOUSEEVENTF_LEFTDOWN), mouse(MOUSEEVENTF_LEFTUP)], size_of::<INPUT>() as i32);
    }
}

pub fn move_cursor(x: i32, y: i32) {
    unsafe {
        let _ = SetCursorPos(x, y);
    }
}

pub fn chord(vks: &[u16]) {
    let mut inputs: Vec<INPUT> = vks.iter().map(|&v| key(v, false)).collect();
    inputs.extend(vks.iter().rev().map(|&v| key(v, true)));
    unsafe {
        SendInput(&inputs, size_of::<INPUT>() as i32);
    }
}

pub fn type_ascii(s: &str) {
    for c in s.chars() {
        let scan = unsafe { VkKeyScanW(c as u16) };
        let vk = (scan & 0xff) as u16;
        let shift = (scan >> 8) & 1 == 1;
        if shift {
            chord(&[0x10, vk]);
        } else {
            chord(&[vk]);
        }
    }
}

pub fn capture_screen(x: i32, y: i32, w: i32, h: i32) -> Vec<u8> {
    if w <= 0 || h <= 0 {
        return Vec::new();
    }
    unsafe {
        let screen = GetDC(None);
        let mem = CreateCompatibleDC(Some(screen));
        let bmp = CreateCompatibleBitmap(screen, w, h);
        let old = SelectObject(mem, HGDIOBJ(bmp.0));
        let _ = BitBlt(mem, 0, 0, w, h, Some(screen), x, y, SRCCOPY);
        let mut bi = BITMAPINFO::default();
        bi.bmiHeader = BITMAPINFOHEADER {
            biSize: size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: w,
            biHeight: -h,
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB.0,
            ..Default::default()
        };
        let mut buf = vec![0u8; (w * h * 4) as usize];
        GetDIBits(mem, bmp, 0, h as u32, Some(buf.as_mut_ptr().cast()), &mut bi, DIB_RGB_COLORS);
        SelectObject(mem, old);
        let _ = DeleteObject(HGDIOBJ(bmp.0));
        let _ = DeleteDC(mem);
        ReleaseDC(None, screen);
        buf
    }
}

pub fn pixel_at(x: i32, y: i32) -> (u8, u8, u8) {
    let b = capture_screen(x, y, 1, 1);
    if b.len() < 4 { (0, 0, 0) } else { (b[2], b[1], b[0]) }
}

fn ft_ms(ft: FILETIME) -> f64 {
    let v = ((ft.dwHighDateTime as u64) << 32) | ft.dwLowDateTime as u64;
    v as f64 / 10_000.0
}

pub fn cpu_ms(pid: u32) -> f64 {
    unsafe {
        let Ok(h) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) else { return 0.0 };
        let (mut c, mut e, mut k, mut u) = (FILETIME::default(), FILETIME::default(), FILETIME::default(), FILETIME::default());
        let ok = GetProcessTimes(h, &mut c, &mut e, &mut k, &mut u).is_ok();
        let _ = CloseHandle(h);
        if ok { ft_ms(k) + ft_ms(u) } else { 0.0 }
    }
}

pub fn private_mb(pid: u32) -> f64 {
    unsafe {
        let Ok(h) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) else { return 0.0 };
        let mut c = PROCESS_MEMORY_COUNTERS_EX::default();
        c.cb = size_of::<PROCESS_MEMORY_COUNTERS_EX>() as u32;
        let ok = GetProcessMemoryInfo(h, (&mut c as *mut PROCESS_MEMORY_COUNTERS_EX).cast(), c.cb).is_ok();
        let _ = CloseHandle(h);
        if ok { c.PrivateUsage as f64 / 1_048_576.0 } else { 0.0 }
    }
}

pub fn kill(pid: u32) -> bool {
    unsafe {
        let Ok(h) = OpenProcess(PROCESS_TERMINATE, false, pid) else { return false };
        let ok = TerminateProcess(h, 1).is_ok();
        let _ = CloseHandle(h);
        ok
    }
}

pub fn process_table() -> Vec<(u32, u32, String)> {
    let mut out = Vec::new();
    unsafe {
        let Ok(snap) = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) else { return out };
        let mut e = PROCESSENTRY32W { dwSize: size_of::<PROCESSENTRY32W>() as u32, ..Default::default() };
        if Process32FirstW(snap, &mut e).is_ok() {
            loop {
                let n = e.szExeFile.iter().take_while(|&&c| c != 0).map(|&c| c as u8 as char).collect::<String>();
                out.push((e.th32ProcessID, e.th32ParentProcessID, n));
                if Process32NextW(snap, &mut e).is_err() {
                    break;
                }
            }
        }
        let _ = CloseHandle(snap);
    }
    out
}

pub fn descendants(root: u32) -> Vec<(u32, String)> {
    let table = process_table();
    let mut found: Vec<(u32, String)> = Vec::new();
    let mut frontier = vec![root];
    while let Some(p) = frontier.pop() {
        for (pid, ppid, name) in &table {
            if *ppid == p && !found.iter().any(|(f, _)| f == pid) {
                found.push((*pid, name.clone()));
                frontier.push(*pid);
            }
        }
    }
    found
}

pub fn webview_pids(root: u32) -> Vec<u32> {
    descendants(root).into_iter().filter(|(_, n)| n.eq_ignore_ascii_case("msedgewebview2.exe")).map(|(p, _)| p).collect()
}

pub fn webview_private_mb(root: u32) -> f64 {
    webview_pids(root).into_iter().map(private_mb).sum()
}

pub fn webview_cpu_ms(root: u32) -> f64 {
    webview_pids(root).into_iter().map(cpu_ms).sum()
}

pub fn show_window(h: HWND, on: bool) {
    use windows::Win32::UI::WindowsAndMessaging::{SW_HIDE, SW_SHOWNA, ShowWindow};
    unsafe {
        let _ = ShowWindow(h, if on { SW_SHOWNA } else { SW_HIDE });
    }
}

pub fn print_window(h: HWND, w: i32, ht: i32) -> Vec<u8> {
    use windows::Win32::Storage::Xps::{PRINT_WINDOW_FLAGS, PrintWindow};
    if w <= 0 || ht <= 0 {
        return Vec::new();
    }
    unsafe {
        let screen = GetDC(None);
        let mem = CreateCompatibleDC(Some(screen));
        let bmp = CreateCompatibleBitmap(screen, w, ht);
        let old = SelectObject(mem, HGDIOBJ(bmp.0));
        let _ = PrintWindow(h, mem, PRINT_WINDOW_FLAGS(3));
        let mut bi = BITMAPINFO::default();
        bi.bmiHeader = BITMAPINFOHEADER {
            biSize: size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: w,
            biHeight: -ht,
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB.0,
            ..Default::default()
        };
        let mut buf = vec![0u8; (w * ht * 4) as usize];
        GetDIBits(mem, bmp, 0, ht as u32, Some(buf.as_mut_ptr().cast()), &mut bi, DIB_RGB_COLORS);
        SelectObject(mem, old);
        let _ = DeleteObject(HGDIOBJ(bmp.0));
        let _ = DeleteDC(mem);
        ReleaseDC(None, screen);
        buf
    }
}

pub fn refresh_hz() -> u32 {
    use windows::Win32::Graphics::Gdi::{DEVMODEW, ENUM_CURRENT_SETTINGS, EnumDisplaySettingsW};
    let mut dm = DEVMODEW { dmSize: size_of::<DEVMODEW>() as u16, ..Default::default() };
    unsafe {
        if EnumDisplaySettingsW(windows::core::PCWSTR::null(), ENUM_CURRENT_SETTINGS, &mut dm).as_bool() {
            dm.dmDisplayFrequency
        } else {
            0
        }
    }
}

pub fn close_window(h: HWND) {
    use windows::Win32::UI::WindowsAndMessaging::{PostMessageW, WM_CLOSE};
    unsafe {
        let _ = PostMessageW(Some(h), WM_CLOSE, Default::default(), Default::default());
    }
}

pub fn run_command(program: &str, args: &[&str]) -> String {
    use std::os::windows::process::CommandExt;
    let out = std::process::Command::new(program).args(args).creation_flags(0x0800_0000).output();
    match out {
        Ok(o) => String::from_utf8_lossy(&o.stdout).to_string(),
        Err(_) => String::new(),
    }
}

pub fn system_busy() -> (u64, u64) {
    use windows::Win32::System::Threading::GetSystemTimes;
    let (mut i, mut k, mut u) = (FILETIME::default(), FILETIME::default(), FILETIME::default());
    unsafe {
        let _ = GetSystemTimes(Some(&mut i), Some(&mut k), Some(&mut u));
    }
    let f = |t: FILETIME| ((t.dwHighDateTime as u64) << 32) | t.dwLowDateTime as u64;
    let total = f(k) + f(u);
    (total - f(i), total)
}

pub fn ensure_front(h: HWND) -> bool {
    use windows::Win32::System::Threading::GetCurrentThreadId;
    use windows::Win32::UI::Input::KeyboardAndMouse::SetActiveWindow;
    use windows::Win32::UI::WindowsAndMessaging::{BringWindowToTop, GetWindowThreadProcessId};
    unsafe {
        if GetForegroundWindow() == h {
            return true;
        }
        let fg = GetForegroundWindow();
        let fg_thread = GetWindowThreadProcessId(fg, None);
        let me = GetCurrentThreadId();
        let attach = fg_thread != 0 && fg_thread != me;
        if attach {
            let _ = windows::Win32::System::Threading::AttachThreadInput(me, fg_thread, true);
        }
        let _ = BringWindowToTop(h);
        let _ = SetForegroundWindow(h);
        let _ = SetActiveWindow(h);
        if attach {
            let _ = windows::Win32::System::Threading::AttachThreadInput(me, fg_thread, false);
        }
        GetForegroundWindow() == h
    }
}
