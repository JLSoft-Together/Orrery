use std::cell::RefCell;
use std::sync::OnceLock;

use windows::Win32::Foundation::{HINSTANCE, HWND, LPARAM, LRESULT, POINT, WPARAM};
use windows::Win32::System::DataExchange::COPYDATASTRUCT;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Shell::{NIF_ICON, NIF_MESSAGE, NIF_TIP, NIM_ADD, NIM_DELETE, NIM_MODIFY, NOTIFY_ICON_MESSAGE, NOTIFYICONDATAW, Shell_NotifyIconW};
use windows::Win32::UI::WindowsAndMessaging::{
    AppendMenuW, CreatePopupMenu, CreateWindowExW, DefWindowProcW, DestroyMenu, DestroyWindow, GetCursorPos, HICON, HWND_MESSAGE, MF_SEPARATOR, MF_STRING, PostMessageW,
    RegisterClassW, RegisterWindowMessageW, SetForegroundWindow, TPM_NONOTIFY, TPM_RETURNCMD, TPM_RIGHTBUTTON, TrackPopupMenu, UnregisterClassW, WINDOW_EX_STYLE, WINDOW_STYLE,
    WM_APP, WM_CONTEXTMENU, WM_COPYDATA, WM_LBUTTONUP, WM_NULL, WM_RBUTTONUP, WNDCLASSW,
};
use windows::core::{HSTRING, PCWSTR, w};

use super::icon::{OwnedIcon, app_icon, badge_icon};
use crate::os::instance::{COPYDATA_ID, class_name, decode_copydata, filter_args};
use crate::os::links::event_for_args;
use crate::os::{OsEvent, TRAY_MAX, TrayItem, TrayLabels};

const WM_TRAY: u32 = WM_APP + 0x51;
const TRAY_ID: u32 = 1;
const CMD_OPEN: usize = 1;
const CMD_QUIT: usize = 2;
const CMD_SESSION: usize = 100;
const COPYDATA_MAX: u32 = 8 * 1024;

struct State {
    hwnd: HWND,
    main: HWND,
    tx: async_channel::Sender<OsEvent>,
    app_icon: HICON,
    badge: Option<OwnedIcon>,
    tip: String,
    open: HSTRING,
    quit: HSTRING,
    items: Vec<TrayItem>,
}

thread_local! {
    static STATE: RefCell<Option<State>> = const { RefCell::new(None) };
}

fn taskbar_created() -> u32 {
    static MSG: OnceLock<u32> = OnceLock::new();
    *MSG.get_or_init(|| unsafe { RegisterWindowMessageW(w!("TaskbarCreated")) })
}

fn send(event: OsEvent) {
    let tx = STATE.with(|s| s.borrow().as_ref().map(|s| s.tx.clone()));
    if let Some(tx) = tx {
        let _ = tx.try_send(event);
    }
}

fn notify(op: NOTIFY_ICON_MESSAGE, hwnd: HWND, icon: HICON, tip: &str) -> bool {
    let mut data = NOTIFYICONDATAW {
        cbSize: size_of::<NOTIFYICONDATAW>() as u32,
        hWnd: hwnd,
        uID: TRAY_ID,
        uFlags: NIF_MESSAGE | NIF_ICON | NIF_TIP,
        uCallbackMessage: WM_TRAY,
        hIcon: icon,
        ..Default::default()
    };
    let max = data.szTip.len() - 1;
    for (dst, src) in data.szTip.iter_mut().zip(tip.encode_utf16().take(max)) {
        *dst = src;
    }
    unsafe { Shell_NotifyIconW(op, &data) }.as_bool()
}

fn current(s: &State) -> HICON {
    s.badge.as_ref().map(|b| b.0).unwrap_or(s.app_icon)
}

fn readd() {
    STATE.with(|s| {
        if let Some(s) = s.borrow().as_ref() {
            notify(NIM_ADD, s.hwnd, current(s), &s.tip);
        }
    });
}

fn menu(hwnd: HWND) {
    let Some((owner, open, quit, items)) = STATE.with(|s| s.borrow().as_ref().map(|s| (s.main, s.open.clone(), s.quit.clone(), s.items.clone()))) else { return };
    let owner = if owner.is_invalid() { hwnd } else { owner };
    let Ok(popup) = (unsafe { CreatePopupMenu() }) else { return };
    let cmd = unsafe {
        for (i, item) in items.iter().take(TRAY_MAX).enumerate() {
            let _ = AppendMenuW(popup, MF_STRING, CMD_SESSION + i, &HSTRING::from(item.label.as_str()));
        }
        if !items.is_empty() {
            let _ = AppendMenuW(popup, MF_SEPARATOR, 0, PCWSTR::null());
        }
        let _ = AppendMenuW(popup, MF_STRING, CMD_OPEN, &open);
        let _ = AppendMenuW(popup, MF_SEPARATOR, 0, PCWSTR::null());
        let _ = AppendMenuW(popup, MF_STRING, CMD_QUIT, &quit);
        let mut pt = POINT::default();
        let _ = GetCursorPos(&mut pt);
        let _ = SetForegroundWindow(owner);
        let cmd = TrackPopupMenu(popup, TPM_RETURNCMD | TPM_NONOTIFY | TPM_RIGHTBUTTON, pt.x, pt.y, None, owner, None);
        let _ = PostMessageW(Some(owner), WM_NULL, WPARAM(0), LPARAM(0));
        let _ = DestroyMenu(popup);
        cmd.0 as usize
    };
    match cmd {
        CMD_OPEN => send(OsEvent::ShowMain),
        CMD_QUIT => send(OsEvent::Quit),
        c if c >= CMD_SESSION => {
            if let Some(item) = items.get(c - CMD_SESSION) {
                send(OsEvent::OpenSession { machine: item.machine.clone(), id: item.id.clone() });
            }
        }
        _ => {}
    }
}

