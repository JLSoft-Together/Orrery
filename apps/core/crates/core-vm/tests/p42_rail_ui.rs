use core_vm::derive::rail_live::AttnKind;
use core_vm::derive::rail_ui::collapse::{is_rail_toggle_key, KeyEvent};
use core_vm::derive::rail_ui::snooze::{load_saved, saved_json, RailSnooze, SinceNow};

const NOW: f64 = 1_790_000_000_000.0;

fn snooze_at(s: &mut RailSnooze, key: &str, kind: AttnKind, minutes: f64, since: Option<f64>) -> (f64, core_vm::derive::rail_ui::snooze::SnoozeUndo) {
    s.snooze(key, kind, minutes, NOW, since)
}

#[test]
fn snooze_round_trips_through_saved_json_and_prunes_expired() {
    let mut s = RailSnooze::default();
    snooze_at(&mut s, "p1", AttnKind::Question, 15.0, Some(7.0));
    let json = saved_json(s.saved());
    let back = RailSnooze::from_saved(load_saved(Some(&json), NOW));
    assert!(back.is_snoozed("p1", NOW));
    assert_eq!(back.saved().since.get("p1"), Some(&7.0));
    let raw = format!(r#"{{"until":{{"old":{},"live":{}}},"since":{{"old":1,"live":2}}}}"#, NOW - 1000.0, NOW + 60_000.0);
    let loaded = RailSnooze::from_saved(load_saved(Some(&raw), NOW));
    assert!(!loaded.is_snoozed("old", NOW));
    assert!(loaded.is_snoozed("live", NOW));
    assert_eq!(loaded.saved().since.keys().collect::<Vec<_>>(), ["live"]);
}

#[test]
fn snooze_ignores_corrupt_storage() {
    for raw in [None, Some("{nope"), Some("[]"), Some("null"), Some("\"x\"")] {
        assert!(!RailSnooze::from_saved(load_saved(raw, NOW)).is_snoozed("x", NOW));
    }
}

#[test]
fn snooze_releases_when_the_wait_changed() {
    let mut s = RailSnooze::default();
    snooze_at(&mut s, "p1", AttnKind::Question, 60.0, Some(100.0));
    assert!(!s.release_changed(&|_| SinceNow::At(100.0)));
    assert!(!s.release_changed(&|_| SinceNow::Unknown));
    assert!(s.is_snoozed("p1", NOW));
    assert!(s.release_changed(&|_| SinceNow::At(200.0)));
    assert!(!s.is_snoozed("p1", NOW));
    snooze_at(&mut s, "p2", AttnKind::Question, 15.0, Some(100.0));
    assert!(s.release_changed(&|_| SinceNow::Gone));
    assert!(!s.is_snoozed("p2", NOW));
}

#[test]
fn snooze_without_since_stays_and_undo_restores_the_earlier_one() {
    let mut s = RailSnooze::default();
    snooze_at(&mut s, "p1", AttnKind::Question, 15.0, None);
    assert!(!s.release_changed(&|_| SinceNow::At(999.0)));
    let first_until = s.saved().until.get("p1").copied();
    let (_, undo) = snooze_at(&mut s, "p1", AttnKind::Question, 60.0, None);
    assert_ne!(s.saved().until.get("p1").copied(), first_until);
    s.undo(&undo, NOW);
    assert_eq!(s.saved().until.get("p1").copied(), first_until);
    assert!(s.clear("p1"));
    assert!(!s.is_snoozed("p1", NOW));
    assert!(!s.clear("p1"));
    let (_, fresh) = snooze_at(&mut s, "p9", AttnKind::Error, 5.0, None);
    s.undo(&fresh, NOW);
    assert!(!s.is_snoozed("p9", NOW));
}

#[test]
fn snooze_caps_errors_at_15_and_questions_at_60_and_can_forget_or_reset() {
    let mut s = RailSnooze::default();
    assert_eq!(snooze_at(&mut s, "e", AttnKind::Error, 60.0, None).0, 15.0);
    assert_eq!(snooze_at(&mut s, "q", AttnKind::Question, 60.0, None).0, 60.0);
    assert!(s.forget(&|k| k == "q", NOW));
    assert!(!s.is_snoozed("e", NOW) && s.is_snoozed("q", NOW));
    assert!(!s.forget(&|_| true, NOW));
    s.reset();
    assert!(!s.is_snoozed("q", NOW));
}

#[test]
fn rail_toggle_key_follows_the_platform() {
    let key = |ctrl: bool, meta: bool, shift: bool, alt: bool, code: &str, kind: &str, composing: bool| KeyEvent {
        kind: kind.into(),
        code: code.into(),
        ctrl_key: ctrl,
        meta_key: meta,
        shift_key: shift,
        alt_key: alt,
        is_composing: composing,
    };
    assert!(is_rail_toggle_key(&key(true, false, true, false, "KeyB", "keydown", false), false));
    assert!(!is_rail_toggle_key(&key(false, true, true, false, "KeyB", "keydown", false), false));
    assert!(is_rail_toggle_key(&key(false, true, true, false, "KeyB", "keydown", false), true));
    assert!(!is_rail_toggle_key(&key(true, true, true, false, "KeyB", "keydown", false), true));
    assert!(!is_rail_toggle_key(&key(true, false, true, true, "KeyB", "keydown", false), false));
    assert!(!is_rail_toggle_key(&key(true, false, false, false, "KeyB", "keydown", false), false));
    assert!(!is_rail_toggle_key(&key(true, false, true, false, "KeyB", "keyup", false), false));
    assert!(!is_rail_toggle_key(&key(true, false, true, false, "KeyB", "keydown", true), false));
    assert!(!is_rail_toggle_key(&key(true, false, true, false, "KeyC", "keydown", false), false));
}
