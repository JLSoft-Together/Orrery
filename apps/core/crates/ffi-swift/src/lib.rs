#[cfg(all(feature = "e2e", orrery_release_channel))]
compile_error!("feature e2e is forbidden when ORRERY_CHANNEL is preview or stable");

mod appearance_ffi;
mod cancel;
mod devices_ffi;
mod dto;
mod editor_ffi;
mod e2e;
#[cfg(feature = "e2e")]
mod e2e_ops;
#[cfg(feature = "e2e")]
mod e2e_telegram;
mod effects;
mod error;
mod event_tap;
mod files_ffi;
mod first_run_ffi;
mod handle;
mod head_actions_ffi;
pub mod hot;
mod git_diff;
mod git_diff_notes;
mod git_diff_split;
mod git_log_ffi;
mod history_ffi;
mod http_ffi;
mod run_tools_ffi;
mod usage_ffi;
mod i18n;
mod instance;
mod mcp_ffi;
mod kit_geom;
mod menu;
mod monitor;
mod monitor_attention;
mod shell;
mod shortcuts_ffi;
mod syntax;
mod motion;
mod notify_group_ffi;
mod notify_level_ffi;
mod palette;
mod push_ffi;
mod rail_shell;
mod term;
mod term_links;
mod term_problems;
mod theme;
#[rustfmt::skip]
mod theme_dto;
mod tray;
mod update_ffi;
mod ui;
mod vm;
#[macro_use]
mod vm_dto;
mod vm_tree_dto;
mod ws_drag;
mod ws_fold;
mod ws_geom;
mod ws_requests;
mod ws_wake;

