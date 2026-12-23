mod common;

use common::*;
use core_store::extra::QuietHours;
use core_store::model::{ActivityEvent, TerminalSession};
use core_toast::{NotifyPatch, ToastOptions, ToastSnapshot};
use serde_json::json;

const MIN: i64 = 60_000;

fn native() -> Rig {
    let mut r = Rig::with(ToastOptions { supported: true, port: 1, file: None, link: None }, t0());
    r.t.native = true;
    r
}

fn fails(id: &str, from: i64, n: i64) -> Vec<ActivityEvent> {
    (0..n)
        .flat_map(|i| {
            let at = iso(from + i * 1000);
            ["tool.started", "tool.failed"].map(|kind| serde_json::from_value(json!({ "id": format!("{kind}{from}{i}"), "at": at, "kind": kind, "terminalId": id, "data": { "tool": "Bash" } })).unwrap())
        })
        .collect()
}

fn see_pct(r: &mut Rig, t: &TerminalSession, pct: Option<f64>) {
    let f = move |_: &str| pct;
    r.t.observe(&ToastSnapshot { terminals: vec![t], context_pct: Some(&f), ..Default::default() });
    r.flush();
}

fn quiet_all_day() -> NotifyPatch {
    NotifyPatch { quiet: Some(QuietHours { enabled: true, from: "00:00".into(), to: "23:59".into() }), ..Default::default() }
}

#[test]
fn a_loop_is_one_episode_while_its_window_slides() {
    let mut r = native();
    r.see(&[term("a", "working", json!({}))]);
    r.advance(10 * MIN);
    let mut events = fails("a", r.now_ms() - 30_000, 6);
    for _ in 0..24 {
        r.t.check_loops(&events);
        r.advance(30_000);
        events.extend(fails("a", r.now_ms() - 1000, 1));
    }
    r.flush();
    assert_eq!(r.shows(), 1);
    r.advance(20 * MIN);
    r.t.check_loops(&events);
    events.extend(fails("a", r.now_ms() - 10_000, 6));
    r.t.check_loops(&events);
    r.flush();
    assert_eq!(r.shows(), 2);
}

#[test]
fn a_loop_hovering_around_the_limit_is_not_reported_again() {
    let mut r = native();
    r.see(&[term("a", "working", json!({}))]);
    r.advance(10 * MIN);
    let mut events = Vec::new();
    for _ in 0..30 {
        events.extend(fails("a", r.now_ms() - 500, 1));
        r.t.check_loops(&events);
        r.advance(70_000);
        r.t.check_loops(&events);
    }
    r.flush();
    assert_eq!(r.shows(), 1);
}

#[test]
fn a_loop_from_before_the_app_opened_stays_silent() {
    let mut r = native();
    r.see(&[term("a", "working", json!({})), term("b", "working", json!({}))]);
    let mut events = fails("a", t0() - MIN, 6);
    events.extend(fails("b", t0() - MIN, 4));
    r.advance(15_000);
    r.t.check_loops(&events);
    r.flush();
    assert_eq!(r.shows(), 0);
    events.extend(fails("a", r.now_ms() - 3000, 1));
    events.extend(fails("b", r.now_ms() - 3000, 2));
    r.advance(15_000);
    r.t.check_loops(&events);
    r.flush();
    assert_eq!(r.shown.iter().map(|c| c.key.as_str()).collect::<Vec<_>>(), ["loop:b"]);
}

#[test]
fn a_silence_that_crossed_the_threshold_before_the_app_opened_stays_silent() {
    let mut r = native();
    let old = json!({ "lastActivityAt": iso(t0() - 11 * MIN) });
    let recent = json!({ "lastActivityAt": iso(t0() - 9 * MIN) });
    r.see(&[term("a", "idle", old.clone()), term("b", "working", recent.clone())]);
    r.see(&[term("a", "working", old.clone()), term("b", "working", recent.clone())]);
    assert_eq!(r.shows(), 0);
    r.advance(2 * MIN);
    for _ in 0..3 {
        r.see(&[term("a", "working", old.clone()), term("b", "working", recent.clone())]);
    }
    assert_eq!(r.shown.iter().map(|c| c.key.as_str()).collect::<Vec<_>>(), ["stuck:b"]);
}

#[test]
fn context_needs_a_lower_reading_first_and_a_gap_does_not_re_arm() {
    let mut r = native();
    let a = term("a", "working", json!({}));
    see_pct(&mut r, &a, None);
    see_pct(&mut r, &a, Some(96.0));
    see_pct(&mut r, &a, Some(97.0));
    assert_eq!(r.shows(), 0);
    see_pct(&mut r, &a, Some(20.0));
    see_pct(&mut r, &a, Some(96.0));
    see_pct(&mut r, &a, None);
    see_pct(&mut r, &a, Some(97.0));
    assert_eq!(r.shows(), 1);
}

#[test]
fn switches_quiet_hours_and_an_active_app_hold_every_agent_alert_back() {
    let off = NotifyPatch { kinds: ["stuck", "loop", "context", "limit"].map(|k| (k.to_owned(), false)).into_iter().collect(), ..Default::default() };
    let master = NotifyPatch { toast: Some(false), ..Default::default() };
    for (patch, front, want) in [(None, false, 3), (Some(off), false, 0), (Some(master), false, 0), (Some(quiet_all_day()), false, 0), (None, true, 0)] {
        let mut r = native();
        if let Some(p) = &patch {
            r.t.update(p);
        }
        r.t.set_presence(1, front, None);
        let a = term("a", "working", json!({ "lastActivityAt": iso(t0()) }));
        see_pct(&mut r, &a, Some(20.0));
        r.advance(11 * MIN);
        see_pct(&mut r, &a, Some(96.0));
        r.t.check_loops(&fails("a", r.now_ms() - 10_000, 6));
        r.flush();
        assert_eq!(r.shows(), want, "{patch:?} {front}");
    }
}
