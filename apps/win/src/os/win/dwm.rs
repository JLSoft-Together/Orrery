use std::sync::OnceLock;

use windows::Wdk::System::SystemServices::RtlGetVersion;
use windows::Win32::Foundation::{COLORREF, HWND};
use windows::Win32::Graphics::Dwm::{DWMWA_CAPTION_COLOR, DWMWA_TEXT_COLOR, DWMWA_USE_IMMERSIVE_DARK_MODE, DWMWINDOWATTRIBUTE, DwmSetWindowAttribute};
use windows::Win32::System::SystemInformation::OSVERSIONINFOW;
use windows::core::BOOL;

const WIN11_BUILD: u32 = 22000;

fn build_number() -> u32 {
    static BUILD: OnceLock<u32> = OnceLock::new();
    *BUILD.get_or_init(|| {
        let mut info = OSVERSIONINFOW { dwOSVersionInfoSize: size_of::<OSVERSIONINFOW>() as u32, ..Default::default() };
        let status = unsafe { RtlGetVersion(&mut info) };
        if status.is_ok() { info.dwBuildNumber } else { 0 }
    })
}

fn set<T>(hwnd: HWND, attr: DWMWINDOWATTRIBUTE, value: &T) {
    let res = unsafe { DwmSetWindowAttribute(hwnd, attr, (value as *const T).cast(), size_of::<T>() as u32) };
    if let Err(e) = res {
        eprintln!("orrery-win: dwm attribute {}: {e}", attr.0);
    }
}

pub fn apply(hwnd: HWND, dark: bool, caption: u32, text: u32) {
    set(hwnd, DWMWA_USE_IMMERSIVE_DARK_MODE, &BOOL::from(dark));
    if build_number() >= WIN11_BUILD {
        set(hwnd, DWMWA_CAPTION_COLOR, &COLORREF(caption));
        set(hwnd, DWMWA_TEXT_COLOR, &COLORREF(text));
    }
}
