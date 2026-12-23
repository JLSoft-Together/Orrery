use super::root::Root;
use crate::os::{Flash, OsEvent, OsShell, overlay_count};
use crate::ui::i18n::I18n;
use crate::ui::theme::{Theme, theme};
use crate::vm::model::VmModel;
use crate::vm::status::Status;
use crate::vm::tree::session_status;
use crate::window::deliver::Door;
use gpui::{App, Context, Window};
use std::time::Duration;
#[cfg(feature = "host")]
use {
    crate::os::tray::{Labels, Poll, TrayModel},
    host_core::tray_state::theme::variant,
    host_core::tray_waiting::{Waiting, parse},
    std::time::Instant,
};

#[cfg(feature = "host")]
pub fn aumid() -> &'static str {
    host_core::channel::current_app_id()
}

#[cfg(not(feature = "host"))]
pub fn aumid() -> &'static str {
    if cfg!(debug_assertions) { "dev.ccm.orrery.shell.dev" } else { "dev.ccm.monitor" }
}

pub fn data_dir() -> String {
    crate::boot::single::data_dir().to_string_lossy().into_owned()
}

pub fn instance_key() -> String {
    format!("{}|{}", aumid(), data_dir())
}

fn terminals(vm: &VmModel) -> impl Iterator<Item = (&crate::vm::dto::Terminal, bool)> {
    let local = std::iter::once((&vm.state, true));
    local.chain(vm.peers.iter().map(|p| (&p.state, false))).flat_map(|(state, local)| state.terminals.iter().map(move |t| (t, local)))
}

pub fn waiting_count(vm: &VmModel) -> usize {
    terminals(vm).filter(|(t, _)| session_status(t) == Status::Waiting).count()
}

#[cfg(feature = "host")]
pub fn tray_waiting(vm: &VmModel, shared: bool) -> Waiting {
    let shown = |text: &str| if shared && !text.is_empty() { crate::vm::share::HIDDEN.to_owned() } else { text.to_owned() };
    let (mut total, mut running, mut errors) = (0usize, 0usize, 0usize);
    let mut rows = Vec::new();
    for (t, local) in terminals(vm) {
        match session_status(t) {
            Status::Waiting if !(local && vm.is_snoozed(&t.id)) => {
                total += 1;
                rows.push(serde_json::json!({
                    "id": t.id,
                    "agent": t.provider.as_deref().unwrap_or(""),
                    "project": shown(t.alias.as_deref().filter(|a| !a.is_empty()).unwrap_or(&t.title)),
                    "question": shown(t.waiting_for.as_deref().unwrap_or("")),
                }));
            }
            Status::Working => running += 1,
            Status::Error => errors += 1,
            _ => {}
        }
    }
    parse(&serde_json::json!({ "total": total, "running": running, "errors": errors, "rows": rows }))
}

pub struct OsHub {
    shell: Box<dyn OsShell>,
    #[cfg(feature = "host")]
    model: TrayModel,
    badge: Option<usize>,
    shared: bool,
    wake: async_channel::Sender<Duration>,
}

impl OsHub {
    pub fn new(shell: Box<dyn OsShell>, wake: async_channel::Sender<Duration>) -> OsHub {
        OsHub {
            shell,
            #[cfg(feature = "host")]
            model: TrayModel::new(Labels::for_locale(ui_base::i18n::Locale::En), variant(), 1.0),
            badge: None,
            shared: false,
            wake,
        }
    }

    pub fn sync_theme(&self, cx: &App) {
        let th = theme(cx);
        self.shell.set_theme(th.is_dark(), th.chrome, th.ink);
    }

    pub fn sync_env(&mut self, scale: f64, vm: &VmModel) {
        #[cfg(feature = "host")]
        {
            self.model.set_env(variant(), scale);
            self.model.set_login(crate::os::login_item(None));
        }
        let _ = scale;
        self.flush(vm);
    }

    pub fn sync_labels(&mut self, vm: &VmModel, cx: &App) {
        #[cfg(feature = "host")]
        self.model.set_labels(Labels::for_locale(cx.global::<I18n>().locale()));
        #[cfg(not(feature = "host"))]
        let _ = cx;
        self.badge = None;
        self.sync_waiting(vm, cx);
    }

    pub fn sync_waiting(&mut self, vm: &VmModel, cx: &App) {
        self.shared = crate::vm::share::is_on(cx);
        let n = waiting_count(vm);
        if self.badge != Some(n) {
            self.badge = Some(n);
            self.shell.set_badge(n);
        }
        self.flush(vm);
    }

    pub fn tick(&mut self, vm: &VmModel) {
        #[cfg(feature = "host")]
        self.model.release();
        self.flush(vm);
    }

    pub fn refresh(&mut self, vm: &VmModel, cx: &App) {
        self.badge = None;
        self.sync_waiting(vm, cx);
    }

    pub fn set_login(&mut self, on: Option<bool>, vm: &VmModel) {
        #[cfg(feature = "host")]
        self.model.set_login(on);
        #[cfg(not(feature = "host"))]
        let _ = on;
        self.flush(vm);
    }

