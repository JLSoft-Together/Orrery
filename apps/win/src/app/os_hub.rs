use super::root::Root;
use crate::os::{Flash, OsEvent, OsShell, TRAY_MAX, TrayItem, TrayLabels, overlay_count, tray_label};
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

pub fn tray_items(vm: &VmModel) -> Vec<TrayItem> {
    let local = std::iter::once((&vm.local.id, &vm.state, true));
    let all = local.chain(vm.peers.iter().map(|p| (&p.info.id, &p.state, false)));
    all.flat_map(|(machine, state, local)| {
        state.terminals.iter().filter(move |t| session_status(t) == Status::Waiting && !(local && vm.is_snoozed(&t.id))).map(move |t| TrayItem {
            machine: machine.clone(),
            id: t.id.clone(),
            label: tray_label(t.alias.as_deref().filter(|a| !a.is_empty()).unwrap_or(&t.title), t.waiting_for.as_deref()),
        })
    })
    .take(TRAY_MAX)
    .collect()
}

pub struct OsHub {
    shell: Box<dyn OsShell>,
    waiting: Option<usize>,
    items: Option<Vec<TrayItem>>,
}

pub fn tray_labels(cx: &App) -> TrayLabels {
    TrayLabels { open: t(cx, "os.trayOpen").to_string(), quit: t(cx, "os.trayQuit").to_string() }
}

impl OsHub {
    pub fn new(shell: Box<dyn OsShell>) -> OsHub {
        OsHub { shell, waiting: None, items: None }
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
        let items = tray_items(vm);
        if self.items.as_ref() != Some(&items) {
            self.shell.set_sessions(&items);
            self.items = Some(items);
        }
        let n = waiting_count(vm);
        if self.waiting == Some(n) {
            return;
        }
        self.waiting = Some(n);
        let tip = if n == 0 { "Orrery".to_owned() } else { t_args(cx, "os.trayWaiting", &[("count", n.to_string())]).to_string() };
        self.shell.set_waiting(n, &tip);
        self.shell.set_badge(n);
    }

    pub fn refresh(&mut self, vm: &VmModel, cx: &App) {
        self.waiting = None;
        self.items = None;
        self.sync_waiting(vm, cx);
    }

    pub fn badge(&self, count: usize, attention: bool) {
        self.shell.set_badge(overlay_count(count, attention));
    }

    pub fn flash(&self, kind: Flash) {
        self.shell.flash(kind);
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
        self.pump_os(events, window, cx);
        self.pump_os(crate::boot::single::events(), window, cx);
    }

    fn pump_os(&mut self, events: async_channel::Receiver<OsEvent>, window: &mut Window, cx: &mut Context<Self>) {
        cx.spawn_in(window, async move |this, cx| {
            while let Ok(ev) = events.recv().await {
                let alive = this.update_in(cx, |root, window, cx| match ev {
                    OsEvent::ShowMain => crate::window::visibility::reveal(window),
                    OsEvent::OpenSession { id, .. } => {
                        crate::window::visibility::reveal(window);
                        root.open_session(&id, window, cx);
                    }
                    OsEvent::QuitRequest => crate::boot::single::request_quit(),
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

    #[derive(Default)]
    struct Rec {
        badges: Vec<usize>,
        items: Vec<Vec<TrayItem>>,
        flashes: Vec<Flash>,
    }

    struct RecShell(std::rc::Rc<std::cell::RefCell<Rec>>, async_channel::Receiver<OsEvent>);

    impl OsShell for RecShell {
        fn set_theme(&self, _: bool, _: gpui::Hsla, _: gpui::Hsla) {}
        fn set_waiting(&self, _: usize, _: &str) {}
        fn set_badge(&self, count: usize) {
            self.0.borrow_mut().badges.push(count);
        }
        fn flash(&self, kind: Flash) {
            self.0.borrow_mut().flashes.push(kind);
        }
        fn set_sessions(&self, items: &[TrayItem]) {
            self.0.borrow_mut().items.push(items.to_vec());
        }
        fn events(&self) -> async_channel::Receiver<OsEvent> {
            self.1.clone()
        }
    }

    #[gpui::test]
    fn tray_lists_waiting_sessions_and_badges_follow_the_count(cx: &mut gpui::TestAppContext) {
        cx.update(|cx| {
            cx.set_global(I18n::new(ui_base::i18n::Locale::En));
            let rec = std::rc::Rc::new(std::cell::RefCell::new(Rec::default()));
            let mut hub = OsHub::new(Box::new(RecShell(rec.clone(), async_channel::unbounded().1)));
            let mut vm = VmModel::empty();
            let now = jiff::Timestamp::now();
            vm.state = crate::vm::state::MonitorState::from_snapshot(crate::vm::fixture::snapshot(now));
            let waiting = waiting_count(&vm);
            assert!(waiting > 0);
            hub.sync_waiting(&vm, cx);
            hub.sync_waiting(&vm, cx);
            let items = tray_items(&vm);
            assert_eq!(items.len(), waiting.min(crate::os::TRAY_MAX));
            assert!(items.iter().all(|i| i.machine == vm.local.id && !i.label.is_empty()));
            {
                let r = rec.borrow();
                assert_eq!(r.items.len(), 1);
                assert_eq!(r.badges, [waiting]);
            }
            hub.refresh(&vm, cx);
            hub.badge(0, true);
            hub.flash(Flash::UntilFocus);
            let r = rec.borrow();
            assert_eq!(r.items.len(), 2);
            assert_eq!(r.badges, [waiting, waiting, 1]);
            assert_eq!(r.flashes, [Flash::UntilFocus]);
        });
    }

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
