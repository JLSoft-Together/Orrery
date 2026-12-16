use host_core::strings::{strings_for, Strings};
use ui_base::i18n::{global, Catalog, Locale, Platform};

fn host_keys(c: &Catalog, l: Locale) -> Vec<String> {
    let mut v: Vec<String> = c.keys(l).filter(|k| k.starts_with("host.")).map(str::to_owned).collect();
    v.sort();
    v
}

#[test]
fn every_host_key_exists_in_both_locales() {
    let c = global::catalog();
    let en = host_keys(c, Locale::En);
    let vi = host_keys(c, Locale::Vi);
    let strip = |v: &[String]| -> Vec<String> { v.iter().map(|k| k.trim_end_matches(".mac").trim_end_matches(".win").to_owned()).collect() };
    let (mut a, mut b) = (strip(&en), strip(&vi));
    a.sort();
    a.dedup();
    b.sort();
    b.dedup();
    assert_eq!(a, b);
    assert!(a.len() > 80);
}

#[test]
fn login_label_follows_platform() {
    let c = global::catalog();
    let args = ui_base::i18n::Args::new();
    assert_eq!(c.try_t_for(Locale::En, Platform::Mac, "host.tray.login", &args).unwrap(), "Open at login");
    assert_eq!(c.try_t_for(Locale::En, Platform::Win, "host.tray.login", &args).unwrap(), "Start with Windows");
    assert_eq!(c.try_t_for(Locale::Vi, Platform::Mac, "host.tray.login", &args).unwrap(), "Mở khi đăng nhập");
    assert_eq!(c.try_t_for(Locale::Vi, Platform::Win, "host.tray.login", &args).unwrap(), "Chạy cùng Windows");
}

fn check(s: &Strings, en: bool) {
    assert_eq!(s.app_name, "Orrery");
    assert_eq!(s.tray_waiting, if en { "Waiting for you ({n})" } else { "Chờ chủ nhân ({n})" });
    assert_eq!(s.tray_tooltip, if en { "{n} waiting for you" } else { "{n} session chờ chủ nhân" });
    assert!(s.port_in_use.contains("{port}"));
    assert!(s.start_failed.contains("{reason}"));
    assert_eq!(s.tray_quit, if en { "Quit" } else { "Thoát" });
    assert_eq!(s.move_later, if en { "Not now" } else { "Để sau" });
    assert_eq!(s.menu_close, if en { "Close Window" } else { "Đóng cửa sổ" });
    let login = if cfg!(target_os = "macos") { if en { "Open at login" } else { "Mở khi đăng nhập" } } else if en { "Start with Windows" } else { "Chạy cùng Windows" };
    assert_eq!(s.tray_login, login);
}

#[test]
fn strings_match_the_old_tables() {
    check(strings_for(Locale::En), true);
    check(strings_for(Locale::Vi), false);
    assert_eq!(host_core::strings::strings("en").tray_open, "Open dashboard");
    assert_eq!(host_core::strings::strings("xx").tray_open, "Mở dashboard");
}
