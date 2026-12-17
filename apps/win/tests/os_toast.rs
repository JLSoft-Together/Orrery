use orrery_win::os::agent_link::{AGENT_COMMAND_KEY, Build, agent_values, should_write};
use orrery_win::os::{Flash, badge_label, overlay_count, payload_text, should_flash, toast_xml};
use orrery_win::vm::machines::SessionRef;
use orrery_win::vm::notify::Notification;

fn note(title: &str, body: &str, actions: Vec<(String, String)>) -> Notification {
    Notification {
        id: "session:local/t1".into(),
        thread: "project:p".into(),
        title: title.into(),
        body: body.into(),
        session: SessionRef::new("local", "t1"),
        security: false,
        open_label: "Open".into(),
        actions,
        reply: None,
    }
}

#[test]
fn toast_xml_masks_secrets_and_caps_text_at_120() {
    let secret = format!("sk-{}", "Ab3dE6gH9j".repeat(5));
    let xml = toast_xml(&note("p: t", &format!("Waiting: {secret} {}", "z ".repeat(200)), Vec::new()));
    assert!(!xml.contains(&secret));
    let body = xml.split("<text>").nth(2).and_then(|s| s.split("</text>").next()).unwrap_or_default();
    assert!(body.chars().count() <= 120);
    assert_eq!(payload_text(&"a b ".repeat(100)).chars().count(), 120);
}

#[test]
fn toast_actions_map_to_their_links_without_activating_the_window() {
    let menu = "agent-monitor://menu?k=a&p=p&s=s".to_owned();
    let snooze = "agent-monitor://snooze?id=t1".to_owned();
    let xml = toast_xml(&note("t", "b", vec![("Yes".into(), menu.clone()), ("Snooze".into(), snooze.clone())]));
    assert!(xml.contains("arguments=\"agent-monitor://menu?k=a&amp;p=p&amp;s=s\" activationType=\"protocol\""));
    assert!(xml.contains("arguments=\"agent-monitor://snooze?id=t1\" activationType=\"protocol\""));
    assert!(!xml.contains("content=\"Open\""));
    for url in [&menu, &snooze] {
        assert_eq!(orrery_win::os::deeplink::link_event(url), None);
    }
}

#[test]
fn badge_follows_waiting_count_and_flash_only_in_background() {
    assert_eq!([0, 1, 9, 10, 40].map(|n| badge_label(overlay_count(n, false))), ["", "1", "9", "9+", "9+"]);
    assert_eq!(badge_label(overlay_count(0, true)), "1");
    assert!(should_flash(Flash::UntilFocus, false) && !should_flash(Flash::UntilFocus, true));
    assert!(should_flash(Flash::Stop, true));
}

#[test]
fn agent_monitor_registration_decision_per_build() {
    let old = Some("\"C:\\gone\\o.exe\" \"%1\"");
    assert!(should_write(Build::Stable, None, old, |_| true));
    assert!(should_write(Build::Preview, None, None, |_| true));
    assert!(should_write(Build::Preview, None, old, |_| false));
    assert!(!should_write(Build::Preview, None, old, |_| true));
    assert!(!should_write(Build::Dev, None, None, |_| false));
    let v = agent_values("C:\\Orrery\\o.exe").expect("values");
    assert!(v.iter().any(|r| r.key == AGENT_COMMAND_KEY && r.value == "\"C:\\Orrery\\o.exe\" \"%1\""));
}
