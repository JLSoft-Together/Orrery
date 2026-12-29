pub mod agent_link;
mod attention;
pub mod autostart;
mod badge;
pub mod browsers;
pub mod deeplink;
pub mod dwm;
mod instance;
mod links;
pub mod power;
mod theme;
pub mod reply;
mod toast;
#[cfg(feature = "host")]
pub mod tray;
pub mod tray_icons;
pub mod tray_menu;
#[cfg(windows)]
mod win;

use std::sync::Arc;

pub use attention::{Flash, badge_label, flash_flags, overlay_count, should_flash};
pub use badge::badge_rgba;
pub use instance::class_name;
pub use links::{PROTOCOL, PROTOCOL_KEY, RegValue, adopt_url, event_for_args, parse_adopt_url, parse_session_url, protocol_values, session_url};
pub use autostart::{RUN_KEY, is_enabled, run_command, run_value_name};
pub use theme::colorref;
pub use toast::{ACTIONS_MAX, REPLY_INPUT_ID, ReplyUi, payload_text, tag_of, toast_group, toast_tag, toast_xml, toast_xml_with};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum OsEvent {
    ShowMain,
    OpenSession { machine: String, id: String },
    Adopt { machine: String, id: String },
    Quit,
    QuitRequest,
    OpenCompact,
    OpenLogs,
    SetLogin(bool),
}

pub trait OsShell {
    fn set_theme(&self, dark: bool, caption: gpui::Hsla, text: gpui::Hsla);
    fn set_tray(&self, _view: &tray_menu::TrayView) {}
    fn set_badge(&self, _count: usize) {}
    fn flash(&self, _kind: Flash) {}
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
    #[cfg(feature = "host")]
    let display = host_core::channel::Channel::current().display_name();
    #[cfg(not(feature = "host"))]
    let display = "Orrery";
    win::appid::set(aumid, display);
}

#[cfg(not(windows))]
pub fn set_app_id(_aumid: &str) {}

pub fn register_protocol() {
    let on = links::should_register(!cfg!(debug_assertions), std::env::var("ORRERY_WIN_PROTOCOL").ok().as_deref());
    #[cfg(windows)]
    {
        if on {
            win::protocol::register();
        }
        win::protocol::register_agent(agent_link::current_build(), std::env::var("ORRERY_WIN_PROTOCOL").ok().as_deref());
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
    win::autostart::apply(set, run_value_name(!cfg!(debug_assertions)))
}

#[cfg(not(windows))]
pub fn login_item(_set: Option<bool>) -> Option<bool> {
    None
}

#[cfg(windows)]
pub fn heal_autostart() {
    let release = !cfg!(debug_assertions);
    if autostart::heal_enabled(release, crate::boot::single::no_single()) && win::autostart::heal(run_value_name(release)) {
        crate::boot::log::line("autostart: rewrote own Run value to this exe");
    }
}

#[cfg(not(windows))]
pub fn heal_autostart() {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn noop_shell_never_yields() {
        let shell = NoopShell::default();
        shell.set_theme(true, gpui::black(), gpui::white());
        assert!(shell.events().try_recv().is_err());
        assert!(!shell.events().is_closed());
    }
}
