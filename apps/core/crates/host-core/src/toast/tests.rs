use std::sync::atomic::Ordering;
use std::sync::Arc;

use serde_json::json;

use super::*;
use crate::core::ShellKind;
use crate::testing::{lock, temp_core, FakeUi, FakeWorkspace};
use crate::ui::Attention;

fn full() -> Value {
    json!({ "type": "toast.show", "tag": "abc", "title": "T <1>", "body": "B & 'q'", "url": "agent-monitor://focus?k=a&t=b", "open": "Open", "dismiss": "Dismiss", "persistent": true })
}

#[test]
fn the_tag_is_the_collector_sha1_prefix() {
    assert_eq!(tag_of("test"), "a94a8fe5ccb19ba6");
    assert_eq!(tag_of("waiting:t1").len(), 16);
}

#[test]
fn a_full_toast_parses_like_serve_toast_ts() {
    let t = parse_full(&full()).unwrap();
    assert_eq!((t.tag.as_str(), t.persistent, t.snooze.clone()), ("abc", true, None));
    let mut with = full();
    with["snoozeUrl"] = json!("agent-monitor://snooze?k=a&t=b&m=30");
    with["snoozeLabel"] = json!("Snooze 30 min");
    assert_eq!(parse_full(&with).unwrap().snooze, Some(("agent-monitor://snooze?k=a&t=b&m=30".into(), "Snooze 30 min".into())));
    let mut only_url = full();
    only_url["snoozeUrl"] = json!("x");
    assert_eq!(parse_full(&only_url).unwrap().snooze, None);
    for (k, v) in [("tag", json!("")), ("tag", json!("x".repeat(201))), ("persistent", json!("yes")), ("body", json!(5)), ("open", json!("o".repeat(201))), ("snoozeLabel", json!(1)), ("type", json!("toast.hide"))] {
        let mut bad = full();
        bad[k] = v;
        assert_eq!(parse_full(&bad), None, "{k}");
    }
    let mut short = full();
    short.as_object_mut().unwrap().remove("body");
    assert_eq!(parse_full(&short), None);
}

#[test]
fn the_xml_matches_the_powershell_toast() {
    let mut t = parse_full(&full()).unwrap();
    assert_eq!(
        xml(&t),
        "<toast scenario='reminder' activationType='protocol' launch='agent-monitor://focus?k=a&amp;t=b'><visual><binding template='ToastGeneric'><text>T &lt;1&gt;</text><text>B &amp; &apos;q&apos;</text></binding></visual><actions><action content='Open' arguments='agent-monitor://focus?k=a&amp;t=b' activationType='protocol'/><action content='Dismiss' arguments='dismiss' activationType='system'/></actions></toast>"
    );
    t.persistent = false;
    t.snooze = Some(("agent-monitor://snooze?m=30".into(), "Later".into()));
    t.answers = (0..5).map(|i| Answer { label: format!("A{i}"), url: format!("agent-monitor://menu?i={i}") }).collect();
    let x = xml(&t);
    assert!(x.starts_with("<toast activationType='protocol'"));
    assert!(x.contains("<actions><action content='A0' arguments='agent-monitor://menu?i=0' activationType='protocol'/><action content='A1'"));
    assert!(x.contains("A2") && !x.contains("A3"));
    assert!(x.contains("<action content='Later' arguments='agent-monitor://snooze?m=30' activationType='protocol'/><action content='Dismiss'"));
}

#[test]
fn the_notice_carries_answers_then_open_then_snooze() {
    let mut t = parse_full(&full()).unwrap();
    t.snooze = Some((String::new(), "Later".into()));
    t.answers = vec![Answer { label: "1. Yes".into(), url: "agent-monitor://menu?i=0".into() }];
    let n = notice_of(&t);
    assert_eq!(n.tag.as_deref(), Some("abc"));
    assert_eq!(n.link.as_deref(), Some("agent-monitor://focus?k=a&t=b"));
    assert_eq!(n.actions.iter().map(|a| a.id.as_str()).collect::<Vec<_>>(), vec!["agent-monitor://menu?i=0", "agent-monitor://focus?k=a&t=b"]);
    assert!(n.persistent);
    assert_eq!(n.dismiss.as_deref(), Some("Dismiss"));
}

#[test]
#[cfg(windows)]
fn dev_builds_borrow_the_powershell_app_id() {
    let dev = Path::new("F:\\r\\apps\\shell\\target\\debug");
    assert_eq!(app_id("dev.ccm.monitor", Some(dev)), POWERSHELL_APP_ID);
    assert_eq!(app_id("dev.ccm.monitor", Some(Path::new("/r/target/release"))), POWERSHELL_APP_ID);
    assert_eq!(app_id("dev.ccm.monitor", Some(Path::new("C:\\Program Files\\Orrery"))), "dev.ccm.monitor");
    assert_eq!(app_id("dev.ccm.monitor", None), POWERSHELL_APP_ID);
}

#[test]
fn a_new_toast_bounces_only_when_the_window_is_not_focused_and_focus_stops_it() {
    let (core, dir) = temp_core("attention");
    let ui = Arc::new(FakeUi::new().with_main(true));
    core.attach(ui.clone(), ShellKind::Page(Arc::new(FakeWorkspace::new())));
    crate::attention::handle(&core, &json!({"type": "toast.show", "tag": "t1", "persistent": false}));
    ui.focused.store(true, Ordering::SeqCst);
    crate::attention::handle(&core, &json!({"type": "toast.show", "tag": "t2", "persistent": false}));
    crate::attention::settle(&core);
    crate::attention::clear(&core);
    assert_eq!(*lock(&ui.attentions), vec![Attention::Critical, Attention::Stop]);
    let _ = std::fs::remove_dir_all(dir);
}
