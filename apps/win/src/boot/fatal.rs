use std::net::TcpListener;
use std::time::{Duration, Instant};

use ui_base::i18n::{Args, Locale, host_t};

use crate::ui::i18n::locale_from_env;

pub fn port_message(locale: Locale, port: u16) -> String {
    host_t(locale, "host.error.portInUse", &Args::new().set("port", port.to_string()))
}

pub fn start_message(locale: Locale, reason: &str) -> String {
    host_t(locale, "host.error.startFailed", &Args::new().set("reason", reason))
}

pub fn port_free(port: u16) -> bool {
    TcpListener::bind(("127.0.0.1", port)).is_ok()
}

pub const PORT_GRACE: Duration = Duration::from_millis(500);
pub const PORT_WAIT: Duration = Duration::from_secs(10);
const PORT_POLL: Duration = Duration::from_millis(100);

pub fn port_wait(just_closed: bool) -> Duration {
    if just_closed { PORT_WAIT } else { PORT_GRACE }
}

pub fn port_frees(port: u16, wait: Duration) -> bool {
    let until = Instant::now() + wait;
    while !port_free(port) {
        if Instant::now() >= until {
            return false;
        }
        std::thread::sleep(PORT_POLL);
    }
    true
}

pub fn fail(message: &str) -> ! {
    super::log::line(message);
    crate::os::inform("Orrery", message);
    std::process::exit(1)
}

pub fn fail_port(port: u16) -> ! {
    fail(&port_message(locale_from_env(), port))
}

pub fn fail_start(reason: &str) -> ! {
    fail(&start_message(locale_from_env(), reason))
}
