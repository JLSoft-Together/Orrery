use std::path::PathBuf;
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Duration;

use core_instance::{AppInfo, Guard, Handler, HelloReply, Outcome, Second};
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

fn held() -> &'static Mutex<Option<Guard>> {
    static G: Mutex<Option<Guard>> = Mutex::new(None);
    &G
}

pub fn events() -> async_channel::Receiver<OsEvent> {
    channel().1.clone()
}

pub fn sender() -> async_channel::Sender<OsEvent> {
    channel().0.clone()
}

pub fn app_info() -> AppInfo {
    AppInfo::new(CHANNEL, env!("CARGO_PKG_VERSION"))
}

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

struct Ctl {
    tx: async_channel::Sender<OsEvent>,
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

fn text(key: &str, args: &[(&str, String)]) -> String {
    let a = args.iter().fold(Args::new(), |a, (k, v)| a.set(k, v));
    I18n::new(locale_from_env()).text(key, &a)
}

fn inform(key: &str) {
    crate::os::inform("Orrery", &text(key, &[]));
}

fn keep(guard: Guard) {
    if let Ok(mut g) = held().lock() {
        *g = Some(guard);
    }
}

fn legacy() -> bool {
    tauri_compat::enabled() && tauri_compat::legacy_running()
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
                inform("instance.legacy");
                return Boot::Exit;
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
            let ask = |h: &HelloReply| crate::os::ask("Orrery", &text("instance.switchAsk", &[("other", product_name(&h.channel).to_owned())]));
            match core_instance::second_instance(&peer, &app_info(), &opened, legacy(), &ask) {
                Second::Done => Boot::Exit,
                Second::Proceed(guard) => {
                    keep(guard);
                    Boot::Run
                }
                Second::Declined => {
                    inform("instance.notQuit");
                    Boot::Exit
                }
                Second::NotResponding => {
                    inform("instance.notResponding");
                    Boot::Exit
                }
                Second::LegacyRunning => {
                    inform("instance.legacy");
                    Boot::Exit
                }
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
        tauri_compat::hold(sender());
    }
}

pub fn release() {
    tauri_compat::release();
    if let Ok(mut g) = held().lock() {
        g.take();
    }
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
        assert_eq!(app_info().channel, CHANNEL);
        assert_eq!(app_info().version, env!("CARGO_PKG_VERSION"));
        assert_eq!(product_name("preview"), "Orrery Preview");
        assert_eq!(product_name("stable"), "Orrery");
        assert!(data_dir().is_absolute());
    }

    #[test]
    fn ctl_handler_forwards_events() {
        let (tx, rx) = async_channel::unbounded();
        let ctl = Ctl { tx };
        ctl.show();
        ctl.link("orrery://session/m/1");
        assert!(ctl.quit("channel-switch", Duration::from_secs(1)));
        assert_eq!(rx.try_recv().unwrap(), OsEvent::ShowMain);
        assert_eq!(rx.try_recv().unwrap(), OsEvent::OpenSession { machine: "m".into(), id: "1".into() });
        assert_eq!(rx.try_recv().unwrap(), OsEvent::Quit);
    }

    #[test]
    fn instance_texts_exist_in_both_locales() {
        for key in ["instance.switchAsk", "instance.notQuit", "instance.notResponding", "instance.legacy"] {
            for locale in [ui_base::i18n::Locale::En, ui_base::i18n::Locale::Vi] {
                let t = I18n::new(locale).text(key, &Args::new().set("other", "Orrery Preview"));
                assert!(!t.is_empty() && t != key, "{key} {locale:?}");
            }
        }
    }
}
