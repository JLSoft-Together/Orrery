mod attention;
mod badge;
pub mod dwm;
mod instance;
mod links;
mod login;
mod theme;
mod toast;
#[cfg(windows)]
mod win;

use std::sync::Arc;

pub use attention::{Flash, TRAY_MAX, TrayItem, flash_flags, overlay_count, tray_label};
pub use badge::badge_rgba;
pub use instance::class_name;
pub use links::{PROTOCOL, PROTOCOL_KEY, RegValue, event_for_args, parse_session_url, protocol_values, session_url};
pub use login::{RUN_KEY, is_enabled, run_command, run_value_name};
pub use theme::colorref;
pub use toast::{ACTIONS_MAX, tag_of, toast_group, toast_tag, toast_xml};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum OsEvent {
    ShowMain,
    OpenSession { machine: String, id: String },
    Quit,
    QuitRequest,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TrayLabels {
    pub open: String,
    pub quit: String,
}

impl Default for TrayLabels {
    fn default() -> Self {
        TrayLabels { open: "Open Orrery".into(), quit: "Quit".into() }
    }
}

pub trait OsShell {
    fn set_theme(&self, dark: bool, caption: gpui::Hsla, text: gpui::Hsla);
    fn set_waiting(&self, count: usize, tooltip: &str);
    fn set_menu(&self, _labels: &TrayLabels) {}
    fn set_badge(&self, _count: usize) {}
    fn flash(&self, _kind: Flash) {}
    fn set_sessions(&self, _items: &[TrayItem]) {}
    fn events(&self) -> async_channel::Receiver<OsEvent>;
}

pub struct NoopShell {
    rx: async_channel::Receiver<OsEvent>,
    _tx: async_channel::Sender<OsEvent>,
}

impl Default for NoopShell {
    fn default() -> Self {
        let (tx, rx) = async_channel::unbounded();
        NoopShell { rx, _tx: tx }
    }
}

impl OsShell for NoopShell {
    fn set_theme(&self, _dark: bool, _caption: gpui::Hsla, _text: gpui::Hsla) {}
    fn set_waiting(&self, _count: usize, _tooltip: &str) {}
    fn events(&self) -> async_channel::Receiver<OsEvent> {
        self.rx.clone()
    }
}

#[cfg(windows)]
pub fn attach(window: &gpui::Window, key: &str) -> Box<dyn OsShell> {
    match win::shell::WinShell::attach(window, key) {
        Some(shell) => Box::new(shell),
        None => Box::new(NoopShell::default()),
    }
}

#[cfg(not(windows))]
pub fn attach(_window: &gpui::Window, _key: &str) -> Box<dyn OsShell> {
    Box::new(NoopShell::default())
}

#[cfg(windows)]
pub fn ask(title: &str, text: &str, ok_label: &str, cancel_label: &str) -> bool {
    win::dialog::ask(title, text, ok_label, cancel_label)
}

#[cfg(not(windows))]
pub fn ask(title: &str, text: &str, _ok_label: &str, _cancel_label: &str) -> bool {
    eprintln!("orrery-win: {title}: {text}");
    false
}

#[cfg(windows)]
pub fn inform(title: &str, text: &str) {
    win::dialog::inform(title, text);
}

#[cfg(not(windows))]
pub fn inform(title: &str, text: &str) {
    eprintln!("orrery-win: {title}: {text}");
}

#[cfg(windows)]
pub fn set_app_id(aumid: &str) {
    win::appid::set(aumid);
}

#[cfg(not(windows))]
pub fn set_app_id(_aumid: &str) {}

pub fn register_protocol() {
    let on = links::should_register(!cfg!(debug_assertions), std::env::var("ORRERY_WIN_PROTOCOL").ok().as_deref());
    #[cfg(windows)]
    if on {
        win::protocol::register();
    }
    #[cfg(not(windows))]
    let _ = on;
}

#[cfg(windows)]
pub fn notifier(aumid: &str) -> Arc<dyn crate::vm::notify::Notifier> {
    Arc::new(win::toast::ToastNotifier::new(aumid))
}

#[cfg(not(windows))]
pub fn notifier(_aumid: &str) -> Arc<dyn crate::vm::notify::Notifier> {
    Arc::new(crate::vm::notify::LogNotifier)
}

#[cfg(windows)]
pub fn login_item(set: Option<bool>) -> Option<bool> {
    win::login::apply(set, run_value_name(!cfg!(debug_assertions)))
}

#[cfg(not(windows))]
pub fn login_item(_set: Option<bool>) -> Option<bool> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn noop_shell_never_yields() {
        let shell = NoopShell::default();
        shell.set_waiting(3, "x");
        shell.set_theme(true, gpui::black(), gpui::white());
        assert!(shell.events().try_recv().is_err());
        assert!(!shell.events().is_closed());
    }
}
