use std::sync::Arc;

use core_instance::compat::{HIDDEN_ARG, RELEASE_ID, TauriNames, filter_args, tauri_names};

use super::single::{is_link, no_single};
use crate::os::OsEvent;
use crate::vm::core_env;

pub fn enabled_for(release: bool, no_single: bool) -> bool {
    release && !no_single
}

pub fn enabled() -> bool {
    enabled_for(core_env::current() == core_env::Identity::Real, no_single())
}

pub fn names() -> TauriNames {
    tauri_names(RELEASE_ID)
}

pub type OnLink = Arc<dyn Fn(&str) + Send + Sync>;

pub fn links_in(args: &[String]) -> Vec<String> {
    filter_args(args, &is_link).into_iter().filter(|a| a != HIDDEN_ARG).collect()
}

pub fn event_for(args: &[String]) -> Option<OsEvent> {
    let kept = filter_args(args, &is_link);
    let links: Vec<&String> = kept.iter().filter(|a| *a != HIDDEN_ARG).collect();
    if !links.is_empty() {
        return links.iter().find_map(|u| crate::os::deeplink::link_event(u));
    }
    if kept.is_empty() { Some(OsEvent::ShowMain) } else { None }
}

#[cfg(windows)]
mod imp {
    use std::sync::{Arc, Mutex};

    use core_instance::compat::Inbox;
    use core_instance::compat::windows::{Hold, Holder, hold as hold_plugin, legacy_alive};

    use crate::os::OsEvent;

    fn slot() -> &'static Mutex<Option<Holder>> {
        static S: Mutex<Option<Holder>> = Mutex::new(None);
        &S
    }

    pub fn legacy_running() -> bool {
        legacy_alive(&super::names())
    }

    pub fn hold(tx: async_channel::Sender<OsEvent>, on_link: super::OnLink) {
        let sink = move |args: Vec<String>| {
            super::links_in(&args).iter().for_each(|url| on_link(url));
            if let Some(ev) = super::event_for(&args) {
                let _ = tx.try_send(ev);
            }
        };
        let inbox = Arc::new(Inbox::new(Box::new(super::is_link), Box::new(sink)));
        match hold_plugin(&super::names(), inbox) {
            Ok(Hold::Held(h)) => {
                if let Ok(mut s) = slot().lock() {
                    *s = Some(h);
                }
            }
            Ok(Hold::LegacyRunning) => eprintln!("orrery-win: Tauri 4.x single-instance mutex already held"),
            Err(e) => eprintln!("orrery-win: Tauri compat: {e}"),
        }
    }

    pub fn release() {
        if let Ok(mut s) = slot().lock() {
            s.take();
        }
    }
}

#[cfg(not(windows))]
mod imp {
    use crate::os::OsEvent;

    pub fn legacy_running() -> bool {
        false
    }

    pub fn hold(_tx: async_channel::Sender<OsEvent>, _on_link: super::OnLink) {}

    pub fn release() {}
}

pub use imp::{hold, legacy_running, release};

#[cfg(test)]
mod tests {
    use super::*;
    use core_instance::compat::{PACKET_MAX, WM_COPYDATA_NUL, decode_win, encode_win};

    fn s(v: &[&str]) -> Vec<String> {
        v.iter().map(|x| x.to_string()).collect()
    }

    #[test]
    fn plugin_names_for_release_identifier() {
        let n = names();
        assert_eq!(n.mutex, "dev.ccm.monitor-sim");
        assert_eq!(n.class, "dev.ccm.monitor-sic");
        assert_eq!(n.window, "dev.ccm.monitor-siw");
        assert_eq!(WM_COPYDATA_NUL, 1543);
        assert_ne!(n.mutex, tauri_names("dev.ccm.orrery.shell").mutex);
    }

    #[test]
    fn copydata_matches_plugin_format() {
        let argv = s(&["C:\\Users\\a\\AppData\\Local\\Orrery\\Orrery.exe", "orrery://session/m/1"]);
        let bytes = encode_win("C:\\Users\\a", &argv);
        let mut expected = b"C:\\Users\\a".to_vec();
        for a in &argv {
            expected.push(0);
            expected.extend_from_slice(a.as_bytes());
        }
        assert_eq!(bytes, expected);
        let (cwd, args) = decode_win(&bytes).unwrap();
        assert_eq!(cwd, "C:\\Users\\a");
        assert_eq!(event_for(&args), Some(OsEvent::OpenSession { machine: "m".into(), id: "1".into() }));
        assert_eq!(decode_win(&vec![b'a'; PACKET_MAX + 1]), None);
        assert_eq!(decode_win(b"no-nul"), None);
    }

    #[test]
    fn args_filter_maps_to_events() {
        assert_eq!(event_for(&s(&["C:\\o.exe"])), Some(OsEvent::ShowMain));
        assert_eq!(event_for(&s(&["C:\\o.exe", "--hidden"])), None);
        assert_eq!(event_for(&s(&["C:\\o.exe", "--inspect=9229", "http://evil"])), Some(OsEvent::ShowMain));
        assert_eq!(event_for(&s(&["--hidden", "orrery://session/m/2"])), Some(OsEvent::OpenSession { machine: "m".into(), id: "2".into() }));
    }

    #[test]
    fn links_in_keeps_only_valid_links() {
        assert_eq!(links_in(&s(&["C:\\o.exe", "--hidden", "orrery://session/m/1", "http://evil", "--inspect=1"])), s(&["orrery://session/m/1"]));
        assert!(links_in(&s(&["C:\\o.exe"])).is_empty());
    }

    #[test]
    fn compat_only_in_release_without_e2e_flag() {
        assert!(enabled_for(true, false));
        assert!(!enabled_for(false, false));
        assert!(!enabled_for(true, true));
        assert!(!legacy_running() || cfg!(windows));
    }
}
