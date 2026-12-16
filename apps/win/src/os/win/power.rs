use windows::Win32::Foundation::{HANDLE, HWND};
use windows::Win32::System::Power::{HPOWERNOTIFY, RegisterSuspendResumeNotification, UnregisterSuspendResumeNotification};
use windows::Win32::UI::WindowsAndMessaging::DEVICE_NOTIFY_WINDOW_HANDLE;

pub struct Registration(HPOWERNOTIFY);

pub fn register(hwnd: HWND) -> Option<Registration> {
    match unsafe { RegisterSuspendResumeNotification(HANDLE(hwnd.0), DEVICE_NOTIFY_WINDOW_HANDLE) } {
        Ok(h) => Some(Registration(h)),
        Err(e) => {
            eprintln!("orrery-win: power notification: {e}");
            None
        }
    }
}

impl Drop for Registration {
    fn drop(&mut self) {
        let _ = unsafe { UnregisterSuspendResumeNotification(self.0) };
    }
}
