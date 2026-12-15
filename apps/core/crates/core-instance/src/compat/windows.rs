use std::cell::RefCell;
use std::io;
use std::sync::Arc;
use std::thread::JoinHandle;
use std::time::Instant;

use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows_sys::Win32::System::DataExchange::COPYDATASTRUCT;
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::System::Threading::GetCurrentThreadId;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, GetMessageW, PostThreadMessageW, RegisterClassExW, TranslateMessage, UnregisterClassW, MSG, WM_COPYDATA, WM_QUIT,
    WNDCLASSEXW, WS_EX_LAYERED, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_EX_TRANSPARENT, WS_POPUP,
};

use super::{decode_win, Inbox, TauriNames, PACKET_MAX, WM_COPYDATA_NUL};
use crate::lock::{create_mutex, mutex_exists, wide, Mutex};

thread_local! {
    static INBOX: RefCell<Option<Arc<Inbox>>> = const { RefCell::new(None) };
}

pub enum Hold {
    Held(Holder),
    LegacyRunning,
}

pub struct Holder {
    _mutex: Mutex,
    thread_id: u32,
    thread: Option<JoinHandle<()>>,
}

impl Drop for Holder {
    fn drop(&mut self) {
        unsafe { PostThreadMessageW(self.thread_id, WM_QUIT, 0, 0) };
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
    }
}

pub fn legacy_alive(names: &TauriNames) -> bool {
    mutex_exists(&names.mutex)
}

fn copydata(lparam: LPARAM) -> bool {
    let Some(cds) = (unsafe { (lparam as *const COPYDATASTRUCT).as_ref() }) else { return false };
    if cds.dwData != WM_COPYDATA_NUL || cds.lpData.is_null() || cds.cbData as usize > PACKET_MAX {
        return false;
    }
    let bytes = unsafe { std::slice::from_raw_parts(cds.lpData as *const u8, cds.cbData as usize) };
    let packet = decode_win(bytes);
    INBOX.with(|i| i.borrow().as_ref().is_some_and(|inbox| inbox.deliver(packet, Instant::now())))
}

unsafe extern "system" fn wndproc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if msg == WM_COPYDATA {
        return LRESULT::from(copydata(lparam));
    }
    unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) }
}

fn run_window(names: TauriNames, inbox: Arc<Inbox>, ready: std::sync::mpsc::Sender<io::Result<u32>>) {
    INBOX.with(|i| *i.borrow_mut() = Some(inbox));
    let class = wide(&names.class);
    let title = wide(&names.window);
    let hinst = unsafe { GetModuleHandleW(std::ptr::null()) };
    let wc = WNDCLASSEXW {
        cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
        style: 0,
        lpfnWndProc: Some(wndproc),
        cbClsExtra: 0,
        cbWndExtra: 0,
        hInstance: hinst,
        hIcon: std::ptr::null_mut(),
        hCursor: std::ptr::null_mut(),
        hbrBackground: std::ptr::null_mut(),
        lpszMenuName: std::ptr::null(),
        lpszClassName: class.as_ptr(),
        hIconSm: std::ptr::null_mut(),
    };
    unsafe { RegisterClassExW(&wc) };
    let ex = WS_EX_NOACTIVATE | WS_EX_TRANSPARENT | WS_EX_LAYERED | WS_EX_TOOLWINDOW;
    let hwnd = unsafe { CreateWindowExW(ex, class.as_ptr(), title.as_ptr(), WS_POPUP, 0, 0, 0, 0, std::ptr::null_mut(), std::ptr::null_mut(), hinst, std::ptr::null()) };
    if hwnd.is_null() {
        let _ = ready.send(Err(io::Error::last_os_error()));
        unsafe { UnregisterClassW(class.as_ptr(), hinst) };
        return;
    }
    let _ = ready.send(Ok(unsafe { GetCurrentThreadId() }));
    let mut msg: MSG = unsafe { std::mem::zeroed() };
    while unsafe { GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) } > 0 {
        unsafe {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
    unsafe {
        DestroyWindow(hwnd);
        UnregisterClassW(class.as_ptr(), hinst);
    }
    INBOX.with(|i| i.borrow_mut().take());
}

pub fn hold(names: &TauriNames, inbox: Arc<Inbox>) -> io::Result<Hold> {
    let Some(mutex) = create_mutex(&names.mutex)? else { return Ok(Hold::LegacyRunning) };
    let (tx, rx) = std::sync::mpsc::channel();
    let owned = names.clone();
    let thread = std::thread::Builder::new().name("orrery-tauri-compat".into()).spawn(move || run_window(owned, inbox, tx))?;
    let thread_id = rx.recv().map_err(|_| io::Error::other("compat window thread"))??;
    Ok(Hold::Held(Holder { _mutex: mutex, thread_id, thread: Some(thread) }))
}
