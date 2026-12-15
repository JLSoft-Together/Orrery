use std::path::PathBuf;
use std::sync::OnceLock;

use ui_base::i18n::Args;

use super::tauri_compat;
use crate::os::OsEvent;
use crate::ui::i18n::{I18n, locale_from_env};

pub const CHANNEL: &str = if cfg!(debug_assertions) { "dev" } else { "stable" };
pub const NO_SINGLE_ENV: &str = "ORRERY_E2E_NO_SINGLE";

#[derive(Debug, PartialEq, Eq)]
pub enum Boot {
    Run,
    Exit,
}

type Events = (async_channel::Sender<OsEvent>, async_channel::Receiver<OsEvent>);

fn channel() -> &'static Events {
    static C: OnceLock<Events> = OnceLock::new();
    C.get_or_init(async_channel::unbounded)
}

pub fn events() -> async_channel::Receiver<OsEvent> {
    channel().1.clone()
}

pub fn sender() -> async_channel::Sender<OsEvent> {
    channel().0.clone()
}

pub const VERSION: &str = env!("CARGO_PKG_VERSION");

pub fn data_dir() -> PathBuf {
    use crate::vm::core_env::{DATA_FOLDER, app_support, lookup};
    lookup("CCM_DATA_DIR").filter(|d| !d.trim().is_empty()).map(PathBuf::from).unwrap_or_else(|| app_support().join(DATA_FOLDER))
}

pub fn no_single_gate(e2e_build: bool, isolated: bool, flag: Option<&str>) -> bool {
    e2e_build && isolated && flag == Some("1")
}

#[cfg(feature = "host")]
fn isolated() -> bool {
    host_core::config::e2e_isolated()
}

#[cfg(not(feature = "host"))]
fn isolated() -> bool {
    false
}

pub fn no_single() -> bool {
    no_single_gate(cfg!(feature = "e2e"), isolated(), std::env::var(NO_SINGLE_ENV).ok().as_deref())
}

#[cfg(feature = "host")]
fn agent_link(arg: &str) -> bool {
    host_core::links::parse(arg, cfg!(windows)).is_some()
}

#[cfg(not(feature = "host"))]
fn agent_link(arg: &str) -> bool {
    core_instance::compat::default_link(arg)
}

pub fn is_link(arg: &str) -> bool {
    crate::os::parse_session_url(arg).is_some() || agent_link(arg)
}

pub fn event_for_link(url: &str) -> OsEvent {
    crate::os::event_for_args(&[url.to_owned()])
}

pub fn product_name(channel: &str) -> &'static str {
    if channel == "preview" { "Orrery Preview" } else { "Orrery" }
}

fn tr(key: &str, args: &[(&str, String)]) -> String {
    let a = args.iter().fold(Args::new(), |a, (k, v)| a.set(k, v));
    I18n::new(locale_from_env()).text(key, &a)
}

fn inform(key: &str) {
    crate::os::inform("Orrery", &tr(key, &[]));
}

fn legacy() -> bool {
    tauri_compat::enabled() && tauri_compat::legacy_running()
}

fn ask_switch(other_channel: &str) -> bool {
    crate::os::ask("Orrery", &tr("instance.switchAsk", &[("other", product_name(other_channel).to_owned())]), &tr("instance.switchOk", &[]), &tr("instance.switchCancel", &[]))
}

fn exit_with(key: &str) -> Boot {
    inform(key);
    Boot::Exit
}

#[cfg(feature = "host")]
mod backend {
    use std::sync::{Arc, Mutex};
    use std::time::Duration;

    use host_core::facade::{CtlEvent, CtlSink, Instance, InstanceOptions, InstanceStart, instance_acquire};

    use super::*;
    use crate::vm::core_source::CoreSlot;

    const PUBLISH_WAIT: Duration = Duration::from_secs(120);

