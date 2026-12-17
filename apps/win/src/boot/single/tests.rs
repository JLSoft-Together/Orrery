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
    assert_eq!(event_for_link("orrery://session/m/1"), Some(OsEvent::OpenSession { machine: "m".into(), id: "1".into() }));
    assert_eq!(event_for_link("agent-monitor://focus?k=a"), Some(OsEvent::ShowMain));
    assert_eq!(event_for_link("agent-monitor://menu?x=1"), None);
    assert_eq!(event_for_link("agent-monitor://snooze?id=a"), None);
}

#[test]
fn channel_and_product_names() {
    assert_eq!(product_name("preview"), "Orrery Preview");
    assert_eq!(product_name("stable"), "Orrery");
    assert!(data_dir().is_absolute());
    assert_eq!(channel_for(true, "stable"), "dev");
    assert_eq!((channel_for(false, "stable"), channel_for(false, "preview")), ("stable", "preview"));
}

#[cfg(feature = "host")]
#[test]
fn ctl_events_map_to_os_events() {
    use host_core::facade::CtlEvent;
    assert_eq!(backend::event_for_ctl(CtlEvent::Show), Some(OsEvent::ShowMain));
    assert_eq!(backend::event_for_ctl(CtlEvent::Link("orrery://session/m/1".into())), Some(OsEvent::OpenSession { machine: "m".into(), id: "1".into() }));
    assert_eq!(backend::event_for_ctl(CtlEvent::Link("agent-monitor://focus?k=a".into())), Some(OsEvent::ShowMain));
    assert_eq!(backend::event_for_ctl(CtlEvent::Link("agent-monitor://snooze?id=a".into())), None);
    assert_eq!(backend::event_for_ctl(CtlEvent::Quit), Some(OsEvent::Quit));
}

#[cfg(feature = "host")]
#[test]
fn quit_request_without_a_core_quits_at_once() {
    let (tx, rx) = async_channel::unbounded();
    backend::quit_request(None, tx);
    assert_eq!(rx.try_recv().unwrap(), OsEvent::Quit);
    assert!(rx.try_recv().is_err());
}

#[cfg(feature = "host")]
#[test]
fn a_second_open_is_shown_and_may_quit_before_the_core_is_ready() {
    use host_core::facade::CtlEvent;
    let slot = crate::vm::core_source::CoreSlot::new();
    while events().try_recv().is_ok() {}
    backend::slot_sink(&slot)(CtlEvent::Show);
    assert_eq!(events().try_recv(), Ok(OsEvent::ShowMain));
    assert!(backend::quit_ask(&slot)(std::time::Duration::from_millis(1)));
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
