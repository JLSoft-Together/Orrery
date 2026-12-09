use ui_base::i18n::{Args, Catalog, Locale, Platform};

fn cat() -> Catalog {
    Catalog::from_json(
        &[r#"{"host.tray.login.mac":"Open at login","host.tray.login.win":"Start with Windows","host.tray.quit":"Quit","host.move.n":"Move {n} item | Move {n} items"}"#],
        &[r#"{"host.tray.login.mac":"Mở khi đăng nhập","host.tray.quit":"Thoát"}"#],
    )
    .unwrap()
}

#[test]
fn platform_key_wins_then_falls_back() {
    let c = cat();
    let a = Args::new();
    assert_eq!(c.try_t_for(Locale::En, Platform::Mac, "host.tray.login", &a).unwrap(), "Open at login");
    assert_eq!(c.try_t_for(Locale::En, Platform::Win, "host.tray.login", &a).unwrap(), "Start with Windows");
    assert_eq!(c.try_t_for(Locale::Vi, Platform::Win, "host.tray.login", &a).unwrap(), "Start with Windows");
    assert_eq!(c.try_t_for(Locale::Vi, Platform::Mac, "host.tray.login", &a).unwrap(), "Mở khi đăng nhập");
    assert_eq!(c.try_t_for(Locale::Vi, Platform::Other, "host.tray.quit", &a).unwrap(), "Thoát");
    assert!(c.try_t_for(Locale::En, Platform::Other, "host.tray.login", &a).is_err());
}

#[test]
fn plural_and_missing_work_through_host() {
    let c = cat();
    let one = Args::new().plural(1);
    let many = Args::new().plural(3);
    assert_eq!(c.try_t_for(Locale::En, Platform::Mac, "host.move.n", &one).unwrap(), "Move 1 item");
    assert_eq!(c.try_t_for(Locale::En, Platform::Mac, "host.move.n", &many).unwrap(), "Move 3 items");
    assert_eq!(ui_base::i18n::host_text(Locale::En, "host.nope"), "host.nope");
}
