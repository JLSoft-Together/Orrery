mod common;

use common::*;
use core_store::extra::{BackgroundJob, QuietHours};
use core_store::model::{ActivityEvent, TerminalSession};
use core_toast::{AgentNote, DiskAlert, HostMessage, NotifyPatch, ToastOptions, ToastSnapshot};
use serde_json::{json, Value};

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

fn see_jobs(r: &mut Rig, terminals: &[TerminalSession], jobs: &[BackgroundJob]) {
    r.t.observe(&ToastSnapshot { terminals: terminals.iter().collect(), jobs: Some(jobs), ..Default::default() });
    r.flush();
}

fn job(id: &str, state: &str, since: i64) -> BackgroundJob {
    serde_json::from_value(json!({ "id": id, "state": state, "name": "nightly", "stateSince": iso(since), "sessionId": "sid" })).unwrap()
}

fn touch(id: &str, at: i64) -> ActivityEvent {
    serde_json::from_value(json!({ "id": format!("s{at}"), "at": iso(at), "kind": "sensitive", "terminalId": id, "data": { "rule": ".env*", "tool": "Read", "path": ".env" } })).unwrap()
}

fn sent(r: &Rig) -> Vec<Value> {
    r.shown.iter().map(|c| HostMessage::Show(c.clone()).to_native_message()).collect()
}

#[test]
fn a_blocked_job_is_reported_once_per_episode_and_one_blocked_before_the_app_opened_is_not() {
    let mut r = native();
    let own = [term("a", "working", json!({ "claudeSessionId": "sid" }))];
    see_jobs(&mut r, &own, &[job("old1", "blocked", t0() - MIN)]);
    assert_eq!(r.shows(), 0);
    r.advance(MIN);
    let fresh = job("new1", "blocked", r.now_ms() - 1000);
    for _ in 0..3 {
        see_jobs(&mut r, &own, &[job("old1", "blocked", t0() - MIN), fresh.clone()]);
    }
    see_jobs(&mut r, &own, &[]);
    see_jobs(&mut r, &own, std::slice::from_ref(&fresh));
    assert_eq!(r.shown.iter().map(|c| c.key.as_str()).collect::<Vec<_>>(), ["job:new1"]);
    assert_eq!((sent(&r)[0]["kind"].as_str(), sent(&r)[0]["terminalId"].as_str()), (Some("job"), Some("a")));
    let later = r.now_ms();
    see_jobs(&mut r, &own, &[job("new1", "working", later)]);
    r.advance(MIN);
    see_jobs(&mut r, &own, &[job("new1", "blocked", later + MIN)]);
    assert_eq!(r.shows(), 2);
}

#[test]
fn a_sensitive_touch_from_before_the_app_opened_stays_silent() {
    let mut r = native();
    r.see(&[term("a", "working", json!({}))]);
    r.t.observe_sensitive(&touch("a", t0() - MIN));
    r.flush();
    assert_eq!(r.shows(), 0);
    r.advance(MIN);
    r.t.observe_sensitive(&touch("a", r.now_ms()));
    r.flush();
    assert_eq!((sent(&r)[0]["kind"].as_str(), sent(&r)[0]["terminalId"].as_str()), (Some("sensitive"), Some("a")));
}

#[test]
fn a_session_forgotten_before_the_app_opened_is_not_news_when_it_loads_late() {
    let mut r = native();
    let report = |since: i64| json!({ "idleMinutes": 60, "totals": { "forgottenRamBytes": 1 }, "sessions": [{ "sessionId": "s1", "forgotten": true, "idleSinceMs": since }], "servers": [] });
    r.t.observe_idle(&json!({ "idleMinutes": 60, "totals": { "forgottenRamBytes": 0 }, "sessions": [], "servers": [] }));
    r.t.observe_idle(&report(t0() - 61 * MIN));
    r.flush();
    assert_eq!(r.shows(), 0);
    r.advance(2 * MIN);
    for _ in 0..3 {
        r.t.observe_idle(&report(t0() - 59 * MIN));
    }
    r.flush();
    assert_eq!(r.shows(), 1);
    assert_eq!((sent(&r)[0]["kind"].as_str(), sent(&r)[0].get("terminalId")), (Some("idle"), None));
}

