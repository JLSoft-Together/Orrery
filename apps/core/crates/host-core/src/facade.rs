use std::sync::Arc;

pub use crate::config::{BootOptions, ShellConfig};
pub use crate::core::{BootError, HostConfig, HostCore, ShellKind};
pub use crate::effects::{NativeDialog, NullEffects, UiEffects};
pub use crate::frames::{Frame, FrameSink, VmHandle, VmView};
pub use crate::monitor::{
    inbox_group_of, Aggregate, Changes, DayRow, EntityParts, GroupRow, HeaderSlice, HostZone, InboxAnswerOption, InboxAnswerPlan, InboxContext, InboxGroup, InboxItem, InboxNote,
    InboxReason, LimitKey, LimitLevel, LimitRisk, NoteLevel, ObserveGuard, OriginFilter, PeerDir, PeerKind, PreviousWindow, ProjectRow, RailCheckoutHead, RailContext,
    RailDelta, RailFrame, RailGroup, RailGroupProject, RailHead, RailItem, RailPeer, RailRow, RailState, Rev, RowKind, RunBadge, SeriesKey, SeriesValues, SliceMask,
    UsageMetric, UsageQuery, UsageRange, UsageView, VmSnapshot, WorstLimit,
};
pub use crate::ui::{
    Attention, Capture, Confirm, DialogKind, HostUi, Notice, NoticeReply, NoticeReplyEvent, Pick, SaveAs, Target, ToastAction, UserDir,
};
pub use crate::term_hub::{
    LifeTap, BoardPane, Bookmark, BookmarkKind, CmdEntry, FinishedCommand, MarksDelta, MenuChoices, TermEvent, TermHub, TermMenuItem, TermMenuKind, TermOpen, TermPane, TermSink, Toggle,
};
pub use crate::instance::{CtlEvent, CtlSink, Instance, InstanceOptions, InstanceStart, QuitAsk};
pub use crate::web::WebBoot;
pub use core_instance::HelloReply;
pub use core_serve::TapGuard as MonitorGuard;

pub fn config_from(version: &str, args: &[String], get: &dyn Fn(&str) -> Option<String>) -> Result<HostConfig, String> {
    let shell = ShellConfig::from_lookup(args, get)?;
    Ok(HostConfig { version: version.to_owned(), serve: shell.serve, data_dir: shell.data_dir, core_bin: shell.core_bin, port: shell.port, app_key: shell.key })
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

pub fn attach(core: &Arc<HostCore>, ui: Arc<dyn HostUi>, fx: Arc<dyn UiEffects>) {
    core.attach(ui, ShellKind::Native(fx));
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
        crate::desk_wire::wire(core, desk, host, Arc::new(|_, _| {}));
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
        Ok(_) => {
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

pub fn vm(core: &HostCore) -> Arc<VmHandle> {
    core.vm()
}

pub fn web_boot(core: &HostCore, slot: &str) -> Option<WebBoot> {
    core.web_boot(slot)
}

pub fn instance_acquire(opts: &InstanceOptions, ask_quit: &dyn Fn(&HelloReply) -> bool) -> std::io::Result<InstanceStart> {
    crate::instance::acquire(opts, ask_quit)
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
}
