mod cancel;
mod dto;
mod effects;
mod error;
mod handle;
pub mod hot;
mod i18n;
mod instance;
mod menu;
mod shell;
mod monitor;
mod motion;
mod term;
mod theme;
#[rustfmt::skip]
mod theme_dto;
mod tray;
mod ui;
mod vm;
#[macro_use]
mod vm_dto;
mod vm_tree_dto;

pub use cancel::CancelToken;
pub use dto::*;
pub use effects::{MacEffectsBridge, UiEffectsCallback};
pub use error::OrreryError;
pub use handle::{core_prepare, core_prepare_env, CoreHandle};
pub use hot::{orrery_term_clear_byte_cb, orrery_term_pause_read, orrery_term_resume_read, orrery_term_set_byte_cb, ByteCb};
pub use i18n::i18n_t;
pub use instance::{instance_acquire, CtlEventDto, InstanceAskCallback, InstanceEventCallback, InstanceFfi, InstanceKindDto, InstanceRequestDto, InstanceStartDto, PeerHelloDto};
pub use menu::menu_spec_json;
pub use shell::{appearance_bounds, appearance_hidden_notice_shown, appearance_mark_hidden_notice, channel_name, channel_version, launch_agent_disable, launch_agent_enable, launch_agent_state, set_appearance_bounds, BoundsDto};
pub use monitor::{MonitorObserver, MonitorTapFfi};
pub use motion::*;
pub use term::{BookmarkDto, BookmarkToggleDto, CmdEntryDto, FinishedCommandDto, MarksDto, MenuChoicesDto, MenuItemDto, TermEventDto, TermHubFfi, TermOpenDto, TermPaneFfi, TermSinkCallback};
pub use theme::{theme_resolve, theme_shape, theme_variant_key, theme_variants, ThemeVariantDto};
pub use theme_dto::{ShapeDto, TokensDto};
pub use tray::{tray_resolve, tray_row_label, tray_state, tray_tooltip, TrayStateDto, TrayStateSummaryDto, TrayWaitingRowDto};
pub use ui::{HostUiCallback, MacUiBridge};
pub use vm::{ObserveGuardFfi, VmHandleFfi, VmObserver, VmViewDto};
pub use vm_dto::*;
pub use vm_tree_dto::*;

uniffi::setup_scaffolding!("orrery_core");

#[uniffi::export]
pub fn log_line(level: String, tag: String, text: String) {
    host_core::facade::log_line(&level, &tag, &text);
}

#[uniffi::export]
pub fn mac_adopt_login_shell_path() {
    host_core::facade::mac_adopt_login_shell_path();
}
