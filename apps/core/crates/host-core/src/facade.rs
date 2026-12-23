use std::sync::Arc;

pub use crate::config::{BootOptions, ShellConfig};
pub use crate::core::{BootError, HostConfig, HostCore, ShellKind};
pub use crate::effects::{NativeDialog, NullEffects, UiEffects};
pub use crate::frames::{Frame, FrameSink, VmHandle, VmView};
pub use crate::monitor::{
    inbox_group_of, Aggregate, Changes, DayRow, EntityParts, GroupRow, HistoryParts, HeaderSlice, HostZone, InboxAnswerOption, InboxAnswerPlan, InboxContext, InboxGroup, InboxItem, InboxNote,
    InboxReason, LimitKey, LimitLevel, LimitRisk, NoteLevel, ObserveGuard, OriginFilter, PeerDir, PeerKind, PreviousWindow, ProjectRow, RailCheckoutHead, RailContext,
    RailDelta, RailFrame, RailGroup, RailGroupProject, RailHead, RailItem, RailPeer, RailRow, RailState, Rev, RowKind, RunBadge, SeriesKey, SeriesValues, SliceMask,
    UsageMetric, UsageQuery, UsageRange, UsageView, VmSnapshot, WorstLimit,
};
pub use crate::workspace::service::pane_life::McpFacts;
pub use crate::workspace::service::requests::{OpenRequest, PaneKind, PaneRequest, PaneRequests};
pub use crate::ui::{
    Attention, Capture, Confirm, DialogKind, HostUi, Notice, NoticeReply, NoticeReplyEvent, Pick, SaveAs, Target, ToastAction, UserDir,
};
pub use crate::term_hub::{
    LifeTap, BoardPane, Bookmark, BookmarkKind, CmdEntry, FinishedCommand, KeysError, MarksDelta, MenuChoices, PaneIdent, ScreenAsk, TermEvent, TermHub, TermMenuItem, TermMenuKind, TermOpen, TermPane, TermSink, Toggle,
};
pub use term_core::anchor::{relocate_row, row_hash};
pub use crate::instance::{CtlEvent, CtlSink, Instance, InstanceOptions, InstanceStart, QuitAsk};
pub use crate::web::WebBoot;
pub use core_instance::HelloReply;
pub use core_serve::TapGuard as MonitorGuard;

pub fn config_from(version: &str, args: &[String], get: &dyn Fn(&str) -> Option<String>) -> Result<HostConfig, String> {
    let shell = ShellConfig::from_lookup(args, get)?;
    Ok(HostConfig { version: version.to_owned(), serve: shell.serve, data_dir: shell.data_dir, core_bin: shell.core_bin, port: shell.port, app_key: shell.key })
}

pub fn use_layout_kit(cfg: &HostConfig) {
    let exe = std::env::current_exe().ok().and_then(|p| p.parent().map(std::path::Path::to_path_buf));
    crate::resources::apply_layout_env(&cfg.data_dir, exe.as_deref(), &crate::config::repo_root());
}

pub fn prepare(cfg: HostConfig) -> Result<Arc<HostCore>, BootError> {
    let core = HostCore::prepare(cfg)?;
    match core_prefs::Prefs::open(&core.data_dir) {
        Ok(prefs) => {
            let prefs = Arc::new(prefs);
            core.use_prefs(prefs.clone());
            core.at_stop(move || {
                if let Err(e) = prefs.flush() {
                    eprintln!("[host] prefs flush: {e}");
                }
            });
        }
        Err(e) => eprintln!("[host] prefs open: {e}"),
    }
    Ok(core)
}

pub use crate::keychain::KeychainScope;

pub fn prepare_secured(cfg: HostConfig, scope: KeychainScope, service: Option<&str>) -> Result<Arc<HostCore>, BootError> {
    crate::keychain::claim(scope, service);
    let core = prepare(cfg)?;
    crate::keychain::install_os(&core, scope);
    Ok(core)
}

pub fn attach(core: &Arc<HostCore>, ui: Arc<dyn HostUi>, fx: Arc<dyn UiEffects>) {
    core.attach(ui, ShellKind::Native(fx));
}

pub fn install_preview_ipc(core: &Arc<HostCore>) {
    crate::preview::ipc::install(core);
}

pub fn boot(core: &Arc<HostCore>) -> Result<(), BootError> {
    boot_with(core, BootOptions::default())
}

