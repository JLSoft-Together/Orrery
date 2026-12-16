#[cfg(all(feature = "e2e", orrery_release_channel))]
compile_error!("feature e2e is forbidden when ORRERY_CHANNEL is preview or stable");

mod cancel;
mod dto;
mod e2e;
#[cfg(feature = "e2e")]
mod e2e_ops;
mod effects;
mod error;
mod event_tap;
mod handle;
pub mod hot;
mod i18n;
mod instance;
mod kit_geom;
mod menu;
mod monitor;
mod shell;
mod syntax;
mod motion;
mod palette;
mod rail_shell;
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
mod ws_drag;
mod ws_geom;

pub use cancel::CancelToken;
pub use dto::*;
pub use e2e::{e2e_compiled, e2e_start, E2eAdapterCallback, E2eConfigDto, E2eInfoDto, E2eServerFfi};
pub use effects::{MacEffectsBridge, UiEffectsCallback};
pub use error::OrreryError;
pub use event_tap::{ChannelEventCallback, EventTap};
pub use handle::{core_prepare, core_prepare_env, CoreHandle};
pub use hot::{orrery_term_clear_byte_cb, orrery_term_pause_read, orrery_term_resume_read, orrery_term_set_byte_cb, ByteCb};
pub use i18n::i18n_t;
pub use instance::{instance_acquire, CtlEventDto, InstanceAskCallback, InstanceEventCallback, InstanceFfi, InstanceKindDto, InstanceRequestDto, InstanceStartDto, PeerHelloDto};
pub use kit_geom::{
    kit_chart_alt_rows, kit_chart_hit_index, kit_chart_layout, kit_gauge, kit_heatmap, kit_heatmap_size, kit_qr_matrix, kit_qr_quiet_size, kit_sparkline, kit_markdown_layout, AltRowDto,
    ChartGeomDto, ChartKindDto, ChartSpecDto, GaugeGeomDto, GaugeLevelDto, HeatCellDto, MdBlockDto, MdItemDto, MdSpanDto, PtDto, QrMatrixDto, QrRunDto, RectDto, SizeDto, TickDto, XLabelDto,
};
pub use menu::menu_spec_json;
pub use rail_shell::{accounts_chip_menus_json, share_mask_text};
pub use palette::{palette_cycle_scope, palette_fuzzy_filter, palette_match_files, palette_match_text, palette_parse_next_prefix, palette_scope_of_mode, palette_searchable, palette_session_bucket, FileHitDto, FileMatchDto, NextPrefixDto, SearchableDto};
pub use shell::{appearance_bounds, appearance_zoom, set_appearance_zoom, appearance_hidden_notice_shown, appearance_mark_hidden_notice, channel_name, channel_version, launch_agent_disable, launch_agent_enable, launch_agent_state, set_appearance_bounds, BoundsDto};
pub use monitor::{MonitorObserver, MonitorTapFfi};
pub use motion::*;
pub use term::{BookmarkDto, BookmarkToggleDto, CmdEntryDto, FinishedCommandDto, MarksDto, MenuChoicesDto, MenuItemDto, TermEventDto, TermHubFfi, TermOpenDto, TermPaneFfi, TermSinkCallback};
pub use syntax::{syntax_spans, syntax_supports, syntax_within_limit, SyntaxHighlighter, SyntaxSpanDto};
pub use theme::{theme_chrome, theme_pane, theme_resolve, theme_shape, theme_variant_key, theme_variants, ThemeVariantDto};
pub use theme_dto::{ChromeDto, PaneDto, ShapeDto, TokensDto};
pub use tray::{tray_resolve, tray_row_label, tray_state, tray_tooltip, TrayStateDto, TrayStateSummaryDto, TrayWaitingRowDto};
pub use ui::{HostUiCallback, MacUiBridge};
pub use vm::{ObserveGuardFfi, VmHandleFfi, VmObserver, VmViewDto};
pub use vm_dto::*;
pub use vm_tree_dto::*;
pub use ws_drag::*;
pub use ws_geom::*;

uniffi::setup_scaffolding!("orrery_core");

#[uniffi::export]
pub fn log_line(level: String, tag: String, text: String) {
    host_core::facade::log_line(&level, &tag, &text);
}

#[uniffi::export]
pub fn mac_adopt_login_shell_path() {
    host_core::facade::mac_adopt_login_shell_path();
}
