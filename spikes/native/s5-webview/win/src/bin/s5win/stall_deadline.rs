use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::Win32::System::Power::{ES_CONTINUOUS, ES_DISPLAY_REQUIRED, ES_SYSTEM_REQUIRED, SetThreadExecutionState};
use windows::Win32::UI::WindowsAndMessaging::{SMTO_ABORTIFHUNG, SendMessageTimeoutW, WM_NULL};

pub static PROGRESS: AtomicU64 = AtomicU64::new(0);
pub static STAGE: std::sync::Mutex<String> = std::sync::Mutex::new(String::new());

pub fn stage(s: &str) {
    if let Ok(mut g) = STAGE.lock() {
        *g = s.to_string();
    }
}

pub fn touch() {
    PROGRESS.fetch_add(1, Ordering::Relaxed);
}

pub fn keep_awake() {
    unsafe {
        SetThreadExecutionState(ES_CONTINUOUS | ES_DISPLAY_REQUIRED | ES_SYSTEM_REQUIRED);
    }
}

pub fn ui_responsive(h: isize) -> bool {
    let mut out = 0usize;
    unsafe {
        SendMessageTimeoutW(HWND(h as *mut _), WM_NULL, WPARAM(0), LPARAM(0), SMTO_ABORTIFHUNG, 2000, Some(&mut out)).0 != 0
    }
}

pub fn spawn(hwnd: isize, stall_s: u64) {
    std::thread::spawn(move || {
        let t0 = Instant::now();
        let mut last = (0u64, Instant::now());
        loop {
            std::thread::sleep(Duration::from_secs(10));
            let p = PROGRESS.load(Ordering::Relaxed);
            if p != last.0 {
                last = (p, Instant::now());
                continue;
            }
            let idle = last.1.elapsed().as_secs();
            let fg = crate::win32::foreground();
            let st = STAGE.lock().map(|g| g.clone()).unwrap_or_default();
            eprintln!("[stall] t={}s khong co tien trinh {idle}s, giai doan [{st}], UI thread tra loi WM_NULL: {}, foreground {fg}", t0.elapsed().as_secs(), ui_responsive(hwnd));
            if idle >= stall_s {
                eprintln!("[stall] qua deadline {stall_s}s, thoat code 3");
                std::process::exit(3);
            }
        }
    });
}