pub use appearance_ffi::{
    theme_custom_commit_recent, theme_custom_edit, theme_custom_info, theme_custom_seed, theme_palette_seeds, theme_random_drop, theme_random_hold, theme_random_info, theme_random_launch,
    theme_random_pick, theme_random_reshuffle, CustomPatchDto, CustomThemeDto, PaletteSeedDto, RandomPaletteDto, RandomPinDto,
};
pub use cancel::CancelToken;
pub use shortcuts_ffi::{
    shortcut_chord_from_mac, shortcut_format, shortcut_groups, shortcut_match, shortcut_overrides_normalized, shortcut_rebindable_rows, shortcut_reset, shortcut_set, shortcut_validate, wrap_index,
    ShortcutGroupDto, ShortcutMatchDto, ShortcutRowDto, ShortcutSetDto,
};
pub use update_ffi::{
    update_changelog, update_compare_semver, update_is_fresh_install, update_seen_key, update_should_show_whats_new, ChangeItemDto, ReleaseDto, TipKeysDto, TipsFfi,
};
pub use dto::*;
pub use editor_ffi::{editor_disk_change, editor_edit_block, DiskChangeDto, EditBlockDto, EditorSessionFfi, EditorStateDto, EditorViewDto};
pub use e2e::{e2e_compiled, e2e_start, E2eAdapterCallback, E2eConfigDto, E2eInfoDto, E2eServerFfi};
pub use effects::{MacEffectsBridge, UiEffectsCallback};
pub use files_ffi::{editor_draft_diff, editor_secret_path, explorer_entry_key, explorer_entry_menu, DraftDiffDto, DraftDiffRowDto, DraftRowKindDto, ExplorerEntryItemDto, ExplorerEntryKeyDto};
pub use error::OrreryError;
pub use event_tap::{ChannelEventCallback, EventTap};
pub use mcp_ffi::mcp_pane_missing;
pub use head_actions_ffi::{head_actions_plan, HeadActionCtxDto, HeadActionKeyDto, HeadActionsDto};
pub use handle::{core_prepare, core_prepare_env, CoreHandle, KeychainDto, QuitAnswerCallback};
pub use hot::{orrery_term_clear_byte_cb, orrery_term_pause_read, orrery_term_resume_read, orrery_term_set_byte_cb, ByteCb};
pub use git_diff::{git_diff_block_patch, git_diff_inline, DiffBlockDto, DiffBlockKindDto, DiffInlineDto, DiffItemDto, DiffItemKindDto, DiffMarkDto};
pub use git_diff_notes::{git_diff_notes_limits, git_diff_notes_prompt, DiffNoteDto, NotesLimitsDto, NotesPromptDto};
pub use git_diff_split::{
    git_diff_connector_path, git_diff_map_row, git_diff_mid_row, git_diff_scroll_top_for, git_diff_split, git_diff_visible_frags, DiffSplitDto, SplitFragDto, SplitRowDto, SplitRowKindDto,
};
pub use git_log_ffi::{git_log_contains, git_log_diff, git_log_run, GitLogFfi};
pub use i18n::i18n_t;
pub use http_ffi::{http_build, http_env_list, http_env_valid, http_header_secret, http_is_file, http_items, http_pretty, http_status_tone, HttpBuiltDto, HttpItemDto, HttpPairDto};
pub use run_tools_ffi::{libs_report, libs_scan};
pub use first_run_ffi::{first_backup, legacy_imported, legacy_values, port_frees, FirstBackupDto, LegacyImportDto, LegacyValuesDto};
pub use instance::{instance_acquire, CtlEventDto, InstanceAskCallback, InstanceEventCallback, InstanceFfi, InstanceKindDto, InstanceRequestDto, InstanceStartDto, PeerHelloDto};
pub use kit_geom::{
    kit_chart_alt_rows, kit_chart_hit_index, kit_chart_layout, kit_gauge, kit_heatmap, kit_heatmap_size, kit_qr_matrix, kit_qr_quiet_size, kit_sparkline, kit_markdown_layout, AltRowDto,
    ChartGeomDto, ChartKindDto, ChartSpecDto, GaugeGeomDto, GaugeLevelDto, HeatCellDto, MdBlockDto, MdItemDto, MdSpanDto, PtDto, QrMatrixDto, QrRunDto, RectDto, SizeDto, TickDto, XLabelDto,
};
pub use menu::menu_spec_json;
pub use monitor_attention::{monitor_cache_state, monitor_format_usd, monitor_lanes_json, CacheStateDto};
pub use rail_shell::{accounts_chip_menus_json, share_mask_text};
pub use palette::{palette_cycle_scope, palette_fuzzy_filter, palette_match_files, palette_match_text, palette_parse_next_prefix, palette_scope_of_mode, palette_searchable, palette_session_bucket, FileHitDto, FileMatchDto, NextPrefixDto, SearchableDto};
pub use shell::{appearance_bounds, appearance_zoom, set_appearance_zoom, appearance_hidden_notice_shown, appearance_mark_hidden_notice, channel_name, channel_version, launch_agent_disable, launch_agent_enable, launch_agent_state, set_appearance_bounds, BoundsDto};
pub use monitor::{MonitorObserver, MonitorTapFfi};
pub use motion::*;
pub use notify_group_ffi::{notify_group_join, notify_group_window_ms, NotifyGroupDto, NotifyGroupMemberDto, NotifyGroupStateDto};
pub use notify_level_ffi::{app_flags_save, notify_level_allows, notify_level_for, notify_level_set, notify_levels_load, notify_levels_save, shell_notice_title};
pub use term::{BookmarkDto, BookmarkToggleDto, CmdEntryDto, FinishedCommandDto, MarksDto, MenuChoicesDto, MenuItemDto, TermEventDto, TermHubFfi, TermOpenDto, TermPaneFfi, TermSinkCallback};
pub use syntax::{syntax_spans, syntax_supports, syntax_within_limit, SyntaxHighlighter, SyntaxSpanDto};
pub use history_ffi::{history_filter_sessions, history_heat_grid, history_heat_level, history_resume_state, history_tool_stats, history_unused_items, recap_build, recap_csv_text};
pub use devices_ffi::{devices_browser_list, devices_frame_fit, devices_step_zoom, devices_zoom_max, devices_zoom_min, BrowserDeviceDto, FrameFitDto};
pub use usage_ffi::{usage_cache_hit_rate, usage_change, usage_limits_stale, usage_select_day, usage_toggle_series};
pub use term_links::{term_find_links, term_join_wrapped_links, term_relocate_row, term_row_hash, TermLinkDto, TermLinkKindDto};
pub use theme::{theme_chrome, theme_pane, theme_resolve, theme_shape, theme_variant_key, theme_variants, ThemeVariantDto};
pub use theme_dto::{ChromeDto, PaneDto, ShapeDto, TokensDto};
pub use tray::{tray_resolve, tray_row_label, tray_state, tray_tooltip, TrayStateDto, TrayStateSummaryDto, TrayWaitingRowDto};
pub use ui::{HostUiCallback, MacUiBridge};
pub use vm::{ObserveGuardFfi, VmHandleFfi, VmObserver, VmViewDto};
pub use vm_dto::*;
pub use vm_tree_dto::*;
pub use ws_drag::*;
pub use ws_fold::*;
pub use ws_geom::*;
pub use ws_requests::{ws_take_requests, PaneKindDto, PaneOpenDto, PaneRequestDto, PaneRequestsDto};
pub use ws_wake::{ws_save_panes, ws_wake};

uniffi::setup_scaffolding!("orrery_core");

#[uniffi::export]
pub fn log_line(level: String, tag: String, text: String) {
    host_core::facade::log_line(&level, &tag, &text);
}

#[uniffi::export]
pub fn mac_adopt_login_shell_path() {
    host_core::facade::mac_adopt_login_shell_path();
}
