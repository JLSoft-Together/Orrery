use super::root::Root;
use crate::os::{OsEvent, OsShell, TrayLabels};
use crate::ui::i18n::{I18n, t, t_args};
use crate::ui::theme::{Theme, theme};
use crate::vm::model::VmModel;
use crate::vm::status::Status;
use crate::vm::tree::session_status;
use gpui::{App, Context, Window};

pub const AUMID: &str = if cfg!(debug_assertions) { "dev.ccm.orrery.shell.dev" } else { "dev.ccm.monitor" };

pub fn instance_key() -> String {
    let data = std::env::var("CCM_DATA_DIR").ok().or_else(|| crate::vm::prefs::dir().map(|d| d.to_string_lossy().into_owned())).unwrap_or_default();
    format!("{AUMID}|{data}")
}

pub fn waiting_count(vm: &VmModel) -> usize {
    std::iter::once(&vm.state).chain(vm.peers.iter().map(|p| &p.state)).flat_map(|s| s.terminals.iter()).filter(|t| session_status(t) == Status::Waiting).count()
}

pub struct OsHub {
    shell: Box<dyn OsShell>,
    waiting: Option<usize>,
}

pub fn tray_labels(cx: &App) -> TrayLabels {
    TrayLabels { open: t(cx, "os.trayOpen").to_string(), quit: t(cx, "os.trayQuit").to_string() }
}

impl OsHub {
    pub fn new(shell: Box<dyn OsShell>) -> OsHub {
        OsHub { shell, waiting: None }
    }

    pub fn sync_theme(&self, cx: &App) {
        let th = theme(cx);
        self.shell.set_theme(th.is_dark(), th.chrome, th.ink);
    }

    pub fn sync_labels(&mut self, vm: &VmModel, cx: &App) {
        self.shell.set_menu(&tray_labels(cx));
        self.waiting = None;
        self.sync_waiting(vm, cx);
    }

    pub fn sync_waiting(&mut self, vm: &VmModel, cx: &App) {
        let n = waiting_count(vm);
        if self.waiting == Some(n) {
            return;
        }
        self.waiting = Some(n);
        let tip = if n == 0 { "Orrery".to_owned() } else { t_args(cx, "os.trayWaiting", &[("count", n.to_string())]).to_string() };
        self.shell.set_waiting(n, &tip);
    }
}

impl Root {
    pub fn attach_os(&mut self, shell: Box<dyn OsShell>, window: &mut Window, cx: &mut Context<Self>) {
        let events = shell.events();
        let mut hub = OsHub::new(shell);
        hub.sync_theme(cx);
        hub.sync_labels(self.vm.read(cx), cx);
        self.os = Some(hub);
        let sub = cx.observe_global_in::<Theme>(window, |this, _, cx| {
            if let Some(o) = &this.os {
                o.sync_theme(cx);
            }
        });
        self.keep(sub);
        let sub = cx.observe_global_in::<I18n>(window, |this, _, cx| {
            let vm = this.vm.clone();
            if let Some(o) = this.os.as_mut() {
                o.sync_labels(vm.read(cx), cx);
            }
        });
        self.keep(sub);
        cx.spawn_in(window, async move |this, cx| {
            while let Ok(ev) = events.recv().await {
                let alive = this.update_in(cx, |root, window, cx| match ev {
                    OsEvent::ShowMain => window.activate_window(),
                    OsEvent::OpenSession { id, .. } => {
                        window.activate_window();
                        root.open_session(&id, window, cx);
                    }
                    OsEvent::Quit => cx.quit(),
                });
                if alive.is_err() {
                    break;
                }
            }
        })
        .detach();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[gpui::test]
    fn tray_labels_follow_locale(cx: &mut gpui::TestAppContext) {
        cx.update(|cx| {
            cx.set_global(I18n::new(ui_base::i18n::Locale::Vi));
            let vi = tray_labels(cx);
            cx.set_global(I18n::new(ui_base::i18n::Locale::En));
            let en = tray_labels(cx);
            assert_ne!(vi, en);
            assert_eq!(en.quit, "Quit");
        });
    }

    #[test]
    fn key_carries_app_id() {
        assert!(instance_key().starts_with(AUMID));
    }
}
