#![cfg(feature = "host")]

use std::time::{Duration, Instant};

use host_core::strings::strings_for;
use host_core::tray_state::Variant;
use host_core::tray_waiting::{Row, Waiting};
use orrery_win::os::OsEvent;
use orrery_win::os::tray::{Labels, Poll, TrayModel};
use orrery_win::os::tray_icons;
use orrery_win::os::tray_menu::{IconState, MenuItemModel, event_of};
use ui_base::i18n::Locale;

fn waiting(total: usize, running: usize, errors: usize) -> Waiting {
    let rows = (0..total.min(8)).map(|i| Row { id: format!("t{i}"), agent: "claude".into(), project: format!("p{i}"), question: "Run?".into() }).collect();
    Waiting { total, running, errors, rows }
}

fn event_for(view: &orrery_win::os::tray_menu::TrayView, id: &str) -> Option<OsEvent> {
    view.items
        .iter()
        .find(|i| match i {
            MenuItemModel::Header { id: x, .. } | MenuItemModel::Entry { id: x, .. } | MenuItemModel::Check { id: x, .. } => x == id,
            MenuItemModel::Separator => false,
        })
        .and_then(event_of)
}

#[test]
fn labels_match_the_host_core_catalog_strings() {
    for locale in [Locale::En, Locale::Vi] {
        let l = Labels::for_locale(locale);
        let s = strings_for(locale);
        assert_eq!(
            (l.open.as_str(), l.compact.as_str(), l.logs.as_str(), l.quit.as_str(), l.waiting_header.as_str(), l.tip_running.as_str(), l.tip_error.as_str()),
            (s.tray_open, s.tray_compact, s.tray_logs, s.tray_quit, s.tray_waiting, s.tray_tip_running, s.tray_tip_error)
        );
    }
}

#[test]
fn tray_flow_icon_menu_gate_and_events() {
    let mut m = TrayModel::new(Labels::for_locale(Locale::En), Variant::Dark, 1.0);
    m.set_login(Some(false));
    let t0 = Instant::now();
    let Poll::Apply(idle) = m.poll(t0) else { panic!() };
    assert_eq!(idle.icon.state, IconState::Idle);
    assert_eq!(event_for(&idle, "compact"), Some(OsEvent::OpenCompact));
    assert_eq!(event_for(&idle, "login"), Some(OsEvent::SetLogin(true)));
    assert_eq!(event_for(&idle, "quit"), Some(OsEvent::QuitRequest));

    m.set_waiting(waiting(2, 1, 0));
    assert_eq!(m.poll(t0 + Duration::from_millis(200)), Poll::Wait(Duration::from_millis(800)));
    m.release();
    let Poll::Apply(needs) = m.poll(t0 + Duration::from_secs(1)) else { panic!() };
    assert_eq!(needs.icon.state, IconState::Needs);
    assert_eq!(event_for(&needs, "wait:t1"), Some(OsEvent::OpenSession { machine: String::new(), id: "t1".into() }));
    assert!(!tray_icons::bytes(needs.icon).is_empty());
}

#[test]
fn every_icon_state_has_distinct_pixels_for_each_theme() {
    for theme in [orrery_win::os::tray_menu::IconTheme::Light, orrery_win::os::tray_menu::IconTheme::Dark] {
        let mut seen = std::collections::HashSet::new();
        for state in [IconState::Idle, IconState::Running, IconState::Needs, IconState::Error] {
            seen.insert(tray_icons::bytes(orrery_win::os::tray_menu::TrayIcon { state, theme, size: 24 }));
        }
        assert_eq!(seen.len(), 4);
    }
}