#[test]
fn a_note_carries_its_session_and_the_switch_that_rules_it() {
    let mut r = native();
    r.t.update(&NotifyPatch { kinds: [("done".to_owned(), true)].into_iter().collect(), ..Default::default() });
    r.see(&[term("a", "working", json!({}))]);
    let note = |level: &str, terminal: Option<&str>| -> AgentNote { serde_json::from_value(json!({ "episode": "e", "level": level, "text": "x", "name": "api", "terminalId": terminal })).unwrap() };
    r.t.observe_note(&note("attention", Some("a")), None);
    r.t.observe_note(&note("done", None), None);
    r.t.observe_note(&note("info", Some("a")), None);
    r.flush();
    let got = sent(&r);
    assert_eq!(got.len(), 2);
    assert_eq!((got[0]["kind"].as_str(), got[0]["event"].as_str(), got[0]["terminalId"].as_str()), (Some("note"), Some("waiting"), Some("a")));
    assert_eq!((got[1]["kind"].as_str(), got[1]["event"].as_str(), got[1].get("terminalId")), (Some("note"), Some("done"), None));
}

#[test]
fn a_disk_alert_links_to_the_disk_page_and_a_test_is_marked() {
    let mut r = native();
    r.t.observe_disk(&DiskAlert { label: "/".into(), level: "warn".into(), free_bytes: 1.0, total_bytes: 9.0 });
    r.t.test();
    r.flush();
    assert!(r.shown[0].url.ends_with("&page=disk"), "{}", r.shown[0].url);
    assert!(r.shown[1].url.ends_with("&test=1"), "{}", r.shown[1].url);
    assert!(!r.shown[1].body.contains("Windows"), "{}", r.shown[1].body);
    let mut w = Rig::new(true);
    w.t.observe_disk(&DiskAlert { label: "C:".into(), level: "warn".into(), free_bytes: 1.0, total_bytes: 9.0 });
    w.t.test();
    w.flush();
    assert!(w.shown.iter().all(|c| !c.url.contains("page=") && !c.url.contains("test=")));
    assert!(w.shown[1].body.contains("Windows"));
}

#[test]
fn switches_quiet_hours_and_an_active_app_hold_the_other_kinds_back() {
    let off = NotifyPatch { kinds: ["job", "idle", "sensitive", "disk", "waiting"].map(|k| (k.to_owned(), false)).into_iter().collect(), ..Default::default() };
    for (patch, front, want) in [(None, false, 5), (Some(off), false, 0), (Some(quiet_all_day()), false, 0), (None, true, 0)] {
        let mut r = native();
        if let Some(p) = &patch {
            r.t.update(p);
        }
        r.t.set_presence(1, front, None);
        r.t.observe_idle(&json!({ "idleMinutes": 60, "sessions": [], "servers": [] }));
        r.advance(MIN);
        see_jobs(&mut r, &[term("a", "working", json!({}))], &[job("job1", "blocked", t0() + MIN)]);
        r.t.observe_sensitive(&touch("a", r.now_ms()));
        r.t.observe_idle(&json!({ "idleMinutes": 60, "sessions": [], "servers": [{ "pid": 1, "start": "1", "name": "x", "forgotten": true, "orphan": true }] }));
        r.t.observe_disk(&DiskAlert { label: "/".into(), level: "warn".into(), free_bytes: 1.0, total_bytes: 9.0 });
        r.t.observe_note(&serde_json::from_value(json!({ "episode": "e", "level": "attention", "text": "x", "name": "api" })).unwrap(), None);
        r.flush();
        assert_eq!(r.shows(), want, "{patch:?} {front}");
    }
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