    fn held() -> &'static Mutex<Option<Box<Instance>>> {
        static G: Mutex<Option<Box<Instance>>> = Mutex::new(None);
        &G
    }

    pub fn event_for_ctl(ev: CtlEvent) -> OsEvent {
        match ev {
            CtlEvent::Show => OsEvent::ShowMain,
            CtlEvent::Link(url) => event_for_link(&url),
            CtlEvent::Quit => OsEvent::Quit,
        }
    }

    fn sink() -> CtlSink {
        let tx = sender();
        Arc::new(move |ev| {
            let _ = tx.try_send(event_for_ctl(ev));
        })
    }

    pub fn start(args: &[String]) -> Boot {
        let dir = data_dir();
        let mut opts = InstanceOptions::new(dir.clone(), CHANNEL, VERSION, args.to_vec(), legacy());
        opts.no_single = no_single();
        match instance_acquire(&opts, &|h| ask_switch(&h.channel)) {
            Err(e) => {
                eprintln!("orrery-win: instance lock {}: {e}", dir.display());
                Boot::Run
            }
            Ok(InstanceStart::Owner(instance)) => {
                if let Ok(mut g) = held().lock() {
                    *g = Some(instance);
                }
                Boot::Run
            }
            Ok(InstanceStart::Done) => Boot::Exit,
            Ok(InstanceStart::Declined) => exit_with("instance.notQuit"),
            Ok(InstanceStart::NotResponding) => exit_with("instance.notResponding"),
            Ok(InstanceStart::LegacyRunning) => exit_with("instance.legacy"),
            Ok(InstanceStart::InUse) => {
                eprintln!("orrery-win: data dir {} already in use", dir.display());
                Boot::Exit
            }
        }
    }

    pub fn publish(slot: &Arc<CoreSlot>) {
        if no_single() {
            return;
        }
        let slot = slot.clone();
        let spawned = std::thread::Builder::new().name("instance-publish".into()).spawn(move || {
            let Some(core) = slot.wait_ready(PUBLISH_WAIT).cloned() else {
                eprintln!("orrery-win: instance ctl: core not ready");
                return;
            };
            let Ok(g) = held().lock() else { return };
            let Some(instance) = g.as_ref() else { return };
            if let Err(e) = instance.publish(&core, sink()) {
                eprintln!("orrery-win: instance ctl: {e}");
            }
            if tauri_compat::enabled() {
                let on_link: tauri_compat::OnLink = Arc::new(move |url| host_core::links::handle(&core, url));
                tauri_compat::hold(sender(), on_link);
            }
        });
        if let Err(e) = spawned {
            eprintln!("orrery-win: instance publish thread: {e}");
        }
    }

    pub fn release() {
        tauri_compat::release();
        if let Ok(mut g) = held().lock() {
            g.take();
        }
    }
}

#[cfg(not(feature = "host"))]
mod backend {
    use std::sync::{Arc, Mutex};
    use std::time::Duration;

    use core_instance::{AppInfo, Guard, Handler, Outcome, Second};

    use super::*;

    fn held() -> &'static Mutex<Option<Guard>> {
        static G: Mutex<Option<Guard>> = Mutex::new(None);
        &G
    }

    fn app_info() -> AppInfo {
        AppInfo::new(CHANNEL, VERSION)
    }

    pub struct Ctl {
        pub tx: async_channel::Sender<OsEvent>,
    }

    impl Handler for Ctl {
        fn quit(&self, _reason: &str, _timeout: Duration) -> bool {
            self.tx.try_send(OsEvent::Quit).is_ok()
        }

        fn link(&self, url: &str) {
            let _ = self.tx.try_send(event_for_link(url));
        }

        fn show(&self) {
            let _ = self.tx.try_send(OsEvent::ShowMain);
        }
    }

    fn keep(guard: Guard) {
        if let Ok(mut g) = held().lock() {
            *g = Some(guard);
        }
    }

    pub fn start(args: &[String]) -> Boot {
        let dir = data_dir();
        let outcome = match core_instance::acquire(&dir) {
            Ok(o) => o,
            Err(e) => {
                eprintln!("orrery-win: instance lock {}: {e}", dir.display());
                return Boot::Run;
            }
        };
        match outcome {
            Outcome::Owner(guard) => {
                if legacy() {
                    return exit_with("instance.legacy");
                }
                keep(guard);
                Boot::Run
            }
            Outcome::Other(peer) => {
                if no_single() {
                    eprintln!("orrery-win: data dir {} already in use", dir.display());
                    return Boot::Exit;
                }
                let opened = core_instance::opened_from(&core_instance::compat::filter_args(args, &is_link), &is_link);
                match core_instance::second_instance(&peer, &app_info(), &opened, legacy(), &|h| ask_switch(&h.channel)) {
                    Second::Done => Boot::Exit,
                    Second::Proceed(guard) => {
                        keep(guard);
                        Boot::Run
                    }
                    Second::Declined => exit_with("instance.notQuit"),
                    Second::NotResponding => exit_with("instance.notResponding"),
                    Second::LegacyRunning => exit_with("instance.legacy"),
                }
            }
        }
    }

    pub fn publish() {
        let Ok(mut g) = held().lock() else { return };
        let Some(guard) = g.as_mut() else { return };
        if no_single() || guard.is_published() {
            return;
        }
        if let Err(e) = guard.publish(app_info(), Arc::new(Ctl { tx: sender() })) {
            eprintln!("orrery-win: instance ctl: {e}");
        }
        if tauri_compat::enabled() {
            tauri_compat::hold(sender(), Arc::new(|_| {}));
        }
    }

    pub fn release() {
        tauri_compat::release();
        if let Ok(mut g) = held().lock() {
            g.take();
        }
    }
}

