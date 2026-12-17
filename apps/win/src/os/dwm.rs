pub const WIN11_BUILD: u32 = 22000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DwmPlan {
    pub dark: bool,
    pub colors: Option<(u32, u32)>,
}

pub fn plan(build: u32, dark: bool, caption: u32, text: u32) -> DwmPlan {
    DwmPlan { dark, colors: (build >= WIN11_BUILD).then_some((caption, text)) }
}

#[cfg(windows)]
mod imp {
    use std::sync::OnceLock;

    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    use windows::Wdk::System::SystemServices::RtlGetVersion;
    use windows::Win32::Foundation::{COLORREF, HWND};
    use windows::Win32::Graphics::Dwm::{DWMWA_CAPTION_COLOR, DWMWA_TEXT_COLOR, DWMWA_USE_IMMERSIVE_DARK_MODE, DWMWINDOWATTRIBUTE, DwmSetWindowAttribute};
    use windows::Win32::System::SystemInformation::OSVERSIONINFOW;
    use windows::core::BOOL;

    fn build_number() -> u32 {
        static BUILD: OnceLock<u32> = OnceLock::new();
        *BUILD.get_or_init(|| {
            let mut info = OSVERSIONINFOW { dwOSVersionInfoSize: size_of::<OSVERSIONINFOW>() as u32, ..Default::default() };
            let status = unsafe { RtlGetVersion(&mut info) };
            if status.is_ok() { info.dwBuildNumber } else { 0 }
        })
    }

    pub fn win11() -> bool {
        build_number() >= super::WIN11_BUILD
    }

    fn set<T>(hwnd: HWND, attr: DWMWINDOWATTRIBUTE, value: &T) {
        let res = unsafe { DwmSetWindowAttribute(hwnd, attr, (value as *const T).cast(), size_of::<T>() as u32) };
        if let Err(e) = res {
            eprintln!("orrery-win: dwm attribute {}: {e}", attr.0);
        }
    }

    pub fn apply(hwnd: HWND, dark: bool, caption: u32, text: u32) {
        let plan = super::plan(build_number(), dark, caption, text);
        set(hwnd, DWMWA_USE_IMMERSIVE_DARK_MODE, &BOOL::from(plan.dark));
        if let Some((caption, text)) = plan.colors {
            set(hwnd, DWMWA_CAPTION_COLOR, &COLORREF(caption));
            set(hwnd, DWMWA_TEXT_COLOR, &COLORREF(text));
        }
    }

    pub fn hwnd_of(window: &gpui::Window) -> Option<HWND> {
        match HasWindowHandle::window_handle(window).ok()?.as_raw() {
            RawWindowHandle::Win32(h) => Some(HWND(h.hwnd.get() as *mut core::ffi::c_void)),
            _ => None,
        }
    }
}

#[cfg(windows)]
pub use imp::{apply, hwnd_of, win11};

#[cfg(not(windows))]
pub fn win11() -> bool {
    false
}

#[cfg(windows)]
pub fn apply_to_window(window: &gpui::Window, dark: bool, caption: u32, text: u32) {
    if let Some(hwnd) = hwnd_of(window) {
        apply(hwnd, dark, caption, text);
    }
}

#[cfg(not(windows))]
pub fn apply_to_window(_window: &gpui::Window, _dark: bool, _caption: u32, _text: u32) {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn windows_10_gets_only_the_dark_flag() {
        assert_eq!(plan(19045, true, 1, 2), DwmPlan { dark: true, colors: None });
        assert_eq!(plan(0, false, 1, 2).colors, None);
    }

    #[test]
    fn windows_11_gets_caption_and_text_colours() {
        assert_eq!(plan(WIN11_BUILD, false, 0x00ff_ffff, 0), DwmPlan { dark: false, colors: Some((0x00ff_ffff, 0)) });
        assert_eq!(plan(26100, true, 7, 8).colors, Some((7, 8)));
        assert_eq!(plan(WIN11_BUILD - 1, true, 7, 8).colors, None);
    }
}