unsafe fn copydata(lparam: LPARAM) -> bool {
    let Some(cds) = (unsafe { (lparam.0 as *const COPYDATASTRUCT).as_ref() }) else { return false };
    if cds.dwData != COPYDATA_ID || cds.lpData.is_null() || cds.cbData > COPYDATA_MAX || !cds.cbData.is_multiple_of(2) {
        return false;
    }
    let data = unsafe { core::slice::from_raw_parts(cds.lpData as *const u16, cds.cbData as usize / 2) };
    match decode_copydata(data) {
        Some((_cwd, args)) => {
            send(event_for_args(&filter_args(&args)));
            true
        }
        None => false,
    }
}

unsafe extern "system" fn wndproc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    match msg {
        WM_TRAY => {
            match lparam.0 as u32 {
                WM_LBUTTONUP => send(OsEvent::ShowMain),
                WM_RBUTTONUP | WM_CONTEXTMENU => menu(hwnd),
                _ => {}
            }
            LRESULT(0)
        }
        WM_COPYDATA => LRESULT(isize::from(unsafe { copydata(lparam) })),
        m if m != 0 && m == taskbar_created() => {
            readd();
            LRESULT(0)
        }
        _ => unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) },
    }
}

pub struct MsgWindow {
    hwnd: HWND,
    class: HSTRING,
    hinst: HINSTANCE,
}

impl MsgWindow {
    pub fn create(key: &str, main: HWND, tx: async_channel::Sender<OsEvent>) -> Option<MsgWindow> {
        let class = HSTRING::from(class_name(key));
        let hinst = HINSTANCE(unsafe { GetModuleHandleW(None) }.ok()?.0);
        let wc = WNDCLASSW { lpfnWndProc: Some(wndproc), hInstance: hinst, lpszClassName: PCWSTR(class.as_ptr()), ..Default::default() };
        if unsafe { RegisterClassW(&wc) } == 0 {
            eprintln!("orrery-win: register tray class failed");
        }
        let hwnd = unsafe { CreateWindowExW(WINDOW_EX_STYLE(0), &class, w!("Orrery"), WINDOW_STYLE(0), 0, 0, 0, 0, Some(HWND_MESSAGE), None, Some(hinst), None) };
        let hwnd = match hwnd {
            Ok(h) => h,
            Err(e) => {
                eprintln!("orrery-win: tray window: {e}");
                let _ = unsafe { UnregisterClassW(&class, Some(hinst)) };
                return None;
            }
        };
        taskbar_created();
        let labels = TrayLabels::default();
        let state = State {
            hwnd,
            main,
            tx,
            app_icon: app_icon(),
            badge: None,
            tip: "Orrery".into(),
            open: HSTRING::from(labels.open),
            quit: HSTRING::from(labels.quit),
            items: Vec::new(),
        };
        if !notify(NIM_ADD, hwnd, state.app_icon, &state.tip) {
            eprintln!("orrery-win: tray icon add failed");
        }
        STATE.with(|s| *s.borrow_mut() = Some(state));
        Some(MsgWindow { hwnd, class, hinst })
    }

    pub fn set_menu(&self, labels: &TrayLabels) {
        STATE.with(|s| {
            if let Some(state) = s.borrow_mut().as_mut() {
                state.open = HSTRING::from(labels.open.as_str());
                state.quit = HSTRING::from(labels.quit.as_str());
            }
        });
    }

    pub fn set_sessions(&self, items: &[TrayItem]) {
        STATE.with(|s| {
            if let Some(state) = s.borrow_mut().as_mut() {
                state.items = items.iter().take(TRAY_MAX).cloned().collect();
            }
        });
    }

    pub fn set_waiting(&self, count: usize, tooltip: &str) {
        STATE.with(|s| {
            let mut guard = s.borrow_mut();
            let Some(state) = guard.as_mut() else { return };
            let old = std::mem::replace(&mut state.badge, if count > 0 { badge_icon(count) } else { None });
            state.tip = tooltip.to_owned();
            notify(NIM_MODIFY, state.hwnd, current(state), &state.tip);
            drop(old);
        });
    }
}

impl Drop for MsgWindow {
    fn drop(&mut self) {
        let data = NOTIFYICONDATAW { cbSize: size_of::<NOTIFYICONDATAW>() as u32, hWnd: self.hwnd, uID: TRAY_ID, ..Default::default() };
        unsafe {
            let _ = Shell_NotifyIconW(NIM_DELETE, &data);
        }
        STATE.with(|s| s.borrow_mut().take());
        unsafe {
            let _ = DestroyWindow(self.hwnd);
            let _ = UnregisterClassW(&self.class, Some(self.hinst));
        }
    }
}
