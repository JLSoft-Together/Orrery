use super::*;
use serde_json::json;

fn jobs() -> Vec<BackgroundJob> {
    serde_json::from_value(json!([
        { "id": "aaaa", "name": "Mine", "state": "blocked", "tasks": 2, "queued": 1, "stateSince": "2026-01-01T00:00:00Z", "sessionId": "s1" },
        { "id": "bbbb", "state": "done", "sessionId": "s1" },
        { "id": "cccc", "state": "working", "sessionId": "s2" },
        { "id": "dddd", "state": "done" },
        { "id": "eeee", "state": "working" }
    ]))
    .unwrap()
}

fn ids(rows: &[JobRow]) -> Vec<&str> {
    rows.iter().map(|r| r.id.as_str()).collect()
}

#[test]
fn a_pane_splits_its_own_jobs_from_other_unfinished_ones() {
    let now = "2026-01-01T00:02:00Z".parse::<jiff::Timestamp>().unwrap().as_millisecond();
    let p = pane_jobs(&jobs(), Some("s1"), now);
    assert_eq!(ids(&p.here), ["aaaa", "bbbb"]);
    assert_eq!(ids(&p.other), ["cccc", "eeee"]);
    assert_eq!((p.here[0].name.as_str(), p.here[0].tasks, p.here[0].queued, p.here[0].age_secs), ("Mine", 2, 1, Some(120)));
    assert_eq!(p.here[1].name, "bbbb");
    assert_eq!(p.active(), 3);
    assert!(p.show_chip());
}

#[test]
fn a_pane_without_a_session_owns_nothing_and_finished_strangers_show_no_chip() {
    let p = pane_jobs(&jobs(), None, 0);
    assert!(p.here.is_empty());
    assert_eq!(ids(&p.other), ["aaaa", "cccc", "eeee"]);
    let done: Vec<BackgroundJob> = jobs().into_iter().filter(|j| j.state == JobState::Done).collect();
    assert!(!pane_jobs(&done, Some("s9"), 0).show_chip());
    assert!(pane_jobs(&done, Some("s1"), 0).show_chip());
}
