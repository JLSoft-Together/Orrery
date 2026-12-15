use serde_json::json;

use super::*;

fn term(id: &str, status: &str, since: &str) -> AwayTerminal {
    AwayTerminal { id: id.into(), status: status.into(), status_since: Some(since.into()), live: status != "stale" }
}

fn event(kind: &str, offset_ms: f64) -> ActivityEvent {
    let secs = (offset_ms / 1000.0) as i64;
    let at_ms = offset_ms;
    serde_json::from_value(json!({ "id": format!("e{at_ms}"), "at": format!("2026-12-16T00:{:02}:{:02}.000Z", secs / 60, secs % 60), "kind": kind })).unwrap()
}

const T0: f64 = 1_797_379_200_000.0;

fn run(s: &mut AwayState, now: f64, focused: bool, terms: &[AwayTerminal], pct: Option<f64>, activity: Vec<ActivityEvent>) -> Option<AwaySummary> {
    s.step(&Inputs { now_ms: now, focused, terminals: terms, limit_pct: pct }, Vec::new, || activity)
}

#[test]
fn leaving_then_returning_after_2_minutes_summarizes_what_finished_and_what_waits() {
    let mut s = AwayState::default();
    let working = [term("a", "working", "1"), term("b", "waiting", "2")];
    assert!(run(&mut s, T0, true, &working, Some(10.0), vec![]).is_none());
    assert!(run(&mut s, T0 + 1_000.0, false, &working, Some(10.0), vec![]).is_none());
    assert!(s.away());
    let after = [term("a", "idle", "3"), term("b", "waiting", "2"), term("c", "waiting", "1")];
    assert!(run(&mut s, T0 + 60_000.0, false, &after, Some(10.0), vec![]).is_none());
    let sum = run(&mut s, T0 + 200_000.0, true, &after, Some(14.4), vec![event("job.done", 100_000.0)]).expect("summary");
    assert_eq!(sum.done, vec!["a".to_owned()]);
    assert_eq!(sum.waiting, vec!["c".to_owned(), "b".to_owned()]);
    assert_eq!(sum.limit_delta, Some(4.0));
    assert_eq!(sum.activity.jobs_done, 1.0);
    assert!(!s.away());
    assert_eq!(s.summary().map(|x| x.done.clone()), Some(vec!["a".to_owned()]));
    s.dismiss();
    assert!(s.summary().is_none());
}

#[test]
fn a_short_absence_or_a_quiet_one_shows_nothing() {
    let mut s = AwayState::default();
    let idle = [term("a", "idle", "1")];
    run(&mut s, T0, false, &idle, None, vec![]);
    assert!(run(&mut s, T0 + 119_000.0, true, &idle, None, vec![]).is_none());
    run(&mut s, T0 + 200_000.0, false, &idle, None, vec![]);
    assert!(run(&mut s, T0 + 400_000.0, true, &idle, None, vec![]).is_none());
    assert!(s.summary().is_none());
}

#[test]
fn staying_focused_never_builds_the_loop_or_activity_lists() {
    let mut s = AwayState::default();
    let idle = [term("a", "idle", "1")];
    let out = s.step(&Inputs { now_ms: T0, focused: true, terminals: &idle, limit_pct: None }, || panic!("loops"), || panic!("activity"));
    assert!(out.is_none());
}

#[test]
fn loops_come_from_the_inbox_context_and_are_listed_in_the_summary() {
    let mut s = AwayState::default();
    let idle = [term("a", "idle", "1")];
    run(&mut s, T0, false, &idle, None, vec![]);
    let sum = s.step(&Inputs { now_ms: T0 + 300_000.0, focused: true, terminals: &idle, limit_pct: None }, || vec!["a".to_owned()], Vec::new).expect("summary");
    assert_eq!(sum.loops, vec!["a".to_owned()]);
}
