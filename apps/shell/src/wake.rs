use tauri::{AppHandle, Manager, WebviewWindow};

use crate::state::MAIN;

#[cfg(target_os = "macos")]
mod platform {
    use objc2::rc::Retained;
    use objc2::runtime::{NSObjectProtocol, ProtocolObject};
    use objc2::sel;
    use objc2_foundation::{NSActivityOptions, NSProcessInfo, NSString};
    use objc2_web_kit::{WKInactiveSchedulingPolicy, WKWebView};
    use tauri::webview::PlatformWebview;

    pub struct Activity(Retained<ProtocolObject<dyn NSObjectProtocol>>);

    impl Activity {
        pub fn begin() -> Activity {
            let reason = NSString::from_str("Orrery answers a Telegram or phone request");
            Activity(NSProcessInfo::processInfo().beginActivityWithOptions_reason(NSActivityOptions::UserInitiatedAllowingIdleSystemSleep, &reason))
        }
    }

    impl Drop for Activity {
        fn drop(&mut self) {
            unsafe { NSProcessInfo::processInfo().endActivity(&self.0) };
        }
    }

    pub fn keep_running(p: &PlatformWebview) {
        let view = unsafe { &*(p.inner() as *const WKWebView) };
        let prefs = unsafe { view.configuration().preferences() };
        if prefs.respondsToSelector(sel!(setInactiveSchedulingPolicy:)) {
            unsafe { prefs.setInactiveSchedulingPolicy(WKInactiveSchedulingPolicy::None) };
        }
    }
}

#[cfg(not(target_os = "macos"))]
mod platform {
    use tauri::webview::PlatformWebview;

    pub struct Activity;

    impl Activity {
        pub fn begin() -> Activity {
            Activity
        }
    }

    pub fn keep_running(_p: &PlatformWebview) {}
}

pub use platform::Activity;

pub fn keep_running(win: &WebviewWindow) {
    let _ = win.with_webview(|p| platform::keep_running(&p));
}

pub fn keep_main_running(app: &AppHandle) {
    if let Some(win) = app.get_webview_window(MAIN) {
        keep_running(&win);
    }
}