pub fn boot_with(core: &Arc<HostCore>, opts: BootOptions) -> Result<(), BootError> {
    if core.stopped.load(std::sync::atomic::Ordering::SeqCst) {
        return Err(BootError::Start("stopped".into()));
    }
    if opts.desk && core.desk().is_none() {
        let desk = crate::desk_wire::boot(&crate::desk_wire::env_for(&core.data_dir, &core.version));
        let weak = Arc::downgrade(core);
        let host: crate::desk_wire::HostCall = Arc::new(move |caller, method, params| match weak.upgrade() {
            Some(core) => crate::hosts::call(&core, caller, method, params).unwrap_or_else(|| Err(format!("no host for {method}"))),
            None => Err("stopped".into()),
        });
        crate::desk_wire::wire(core, desk, host, crate::native_start::remote_hook(core));
        let weak = Arc::downgrade(core);
        core.before_stop(move || {
            if let Some(core) = weak.upgrade() {
                core.clean_desk();
            }
        });
    }
    if opts.mcp {
        core.start_mcp();
    }
    match core.start_serve(None) {
        Ok(fresh) => {
            let vm = core.vm();
            if !vm.bound() {
                vm.bind(core.monitor());
                let weak = Arc::downgrade(core);
                core.before_stop(move || {
                    if let Some(core) = weak.upgrade() {
                        let vm = core.vm();
                        vm.stop();
                        vm.bind(None);
                    }
                });
            }
            crate::services::Services::start(core);
            if opts.desk && fresh {
                crate::native_start::start(core);
            }
            Ok(())
        }
        Err(crate::serve::ServeError::PortInUse) => Err(BootError::PortInUse),
        Err(e) => Err(BootError::Start(format!("{e:?}"))),
    }
}

pub fn monitor_attach(core: &HostCore, sink: impl Fn(Arc<str>) + Send + Sync + 'static) -> Option<(String, MonitorGuard)> {
    core.monitor().map(|m| m.attach(sink))
}

pub fn monitor_send(core: &HostCore, msg: &str, reply: impl Fn(Arc<str>) + Send + Sync + 'static) -> Result<Option<String>, String> {
    let value: serde_json::Value = serde_json::from_str(msg).map_err(|_| "invalid".to_owned())?;
    let monitor = core.monitor().ok_or_else(|| "offline".to_owned())?;
    monitor.send(value, reply).map_err(|e| e.to_string())
}

pub use crate::workspace::service::ui_sync::{UiLayout, UiPane, WsPane};
pub use crate::workspace::service::pane_life::{LifeCtx, LifeCtxFn, LifeEffect, LifeFx, PaneTap, PtyEvent};

pub fn pane_tap(core: &Arc<HostCore>, key: &str, ctx: LifeCtxFn, fx: LifeFx) -> Arc<PaneTap> {
    Arc::new(PaneTap::new(core.workspace_service(), key, ctx, fx))
}

pub fn term_hub(core: &Arc<HostCore>) -> Arc<TermHub> {
    core.term_hub.get_or_init(|| Arc::new(TermHub::new(Arc::downgrade(core)))).clone()
}

pub fn ipc_dispatch(core: &HostCore, page: &str, channel: &str, args: &[serde_json::Value]) -> Result<serde_json::Value, String> {
    crate::ipc::dispatch(core, crate::ipc::CallerPage::of(page), channel, args)
}

pub use crate::services::answer::TextResult;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ApiFailure {
    pub code: String,
    pub detail: Option<String>,
}

const API_CODES: [&str; 7] = ["denied", "notFound", "busy", "cancelled", "invalid", "failed", "unknown"];

pub fn api_failure(text: &str) -> Option<ApiFailure> {
    let text = text.trim();
    if let Ok(serde_json::Value::Object(o)) = serde_json::from_str::<serde_json::Value>(text) {
        let code = o.get("code").and_then(serde_json::Value::as_str).filter(|c| API_CODES.contains(c))?;
        let detail = o.get("detail").and_then(serde_json::Value::as_str).filter(|d| !d.is_empty()).map(str::to_owned);
        return Some(ApiFailure { code: code.to_owned(), detail });
    }
    let (head, tail) = text.split_once(':').map_or((text, ""), |(h, t)| (h, t));
    let head = head.trim();
    API_CODES.contains(&head).then(|| {
        let detail = tail.trim();
        ApiFailure { code: head.to_owned(), detail: (!detail.is_empty()).then(|| detail.to_owned()) }
    })
}

pub use crate::appearance::{Bounds, Store as AppearanceStore};
pub use crate::core::APPEARANCE_FILE;
pub use crate::{autostart, channel, tray_state, tray_waiting};