pub use backend::{publish, release};

pub fn start(args: &[String]) -> Boot {
    backend::start(args)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_single_needs_all_three() {
        assert!(no_single_gate(true, true, Some("1")));
        for (e2e, iso, flag) in [(false, true, Some("1")), (true, false, Some("1")), (true, true, None), (true, true, Some("0")), (false, false, Some("1"))] {
            assert!(!no_single_gate(e2e, iso, flag), "{e2e} {iso} {flag:?}");
        }
        assert!(!no_single());
    }

    #[test]
    fn links_map_to_events() {
        assert!(is_link("orrery://session/m/1"));
        assert!(!is_link("--hidden"));
        assert!(!is_link("http://x"));
        assert_eq!(event_for_link("orrery://session/m/1"), OsEvent::OpenSession { machine: "m".into(), id: "1".into() });
        assert_eq!(event_for_link("agent-monitor://focus?k=a"), OsEvent::ShowMain);
    }

    #[test]
    fn channel_and_product_names() {
        assert_eq!(product_name("preview"), "Orrery Preview");
        assert_eq!(product_name("stable"), "Orrery");
        assert!(data_dir().is_absolute());
    }

    #[cfg(feature = "host")]
    #[test]
    fn ctl_events_map_to_os_events() {
        use host_core::facade::CtlEvent;
        assert_eq!(backend::event_for_ctl(CtlEvent::Show), OsEvent::ShowMain);
        assert_eq!(backend::event_for_ctl(CtlEvent::Link("orrery://session/m/1".into())), OsEvent::OpenSession { machine: "m".into(), id: "1".into() });
        assert_eq!(backend::event_for_ctl(CtlEvent::Link("agent-monitor://focus?k=a".into())), OsEvent::ShowMain);
        assert_eq!(backend::event_for_ctl(CtlEvent::Quit), OsEvent::Quit);
    }

    #[cfg(not(feature = "host"))]
    #[test]
    fn ctl_handler_forwards_events() {
        use core_instance::Handler;
        let (tx, rx) = async_channel::unbounded();
        let ctl = backend::Ctl { tx };
        ctl.show();
        ctl.link("orrery://session/m/1");
        assert!(ctl.quit("channel-switch", std::time::Duration::from_secs(1)));
        assert_eq!(rx.try_recv().unwrap(), OsEvent::ShowMain);
        assert_eq!(rx.try_recv().unwrap(), OsEvent::OpenSession { machine: "m".into(), id: "1".into() });
        assert_eq!(rx.try_recv().unwrap(), OsEvent::Quit);
    }

    #[test]
    fn instance_texts_exist_in_both_locales() {
        for key in ["instance.switchAsk", "instance.switchOk", "instance.switchCancel", "instance.notQuit", "instance.notResponding", "instance.legacy"] {
            for locale in [ui_base::i18n::Locale::En, ui_base::i18n::Locale::Vi] {
                let t = I18n::new(locale).text(key, &Args::new().set("other", "Orrery Preview"));
                assert!(!t.is_empty() && t != key, "{key} {locale:?}");
            }
        }
    }
}