    #[cfg(feature = "host")]
    fn flush(&mut self, vm: &VmModel) {
        self.model.set_waiting(tray_waiting(vm, self.shared));
        match self.model.poll(Instant::now()) {
            Poll::Apply(view) => {
                #[cfg(feature = "e2e")]
                crate::e2e::probe::tray_applied(&view);
                self.shell.set_tray(&view);
            }
            Poll::Wait(d) => {
                let _ = self.wake.try_send(d);
            }
            Poll::Skip => {}
        }
    }

    #[cfg(not(feature = "host"))]
    fn flush(&mut self, _vm: &VmModel) {
        let _ = &self.wake;
    }

    pub fn badge(&self, count: usize, attention: bool) {
        #[cfg(feature = "e2e")]
        crate::e2e::probe::badge_set(overlay_count(count, attention));
        self.shell.set_badge(overlay_count(count, attention));
    }

    pub fn flash(&self, kind: Flash) {
        self.shell.flash(kind);
    }
}

impl Root {
    pub fn attach_os(&mut self, shell: Box<dyn OsShell>, window: &mut Window, cx: &mut Context<Self>) {
        let events = shell.events();
        let (wake_tx, wake_rx) = async_channel::unbounded();
        let mut hub = OsHub::new(shell, wake_tx);
        hub.sync_theme(cx);
        let vm = self.vm.clone();
        hub.sync_env(window.scale_factor() as f64, vm.read(cx));
        hub.sync_labels(vm.read(cx), cx);
        self.os = Some(hub);
        let sub = cx.observe_global_in::<Theme>(window, |this, window, cx| {
            let vm = this.vm.clone();
            if let Some(o) = this.os.as_mut() {
                o.sync_theme(cx);
                o.sync_env(window.scale_factor() as f64, vm.read(cx));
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
        self.pump_wake(wake_rx, window, cx);
        self.pump_os(events, window, cx);
        self.pump_os(crate::boot::single::events(), window, cx);
    }

    fn pump_wake(&mut self, wake: async_channel::Receiver<Duration>, window: &mut Window, cx: &mut Context<Self>) {
        let door = Door::of(window, cx);
        cx.spawn_in(window, async move |this, cx| {
            while let Ok(d) = wake.recv().await {
                cx.background_executor().timer(d).await;
                let root = this.clone();
                let sent = door.deliver(cx, move |_, cx| {
                    let _ = root.update(cx, |root, cx| {
                        let vm = root.vm.clone();
                        if let Some(o) = root.os.as_mut() {
                            o.tick(vm.read(cx));
                        }
                    });
                });
                if sent.await.is_err() {
                    break;
                }
            }
        })
        .detach();
    }

    fn set_login(&mut self, on: bool, cx: &mut Context<Self>) {
        let now = crate::os::login_item(Some(on));
        let vm = self.vm.clone();
        if let Some(o) = self.os.as_mut() {
            o.set_login(now, vm.read(cx));
        }
    }

    fn on_os(&mut self, ev: OsEvent, window: &mut Window, cx: &mut Context<Self>) {
        match ev {
            OsEvent::ShowMain => {
                crate::window::visibility::reveal(window);
                crate::ui::motion::refresh_os(cx);
            }
            OsEvent::OpenSession { id, .. } => {
                crate::window::visibility::reveal(window);
                self.open_session(&id, window, cx);
            }
            OsEvent::Adopt { machine, id } => self.os_adopt(&machine, id, window, cx),
            OsEvent::OpenCompact => crate::window::compact::open(cx, self.vm.clone(), self.services.clone()),
            OsEvent::OpenLogs => {
                cx.open_with_system(std::path::Path::new(&data_dir()));
            }
            OsEvent::SetLogin(on) => self.set_login(on, cx),
            OsEvent::QuitRequest => crate::boot::single::request_quit(),
            OsEvent::Quit => {
                crate::features::files::registry::approve_exit(cx);
                cx.quit();
            }
        }
    }

    fn pump_os(&mut self, events: async_channel::Receiver<OsEvent>, window: &mut Window, cx: &mut Context<Self>) {
        let door = Door::of(window, cx);
        cx.spawn_in(window, async move |this, cx| {
            while let Ok(ev) = events.recv().await {
                let root = this.clone();
                let sent = door.deliver(cx, move |window, cx| {
                    let _ = root.update(cx, |root, cx| root.on_os(ev, window, cx));
                });
                if sent.await.is_err() {
                    break;
                }
            }
        })
        .detach();
    }
}

#[cfg(all(test, feature = "host"))]
mod tests {
    use super::*;
    use crate::os::tray_menu::{IconState, MenuItemModel, TrayView};
    use std::cell::RefCell;
    use std::rc::Rc;

    #[derive(Default)]
    struct Rec {
        badges: Vec<usize>,
        views: Vec<TrayView>,
        flashes: Vec<Flash>,
    }

    struct RecShell(Rc<RefCell<Rec>>, async_channel::Receiver<OsEvent>);

    impl OsShell for RecShell {
        fn set_theme(&self, _: bool, _: gpui::Hsla, _: gpui::Hsla) {}
        fn set_tray(&self, view: &TrayView) {
            self.0.borrow_mut().views.push(view.clone());
        }
        fn set_badge(&self, count: usize) {
            self.0.borrow_mut().badges.push(count);
        }
        fn flash(&self, kind: Flash) {
            self.0.borrow_mut().flashes.push(kind);
        }
        fn events(&self) -> async_channel::Receiver<OsEvent> {
            self.1.clone()
        }
    }

    fn hub(rec: &Rc<RefCell<Rec>>) -> (OsHub, async_channel::Receiver<Duration>) {
        let (tx, rx) = async_channel::unbounded();
        (OsHub::new(Box::new(RecShell(rec.clone(), async_channel::unbounded().1)), tx), rx)
    }

    #[gpui::test]
    fn tray_lists_waiting_sessions_and_badges_follow_the_count(cx: &mut gpui::TestAppContext) {
        cx.update(|cx| {
            cx.set_global(I18n::new(ui_base::i18n::Locale::En));
            let rec = Rc::new(RefCell::new(Rec::default()));
            let (mut hub, wake) = hub(&rec);
            let mut vm = VmModel::empty();
            let now = jiff::Timestamp::now();
            vm.state = crate::vm::state::MonitorState::from_snapshot(crate::vm::fixture::snapshot(now));
            let waiting = waiting_count(&vm);
            assert!(waiting > 0);
            hub.sync_labels(&vm, cx);
            hub.sync_waiting(&vm, cx);
            let w = tray_waiting(&vm, false);
            assert!(w.total > 0 && w.rows.iter().all(|r| !r.id.is_empty()));
            {
                let r = rec.borrow();
                assert_eq!(r.views.len(), 1);
                assert_eq!(r.badges, [waiting]);
                let v = &r.views[0];
                assert_eq!(v.icon.state, if w.errors > 0 { IconState::Error } else { IconState::Needs });
                assert!(matches!(&v.items[0], MenuItemModel::Header { .. }));
                assert!(v.items.iter().filter(|i| matches!(i, MenuItemModel::Entry { id, .. } if id.starts_with("wait:"))).count() == w.rows.len());
            }
            hub.refresh(&vm, cx);
            hub.badge(0, true);
            hub.flash(Flash::UntilFocus);
            let r = rec.borrow();
            assert_eq!(r.views.len(), 1);
            assert_eq!(r.badges, [waiting, waiting, 1]);
            assert_eq!(r.flashes, [Flash::UntilFocus]);
            assert!(wake.try_recv().is_err());
        });
    }

    #[gpui::test]
    fn changes_inside_one_second_wake_once_and_tick_applies_the_latest(cx: &mut gpui::TestAppContext) {
        cx.update(|cx| {
            cx.set_global(I18n::new(ui_base::i18n::Locale::En));
            let rec = Rc::new(RefCell::new(Rec::default()));
            let (mut hub, wake) = hub(&rec);
            let mut vm = VmModel::empty();
            hub.sync_labels(&vm, cx);
            assert_eq!(rec.borrow().views.len(), 1);
            vm.state = crate::vm::state::MonitorState::from_snapshot(crate::vm::fixture::snapshot(jiff::Timestamp::now()));
            hub.sync_waiting(&vm, cx);
            hub.sync_waiting(&vm, cx);
            assert_eq!(rec.borrow().views.len(), 1);
            assert!(wake.try_recv().is_ok());
            assert!(wake.try_recv().is_err());
        });
    }

    #[gpui::test]
    fn tray_labels_follow_locale_and_the_relabel_is_gated(cx: &mut gpui::TestAppContext) {
        cx.update(|cx| {
            let rec = Rc::new(RefCell::new(Rec::default()));
            let (mut hub, wake) = hub(&rec);
            let vm = VmModel::empty();
            cx.set_global(I18n::new(ui_base::i18n::Locale::Vi));
            hub.sync_labels(&vm, cx);
            cx.set_global(I18n::new(ui_base::i18n::Locale::En));
            hub.sync_labels(&vm, cx);
            let quit = |v: &TrayView| v.items.iter().find_map(|i| matches!(i, MenuItemModel::Entry { id, .. } if id == "quit").then(|| i.clone()));
            let r = rec.borrow();
            assert_eq!(r.views.len(), 1);
            assert_eq!(quit(&r.views[0]), Some(MenuItemModel::Entry { id: "quit".into(), label: "Thoát".into(), enabled: true }));
            assert!(wake.try_recv().is_ok());
            drop(r);
            hub.tick(&vm);
            assert_eq!(rec.borrow().views.len(), 1);
        });
    }

    #[test]
    fn key_carries_app_id() {
        assert!(instance_key().starts_with(aumid()));
    }

    #[test]
    fn the_tray_opens_the_same_data_folder_the_app_writes() {
        let dir = crate::boot::single::data_dir();
        assert_eq!(data_dir(), dir.to_string_lossy());
        assert!(instance_key().ends_with(&*dir.to_string_lossy()));
    }
}