pub fn appearance_zoom(data_dir: &std::path::Path) -> f64 {
    crate::appearance::clamp_zoom(AppearanceStore::open(data_dir.join(APPEARANCE_FILE)).state.zoom)
}

pub fn set_appearance_zoom(data_dir: &std::path::Path, level: f64) -> f64 {
    let mut store = AppearanceStore::open(data_dir.join(APPEARANCE_FILE));
    let level = crate::appearance::clamp_zoom(level);
    if store.state.zoom != level {
        store.state.zoom = level;
        store.save();
    }
    level
}

pub fn set_look_bounds(core: &HostCore, bounds: Bounds) {
    let mut look = crate::sync::lock(&core.look);
    look.state.bounds = Some(bounds);
    look.save();
}

pub fn look_bounds(core: &HostCore) -> Option<Bounds> {
    crate::sync::lock(&core.look).state.bounds.clone()
}

pub fn notice_reply(core: &Arc<HostCore>, ev: &NoticeReplyEvent) -> Result<(), String> {
    crate::services::answer::notice_reply(core, ev)
}

pub fn toast_dismiss(core: &Arc<HostCore>, id: &str) {
    core.services().toasts.dismiss_close(core, id);
}

pub fn toast_hold(core: &Arc<HostCore>, id: &str, on: bool) {
    core.services().toasts.hold(core, id, on);
}

pub fn toast_act(core: &Arc<HostCore>, id: &str, action: &str) {
    core.services().toasts.act(core, id, action);
}

pub fn notice_action(core: &Arc<HostCore>, action_id: &str) -> bool {
    if crate::links::parse(action_id, cfg!(windows)).is_none() {
        return false;
    }
    crate::links::handle(core, action_id);
    true
}

pub fn inbox_send_text(core: &Arc<HostCore>, item_id: &str, stamp: &str, text: &str) -> TextResult {
    crate::services::inbox::send_text(core, item_id, stamp, text)
}

pub fn shutdown(core: &HostCore) {
    core.shutdown();
}

pub fn ws_wake(core: &HostCore, keys: &[String]) -> Vec<String> {
    core.workspace_service().wake(keys)
}

pub fn mcp_pane_facts(core: &Arc<HostCore>, pty_id: &str) -> Option<McpFacts> {
    let link = core.mcp_link()?;
    link.reg.mcp_state(pty_id).map(|(called, age)| McpFacts { has_token: true, called, age_ms: age as u64 })
}

pub fn notify_levels_get(core: &HostCore) -> Option<Option<String>> {
    core.prefs().map(|p| p.get(crate::services::facts::KEY_LEVELS))
}

pub fn notify_levels_set(core: &HostCore, raw: &str) -> bool {
    let Some(prefs) = core.prefs() else { return false };
    prefs.apply(&[core_prefs::PrefOp::Set { key: crate::services::facts::KEY_LEVELS.to_owned(), value: raw.to_owned() }]).is_ok()
}

pub fn app_flags_set(core: &HostCore, flags: &[(String, bool)]) -> bool {
    crate::services::app_flags::set(core, flags)
}

pub fn ws_save_panes(core: &HostCore, json: &str) -> bool {
    core.workspace_service().save_panes(json)
}

pub fn ws_take_requests(core: &HostCore) -> PaneRequests {
    core.workspace_service().take_requests()
}

pub fn ws_sync(core: &HostCore, layout: &UiLayout) -> Vec<WsPane> {
    core.workspace_service().sync_ui(layout)
}

pub fn ws_panes(core: &HostCore) -> Vec<WsPane> {
    core.workspace_service().ui_panes()
}

pub use crate::prefs_boot::backup::{BackupFailure, BackupOutcome};
pub use crate::prefs_boot::{ImportStep, LegacyPick};

pub fn first_backup(data_dir: &std::path::Path, stamp: &str) -> Result<BackupOutcome, BackupFailure> {
    crate::prefs_boot::backup::first_backup(data_dir, stamp, &crate::prefs_boot::backup::synced_copy)
}

pub fn legacy_imported(data_dir: &std::path::Path) -> bool {
    crate::prefs_boot::imported(data_dir)
}

pub fn legacy_values(data_dir: &std::path::Path, web: Option<crate::webstorage::Entries>) -> LegacyPick {
    crate::prefs_boot::legacy_values(data_dir, web)
}

pub fn import_legacy(core: &HostCore, entries: crate::webstorage::Entries) -> ImportStep {
    let Some(prefs) = core.prefs() else { return ImportStep::Nothing };
    crate::prefs_boot::import_entries(&prefs, &core.data_dir, entries)
}

