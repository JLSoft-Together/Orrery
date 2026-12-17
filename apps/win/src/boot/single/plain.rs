use std::sync::{Arc, Mutex};
use std::time::Duration;

use core_instance::{AppInfo, Guard, Handler, Outcome, Second};

use super::*;

fn held() -> &'static Mutex<Option<Guard>> {
    static G: Mutex<Option<Guard>> = Mutex::new(None);
    &G
}

fn app_info() -> AppInfo {
    AppInfo::new(channel_id(), VERSION)
}

pub struct Ctl {
    pub tx: async_channel::Sender<OsEvent>,
}

impl Handler for Ctl {
    fn quit(&self, _reason: &str, _timeout: Duration) -> bool {
        self.tx.try_send(OsEvent::Quit).is_ok()
    }

    fn link(&self, url: &str) {
        if let Some(ev) = event_for_link(url) {
            let _ = self.tx.try_send(ev);
        }
    }

    fn show(&self) {
        let _ = self.tx.try_send(OsEvent::ShowMain);
    }
}

#[cfg(feature = "e2e")]
pub fn deliver(url: &str) {
    if let Some(ev) = event_for_link(url) {
        let _ = sender().try_send(ev);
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

pub fn request_quit() {
    let _ = sender().try_send(OsEvent::Quit);
}

pub fn release() {
    tauri_compat::release();
    if let Ok(mut g) = held().lock() {
        g.take();
    }
}
