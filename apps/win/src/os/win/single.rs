use std::time::Duration;

use windows::Win32::Foundation::{CloseHandle, ERROR_ALREADY_EXISTS, GetLastError, HANDLE, HWND, LPARAM, WPARAM};
use windows::Win32::System::DataExchange::COPYDATASTRUCT;
use windows::Win32::System::Threading::CreateMutexW;
use windows::Win32::UI::WindowsAndMessaging::{ASFW_ANY, AllowSetForegroundWindow, FindWindowExW, HWND_MESSAGE, SMTO_ABORTIFHUNG, SMTO_BLOCK, SendMessageTimeoutW, WM_COPYDATA};
use windows::core::HSTRING;

use crate::os::instance::{COPYDATA_ID, class_name, encode_copydata, filter_args, mutex_name};

const FIND_TRIES: u32 = 20;
const FIND_GAP: Duration = Duration::from_millis(100);
const SEND_TIMEOUT_MS: u32 = 5000;

pub struct MutexHandle(Option<HANDLE>);

impl Drop for MutexHandle {
    fn drop(&mut self) {
        if let Some(h) = self.0.take() {
            let _ = unsafe { CloseHandle(h) };
        }
    }
}

pub fn acquire(key: &str, args: &[String]) -> Option<MutexHandle> {
    let name = HSTRING::from(mutex_name(key));
    let created = unsafe { CreateMutexW(None, false, &name) };
    let last = unsafe { GetLastError() };
    match created {
        Ok(h) if last == ERROR_ALREADY_EXISTS => {
            let _ = unsafe { CloseHandle(h) };
            forward(key, args);
            None
        }
        Ok(h) => Some(MutexHandle(Some(h))),
        Err(e) => {
            eprintln!("orrery-win: instance mutex: {e}");
            Some(MutexHandle(None))
        }
    }
}

fn find(key: &str) -> Option<HWND> {
    let class = HSTRING::from(class_name(key));
    for _ in 0..FIND_TRIES {
        if let Ok(hwnd) = unsafe { FindWindowExW(Some(HWND_MESSAGE), None, &class, None) } {
            return Some(hwnd);
        }
        std::thread::sleep(FIND_GAP);
    }
    None
}

fn forward(key: &str, args: &[String]) {
    let Some(hwnd) = find(key) else {
        eprintln!("orrery-win: primary instance window not found");
        return;
    };
    let cwd = std::env::current_dir().map(|p| p.to_string_lossy().into_owned()).unwrap_or_default();
    let data = encode_copydata(&cwd, &filter_args(args));
    let cds = COPYDATASTRUCT { dwData: COPYDATA_ID, cbData: (data.len() * 2) as u32, lpData: data.as_ptr() as *mut _ };
    let _ = unsafe { AllowSetForegroundWindow(ASFW_ANY) };
    let sent = unsafe { SendMessageTimeoutW(hwnd, WM_COPYDATA, WPARAM(0), LPARAM(&cds as *const _ as isize), SMTO_ABORTIFHUNG | SMTO_BLOCK, SEND_TIMEOUT_MS, None) };
    if sent.0 == 0 {
        eprintln!("orrery-win: forward to primary instance failed");
    }
}
