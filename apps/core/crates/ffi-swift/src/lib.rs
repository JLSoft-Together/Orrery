mod dto;
mod effects;
mod error;
mod handle;
mod ui;
mod vm;

pub use dto::*;
pub use effects::{MacEffectsBridge, UiEffectsCallback};
pub use error::OrreryError;
pub use handle::{core_prepare, CoreHandle};
pub use ui::{HostUiCallback, MacUiBridge};
pub use vm::{VmHandleFfi, VmObserver};

uniffi::setup_scaffolding!("orrery_core");

#[uniffi::export]
pub fn log_line(level: String, tag: String, text: String) {
    host_core::facade::log_line(&level, &tag, &text);
}

#[uniffi::export]
pub fn mac_adopt_login_shell_path() {
    host_core::facade::mac_adopt_login_shell_path();
}
