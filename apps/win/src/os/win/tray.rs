use std::cell::RefCell;
use std::sync::OnceLock;

use windows::Win32::Foundation::{HINSTANCE, HWND, LPARAM, LRESULT, POINT, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Shell::{NIF_ICON, NIF_MESSAGE, NIF_TIP, NIM_ADD, NIM_DELETE, NIM_MODIFY, NOTIFY_ICON_MESSAGE, NOTIFYICONDATAW, Shell_NotifyIconW};
use windows::Win32::UI::WindowsAndMessaging::{
    AppendMenuW, CreatePopupMenu, CreateWindowExW, DefWindowProcW, DestroyMenu, DestroyWindow, GetCursorPos, HICON, HWND_MESSAGE, MF_CHECKED, MF_GRAYED, MF_SEPARATOR, MF_STRING,
    PostMessageW, RegisterClassW, RegisterWindowMessageW, SetForegroundWindow, TPM_NONOTIFY, TPM_RETURNCMD, TPM_RIGHTBUTTON, TrackPopupMenu, UnregisterClassW, WINDOW_EX_STYLE,
    WINDOW_STYLE, WM_APP, WM_CONTEXTMENU, WM_LBUTTONUP, WM_NULL, WM_POWERBROADCAST, WM_RBUTTONUP, WNDCLASSW,
};
use windows::core::{HSTRING, PCWSTR, w};

use super::icon::{OwnedIcon, app_icon, png_icon};
use crate::os::OsEvent;
use crate::os::instance::class_name;
use crate::os::tray_icons;
use crate::os::tray_menu::{MenuItemModel, TrayView, event_of};

const WM_TRAY: u32 = WM_APP + 0x51;
const TRAY_ID: u32 = 1;
const CMD_BASE: usize = 100;

struct State {
    hwnd: HWND,
    main: HWND,
    tx: async_channel::Sender<OsEvent>,
    app_icon: HICON,
    icon: Option<OwnedIcon>,
    tip: String,
    items: Vec<MenuItemModel>,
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
    s.icon.as_ref().map(|b| b.0).unwrap_or(s.app_icon)
}

fn readd() {
    STATE.with(|s| {
        if let Some(s) = s.borrow().as_ref() {
            notify(NIM_ADD, s.hwnd, current(s), &s.tip);
        }
    });
}

fn menu_label(label: &str) -> HSTRING {
    HSTRING::from(label.replace('&', "&&"))
}

fn menu(hwnd: HWND) {
    let Some((owner, items)) = STATE.with(|s| s.borrow().as_ref().map(|s| (s.main, s.items.clone()))) else { return };
    let owner = if owner.is_invalid() { hwnd } else { owner };
    let Ok(popup) = (unsafe { CreatePopupMenu() }) else { return };
    let cmd = unsafe {
        for (i, item) in items.iter().enumerate() {
            let id = CMD_BASE + i;
            let _ = match item {
                MenuItemModel::Separator => AppendMenuW(popup, MF_SEPARATOR, 0, PCWSTR::null()),
                MenuItemModel::Header { label, .. } => AppendMenuW(popup, MF_STRING | MF_GRAYED, id, &menu_label(label)),
                MenuItemModel::Entry { label, enabled, .. } => AppendMenuW(popup, if *enabled { MF_STRING } else { MF_STRING | MF_GRAYED }, id, &menu_label(label)),
                MenuItemModel::Check { label, enabled, checked, .. } => {
                    let mut flags = MF_STRING;
                    if !*enabled {
                        flags |= MF_GRAYED;
                    }
                    if *checked {
                        flags |= MF_CHECKED;
                    }
                    AppendMenuW(popup, flags, id, &menu_label(label))
                }
            };
        }
        let mut pt = POINT::default();
        let _ = GetCursorPos(&mut pt);
        let _ = SetForegroundWindow(owner);
        let cmd = TrackPopupMenu(popup, TPM_RETURNCMD | TPM_NONOTIFY | TPM_RIGHTBUTTON, pt.x, pt.y, None, owner, None);
        let _ = PostMessageW(Some(owner), WM_NULL, WPARAM(0), LPARAM(0));
        let _ = DestroyMenu(popup);
        cmd.0 as usize
    };
    if let Some(event) = cmd.checked_sub(CMD_BASE).and_then(|i| items.get(i)).and_then(event_of) {
        send(event);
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
        WM_POWERBROADCAST => {
            if let Some(ev) = crate::os::power::from_wparam(wparam.0 as u32) {
                crate::os::power::on_event(ev);
            }
            LRESULT(1)
        }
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
    _power: Option<super::power::Registration>,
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
        let state = State { hwnd, main, tx, app_icon: app_icon(), icon: None, tip: "Orrery".into(), items: Vec::new() };
        if !notify(NIM_ADD, hwnd, state.app_icon, &state.tip) {
            eprintln!("orrery-win: tray icon add failed");
        }
        STATE.with(|s| *s.borrow_mut() = Some(state));
        let _power = super::power::register(hwnd);
        Some(MsgWindow { hwnd, class, hinst, _power })
    }

    pub fn apply(&self, view: &TrayView) {
        let icon = png_icon(tray_icons::bytes(view.icon), tray_icons::pixel_size(view.icon) as i32);
        STATE.with(|s| {
            let mut guard = s.borrow_mut();
            let Some(state) = guard.as_mut() else { return };
            state.items = view.items.clone();
            state.tip = view.tooltip.clone();
            if icon.is_some() {
                state.icon = icon;
            }
            notify(NIM_MODIFY, state.hwnd, current(state), &state.tip);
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
