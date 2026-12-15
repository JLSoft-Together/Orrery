use std::sync::Arc;

pub use crate::config::ShellConfig;
pub use crate::core::{BootError, HostConfig, HostCore, ShellKind};
pub use crate::effects::{NativeDialog, NullEffects, UiEffects};
pub use crate::frames::{Frame, FrameSink, VmHandle};
pub use crate::ui::{
    Attention, Capture, Confirm, DialogKind, HostUi, Notice, NoticeReply, NoticeReplyEvent, Pick, SaveAs, Target, ToastAction, UserDir,
};
pub use crate::web::WebBoot;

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

pub fn shutdown(core: &HostCore) {
    core.shutdown();
}

pub fn vm(core: &HostCore) -> Arc<VmHandle> {
    core.vm()
}

pub fn web_boot(core: &HostCore, slot: &str) -> Option<WebBoot> {
    core.web_boot(slot)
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
        assert!(!core.workspace().ready());
        assert!(Arc::ptr_eq(&vm(&core), &vm(&core)));
        assert!(web_boot(&core, "app").is_some());
        shutdown(&core);
        assert!(core.stopped.load(std::sync::atomic::Ordering::SeqCst));
        let _ = std::fs::remove_dir_all(dir);
    }
}