pub fn migrate_bridges(core: &Arc<HostCore>) {
    core.migrate_bridges();
}

pub fn port_free(port: u16) -> bool {
    std::net::TcpListener::bind(("127.0.0.1", port)).is_ok()
}

pub fn vm(core: &HostCore) -> Arc<VmHandle> {
    core.vm()
}

pub fn web_boot(core: &HostCore, slot: &str) -> Option<WebBoot> {
    core.web_boot(slot)
}

pub fn instance_acquire(opts: &InstanceOptions, ask_quit: &dyn Fn(&HelloReply) -> bool) -> std::io::Result<InstanceStart> {
    crate::instance::acquire(opts, ask_quit)
}

pub fn apply_layout_env(cfg: &HostConfig, exe_dir: Option<&std::path::Path>) {
    crate::resources::apply_layout_env(&cfg.data_dir, exe_dir, &crate::config::repo_root());
}

pub fn mac_adopt_login_shell_path() {
    #[cfg(target_os = "macos")]
    crate::mac_env::adopt_login_shell_path();
}

pub fn log_line(level: &str, tag: &str, text: &str) {
    eprintln!("[{tag}] {level}: {text}");
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{FakeEffects, FakeUi};

    #[test]
    fn a_native_attach_routes_the_workspace_and_keeps_the_effects() {
        let (core, dir) = crate::testing::temp_core("facade");
        attach(&core, Arc::new(FakeUi::new()), Arc::new(FakeEffects::new()));
        assert!(core.is_native());
        assert!(core.workspace().ready());
        assert!(Arc::ptr_eq(&vm(&core), &vm(&core)));
        assert!(Arc::ptr_eq(&term_hub(&core), &term_hub(&core)));
        assert!(ipc_dispatch(&core, "main", "ccm:nope", &[]).is_err());
        let ev = NoticeReplyEvent { pane_key: "p".into(), item_id: "i".into(), stamp: "s".into(), text: "yes".into() };
        assert_eq!(notice_reply(&core, &ev), Err("changed".into()));
        assert_eq!(inbox_send_text(&core, "i", "s", "yes"), TextResult::Changed);
        assert!(web_boot(&core, "app").is_some());
        assert!(!notice_action(&core, "break-done"));
        assert!(!notice_action(&core, "https://example.com"));
        assert!(notice_action(&core, "agent-monitor://menu?k=a&p=p&s=s"));
        toast_hold(&core, "nope", true);
        toast_dismiss(&core, "nope");
        toast_act(&core, "nope", "x");
        shutdown(&core);
        assert!(core.stopped.load(std::sync::atomic::Ordering::SeqCst));
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn api_failure_reads_code_text_and_json() {
        assert_eq!(api_failure("denied"), Some(ApiFailure { code: "denied".into(), detail: None }));
        assert_eq!(api_failure("failed: git exit 1"), Some(ApiFailure { code: "failed".into(), detail: Some("git exit 1".into()) }));
        assert_eq!(api_failure("{\"code\":\"notFound\",\"detail\":\"x\"}"), Some(ApiFailure { code: "notFound".into(), detail: Some("x".into()) }));
        assert_eq!(api_failure("{\"code\":\"weird\"}"), None);
        assert_eq!(api_failure("not ported: ccm:x"), None);
        assert_eq!(api_failure("host: boom"), None);
    }

    #[test]
    fn look_bounds_survive_later_look_saves() {
        let (core, dir) = crate::testing::temp_core("facade-bounds");
        let b = Bounds { x: 10, y: 20, width: 900, height: 700, maximized: false };
        set_look_bounds(&core, b.clone());
        let look = serde_json::json!({ "canvas": "#101010", "surface": "#181818", "ink": "#ffffff", "muted": "#aaaaaa", "faint": "#555555", "accent": "#0a84ff", "dark": true });
        assert_eq!(crate::ipc::dispatch(&core, crate::ipc::CallerPage::Main, "ccm:appearance", &[look]).unwrap(), serde_json::json!(true));
        crate::ipc::dispatch(&core, crate::ipc::CallerPage::Main, "ccm:locale", &[serde_json::json!("en")]).unwrap();
        assert_eq!(look_bounds(&core), Some(b.clone()));
        let saved = crate::appearance::Store::open(core.data_dir.join(crate::core::APPEARANCE_FILE));
        assert_eq!(saved.state.bounds, Some(b));
        assert_eq!(saved.state.locale.as_deref(), Some("en"));
        let _ = std::fs::remove_dir_all(dir);
    }
}
