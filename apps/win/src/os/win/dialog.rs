use std::cell::RefCell;

use windows::Win32::Foundation::{LPARAM, LRESULT, WPARAM};
use windows::Win32::System::Threading::GetCurrentThreadId;
use windows::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, HCBT_ACTIVATE, HHOOK, IDCANCEL, IDOK, MB_DEFBUTTON2, MB_ICONINFORMATION, MB_ICONQUESTION, MB_OK, MB_OKCANCEL, MB_SETFOREGROUND, MessageBoxW, SetDlgItemTextW,
    SetWindowsHookExW, UnhookWindowsHookEx, WH_CBT,
};
use windows::core::HSTRING;

thread_local! {
    static LABELS: RefCell<Option<(HSTRING, HSTRING)>> = const { RefCell::new(None) };
}

unsafe extern "system" fn relabel(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if code == HCBT_ACTIVATE as i32 {
        let dialog = windows::Win32::Foundation::HWND(wparam.0 as *mut _);
        LABELS.with(|l| {
            if let Some((ok, cancel)) = l.borrow().as_ref() {
                unsafe {
                    let _ = SetDlgItemTextW(dialog, IDOK.0, ok);
                    let _ = SetDlgItemTextW(dialog, IDCANCEL.0, cancel);
                }
            }
        });
    }
    unsafe { CallNextHookEx(None, code, wparam, lparam) }
}

pub fn ask(title: &str, text: &str, ok_label: &str, cancel_label: &str) -> bool {
    LABELS.with(|l| *l.borrow_mut() = Some((HSTRING::from(ok_label), HSTRING::from(cancel_label))));
    let hook: Option<HHOOK> = unsafe { SetWindowsHookExW(WH_CBT, Some(relabel), None, GetCurrentThreadId()).ok() };
    let answer = unsafe { MessageBoxW(None, &HSTRING::from(text), &HSTRING::from(title), MB_OKCANCEL | MB_DEFBUTTON2 | MB_ICONQUESTION | MB_SETFOREGROUND) };
    if let Some(h) = hook {
        unsafe {
            let _ = UnhookWindowsHookEx(h);
        }
    }
    LABELS.with(|l| *l.borrow_mut() = None);
    answer == IDOK
}

pub fn inform(title: &str, text: &str) {
    unsafe {
        MessageBoxW(None, &HSTRING::from(text), &HSTRING::from(title), MB_OK | MB_ICONINFORMATION | MB_SETFOREGROUND);
    }
}
