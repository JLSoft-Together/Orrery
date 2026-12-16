use std::sync::OnceLock;

use ui_base::i18n::{host_t, Args, Locale};

pub struct Strings {
    pub app_name: &'static str,
    pub tray_open: &'static str,
    pub tray_compact: &'static str,
    pub tray_login: &'static str,
    pub tray_logs: &'static str,
    pub tray_quit: &'static str,
    pub tray_waiting: &'static str,
    pub tray_tooltip: &'static str,
    pub tray_tip_running: &'static str,
    pub tray_tip_error: &'static str,
    pub hidden_notice: &'static str,
    pub link_bad_folder: &'static str,
    pub link_failed: &'static str,
    pub link_live: &'static str,
    pub port_in_use: &'static str,
    pub start_failed: &'static str,
    pub tokens_lost: &'static str,
    #[cfg_attr(not(target_os = "macos"), allow(dead_code))]
    pub menu_edit: &'static str,
    #[cfg_attr(not(target_os = "macos"), allow(dead_code))]
    pub menu_window: &'static str,
    #[cfg_attr(not(target_os = "macos"), allow(dead_code))]
    pub menu_close: &'static str,
    #[cfg_attr(not(target_os = "macos"), allow(dead_code))]
    pub move_title: &'static str,
    #[cfg_attr(not(target_os = "macos"), allow(dead_code))]
    pub move_detail: &'static str,
    #[cfg_attr(not(target_os = "macos"), allow(dead_code))]
    pub move_confirm: &'static str,
    #[cfg_attr(not(target_os = "macos"), allow(dead_code))]
    pub move_later: &'static str,
}

fn leak(s: String) -> &'static str {
    Box::leak(s.into_boxed_str())
}

fn plain(locale: Locale, key: &str) -> &'static str {
    leak(host_t(locale, key, &Args::new()))
}

fn template(locale: Locale, key: &str, names: &[&str]) -> &'static str {
    let args = names.iter().fold(Args::new(), |a, n| a.set(n, format!("{{{n}}}")));
    leak(host_t(locale, key, &args))
}

fn build(locale: Locale) -> Strings {
    let p = |key: &str| plain(locale, key);
    Strings {
        app_name: p("host.app.name"),
        tray_open: p("host.tray.open"),
        tray_compact: p("host.tray.compact"),
        tray_login: p("host.tray.login"),
        tray_logs: p("host.tray.logs"),
        tray_quit: p("host.tray.quit"),
        tray_waiting: template(locale, "host.tray.waiting", &["n"]),
        tray_tooltip: template(locale, "host.tray.tooltip", &["n"]),
        tray_tip_running: template(locale, "host.tray.tip.running", &["n"]),
        tray_tip_error: template(locale, "host.tray.tip.error", &["n"]),
        hidden_notice: p("host.notice.hidden"),
        link_bad_folder: p("host.link.badFolder"),
        link_failed: p("host.link.failed"),
        link_live: p("host.link.live"),
        port_in_use: template(locale, "host.error.portInUse", &["port"]),
        start_failed: template(locale, "host.error.startFailed", &["reason"]),
        tokens_lost: p("host.notice.tokensLost"),
        menu_edit: p("host.menu.edit"),
        menu_window: p("host.menu.window"),
        menu_close: p("host.menu.close"),
        move_title: p("host.move.title"),
        move_detail: p("host.move.detail"),
        move_confirm: p("host.move.confirm"),
        move_later: p("host.move.later"),
    }
}

pub fn strings_for(locale: Locale) -> &'static Strings {
    static EN: OnceLock<Strings> = OnceLock::new();
    static VI: OnceLock<Strings> = OnceLock::new();
    match locale {
        Locale::En => EN.get_or_init(|| build(Locale::En)),
        Locale::Vi => VI.get_or_init(|| build(Locale::Vi)),
    }
}

pub fn strings(locale: &str) -> &'static Strings {
    strings_for(if locale == "en" { Locale::En } else { Locale::Vi })
}
