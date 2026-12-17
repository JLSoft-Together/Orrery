use super::*;
use crate::vm::channels::{ChannelError, FakeChannels};
use core_vm::agent_tools::turn_review::cp_label;
use serde_json::{Value, json};

fn list() -> Value {
    json!([
        { "id": "c4", "at": 4000, "label": cp_label("after", "t 1/é", "Fix bug") },
        { "id": "c3", "at": 3000, "label": cp_label("before", "t 1/é", "Fix bug") },
        { "id": "c2", "at": 2000, "label": cp_label("after", "other", "Other") },
        { "id": "c1", "at": 1000, "label": cp_label("before", "other", "Other") },
    ])
}

fn state(on: bool, list: Value) -> Value {
    json!({ "ok": true, "root": "/repo", "on": on, "list": list })
}

fn diff(files: Value) -> Value {
    json!({ "ok": true, "files": files })
}

fn two_files() -> Value {
    json!([{ "path": "a.rs", "status": "M", "added": 4, "removed": 1 }, { "path": "b.rs", "status": "A", "added": 1, "removed": 0 }])
}

fn found() -> LastTurn {
    LastTurn { pair: TurnPair { root: "/repo".into(), before: "c3".into(), after: "c4".into() }, files: 2, added: 5, removed: 1 }
}

#[test]
fn fetch_pairs_this_terminal_and_sums_the_turn_diff() {
    let ch = FakeChannels::default().with("ccm:cp-state", state(true, list())).with("ccm:cp-diff", diff(two_files()));
    assert_eq!(fetch_last_turn(&ch, "/repo/sub", "t 1/é", Some(4000)), Fetch::Found(found()));
    let calls = ch.calls();
    assert_eq!(calls[0], ("ccm:cp-state".to_owned(), vec![json!("/repo/sub")]));
    assert_eq!(calls[1], ("ccm:cp-diff".to_owned(), vec![json!({ "root": "/repo", "id": "c3", "to": "c4" })]));
    assert_eq!(ch.called("ccm:cp-diff"), 1);
}

#[test]
fn fetch_uses_the_other_terminals_pair_not_the_newest_checkpoint() {
    let ch = FakeChannels::default().with("ccm:cp-state", state(true, list())).with("ccm:cp-diff", diff(two_files()));
    assert!(matches!(fetch_last_turn(&ch, "/repo", "other", Some(4000)), Fetch::Found(t) if t.pair.before == "c1" && t.pair.after == "c2"));
}

#[test]
fn fetch_is_absent_without_checkpoints_pair_or_changes() {
    let off = FakeChannels::default().with("ccm:cp-state", state(false, list()));
    assert_eq!(fetch_last_turn(&off, "/repo", "t 1/é", Some(4000)), Fetch::Absent);
    assert_eq!(off.called("ccm:cp-diff"), 0);
    let nobody = FakeChannels::default().with("ccm:cp-state", state(true, list()));
    assert_eq!(fetch_last_turn(&nobody, "/repo", "ghost", Some(4000)), Fetch::Absent);
    assert_eq!(nobody.called("ccm:cp-diff"), 0);
    let interleaved = json!([
        { "id": "d4", "at": 4, "label": cp_label("after", "a", "x") },
        { "id": "d3", "at": 3, "label": cp_label("after", "b", "y") },
        { "id": "d2", "at": 2, "label": cp_label("before", "a", "x") },
        { "id": "d1", "at": 1, "label": cp_label("before", "b", "y") },
    ]);
    let mixed = FakeChannels::default().with("ccm:cp-state", state(true, interleaved));
    assert_eq!(fetch_last_turn(&mixed, "/repo", "a", Some(4000)), Fetch::Absent);
    let empty = FakeChannels::default().with("ccm:cp-state", state(true, list())).with("ccm:cp-diff", diff(json!([])));
    assert_eq!(fetch_last_turn(&empty, "/repo", "t 1/é", Some(4000)), Fetch::Absent);
    let denied = FakeChannels::default().with("ccm:cp-state", json!({ "ok": false, "error": "denied" }));
    assert_eq!(fetch_last_turn(&denied, "/x", "t", Some(4000)), Fetch::Absent);
}

#[test]
fn fetch_fails_quietly_on_channel_or_diff_errors() {
    let down = FakeChannels::default().failing("ccm:cp-state", ChannelError::Offline);
    assert_eq!(fetch_last_turn(&down, "/repo", "t 1/é", Some(4000)), Fetch::Failed);
    let unknown = FakeChannels::default().with("ccm:cp-state", state(true, list())).with("ccm:cp-diff", json!({ "ok": false, "error": "unknown" }));
    assert_eq!(fetch_last_turn(&unknown, "/repo", "t 1/é", Some(4000)), Fetch::Failed);
    let cut = FakeChannels::default().with("ccm:cp-state", state(true, list())).failing("ccm:cp-diff", ChannelError::Failed("boom".into()));
    assert_eq!(fetch_last_turn(&cut, "/repo", "t 1/é", Some(4000)), Fetch::Failed);
}

#[test]
fn fetch_accepts_only_an_after_checkpoint_not_older_than_the_turn_mark() {
    let ch = FakeChannels::default().with("ccm:cp-state", state(true, list())).with("ccm:cp-diff", diff(two_files()));
    assert_eq!(fetch_last_turn(&ch, "/repo", "t 1/é", Some(4000 + AFTER_SLACK_MS)), Fetch::Found(found()));
    let old = FakeChannels::default().with("ccm:cp-state", state(true, list())).with("ccm:cp-diff", diff(two_files()));
    assert_eq!(fetch_last_turn(&old, "/repo", "t 1/é", Some(4000 + AFTER_SLACK_MS + 1)), Fetch::Absent);
    assert_eq!(old.called("ccm:cp-diff"), 0);
    let nomark = FakeChannels::default().with("ccm:cp-state", state(true, list())).with("ccm:cp-diff", diff(two_files()));
    assert_eq!(fetch_last_turn(&nomark, "/repo", "t 1/é", None), Fetch::Absent);
    assert_eq!(nomark.called("ccm:cp-diff"), 0);
    let no_at = json!([
        { "id": "n2", "at": null, "label": cp_label("after", "z", "x") },
        { "id": "n1", "label": cp_label("before", "z", "x") },
    ]);
    let missing = FakeChannels::default().with("ccm:cp-state", state(true, no_at)).with("ccm:cp-diff", diff(two_files()));
    assert_eq!(fetch_last_turn(&missing, "/repo", "z", Some(0)), Fetch::Absent);
    assert_eq!(missing.called("ccm:cp-diff"), 0);
}

#[test]
fn since_ms_parses_iso_marks_only() {
    assert_eq!(since_ms("1970-01-01T00:00:04Z"), Some(4000));
    assert_eq!(since_ms(""), None);
    assert_eq!(since_ms("not a time"), None);
}

fn key(mark: &str) -> TurnKey {
    TurnKey::new("local", "t1", mark)
}

#[test]
fn loader_allows_one_inflight_and_caches_per_mark() {
    let now = Instant::now();
    let mut l = TurnLoader::default();
    assert!(l.wants(&key("m1"), now));
    let s1 = l.begin(key("m1"), now).expect("first");
    assert!(l.begin(key("m2"), now).is_none());
    assert!(!l.wants(&key("m1"), now));
    assert_eq!(l.peek(&key("m1")), Peek::Pending);
    assert!(l.finish(s1, Fetch::Found(found()), now));
    assert_eq!(l.peek(&key("m1")), Peek::Found(&found()));
    assert!(!l.wants(&key("m1"), now));
    assert!(l.begin(key("m1"), now).is_none());
    assert!(l.wants(&key("m2"), now));
    assert_eq!(l.peek(&key("m2")), Peek::Pending);
    let s2 = l.begin(key("m2"), now).expect("new turn mark");
    assert!(s2 > s1);
}

#[test]
fn loader_drops_stale_results_and_keeps_the_inflight_slot() {
    let now = Instant::now();
    let mut l = TurnLoader::default();
    let seq = l.begin(key("m1"), now).unwrap();
    assert!(!l.finish(seq + 7, Fetch::Found(found()), now));
    assert_eq!(l.peek(&key("m1")), Peek::Pending);
    assert!(l.begin(key("m2"), now).is_none());
    assert!(l.finish(seq, Fetch::Absent, now));
    assert!(!l.finish(seq, Fetch::Found(found()), now));
    assert_eq!(l.peek(&key("m1")), Peek::Absent);
}

#[test]
fn absent_and_failed_stay_hidden_until_refetch_and_only_wants_expires() {
    let t0 = Instant::now();
    let mut l = TurnLoader::default();
    let a = l.begin(key("m1"), t0).unwrap();
    l.finish(a, Fetch::Absent, t0);
    assert!(!l.wants(&key("m1"), t0 + Duration::from_secs(29)));
    assert!(l.wants(&key("m1"), t0 + ABSENT_TTL));
    assert_eq!(l.peek(&key("m1")), Peek::Absent);
    let f = l.begin(key("m1"), t0 + ABSENT_TTL).unwrap();
    assert_eq!(l.peek(&key("m1")), Peek::Absent);
    l.finish(f, Fetch::Failed, t0 + ABSENT_TTL);
    assert!(!l.wants(&key("m1"), t0 + ABSENT_TTL + Duration::from_secs(14)));
    assert!(l.wants(&key("m1"), t0 + ABSENT_TTL + FAILED_TTL));
    assert_eq!(l.peek(&key("m1")), Peek::Absent);
}

#[test]
fn deadline_expiry_frees_the_slot_records_failed_and_drops_the_late_result() {
    let t0 = Instant::now();
    let mut l = TurnLoader::default();
    let s1 = l.begin(key("m1"), t0).unwrap();
    assert!(l.begin(key("m2"), t0).is_none());
    assert!(!l.expire(s1 + 1, t0));
    assert!(l.expire(s1, t0 + FETCH_DEADLINE));
    assert_eq!(l.peek(&key("m1")), Peek::Absent);
    let s2 = l.begin(key("m2"), t0 + FETCH_DEADLINE).expect("slot freed");
    assert!(s2 > s1);
    assert!(!l.finish(s1, Fetch::Found(found()), t0 + FETCH_DEADLINE));
    assert_eq!(l.peek(&key("m1")), Peek::Absent);
    assert!(l.finish(s2, Fetch::Absent, t0 + FETCH_DEADLINE));
    assert!(!l.expire(s2, t0 + FETCH_DEADLINE));
}

#[test]
fn cache_is_bounded() {
    let now = Instant::now();
    let mut l = TurnLoader::default();
    for i in 0..(CACHE_MAX + 10) {
        let k = key(&i.to_string());
        let s = l.begin(k, now).unwrap();
        l.finish(s, if i % 2 == 0 { Fetch::Found(found()) } else { Fetch::Absent }, now);
    }
    assert!(l.cache.len() <= CACHE_MAX);
    assert_eq!(l.peek(&key(&(CACHE_MAX + 9).to_string())), Peek::Absent);
}

#[test]
fn reveal_hides_loading_and_failures_and_falls_back_to_branch() {
    let f = found();
    assert_eq!(reveal_of(Some("main"), true, Peek::Pending), Reveal::Normal);
    assert_eq!(reveal_of(Some("main"), true, Peek::Absent), Reveal::Branch("main".into()));
    assert_eq!(reveal_of(None, true, Peek::Absent), Reveal::Normal);
    assert_eq!(reveal_of(Some("main"), false, Peek::Pending), Reveal::Branch("main".into()));
    assert_eq!(reveal_of(Some(" "), false, Peek::Pending), Reveal::Normal);
    assert_eq!(reveal_of(Some("dev"), true, Peek::Found(&f)), Reveal::Turn { branch: Some("dev".into()), turn: f.clone() });
    assert_eq!(reveal_of(None, true, Peek::Found(&f)), Reveal::Turn { branch: None, turn: f });
}

#[test]
fn eligibility_is_local_idle_with_cwd() {
    assert!(eligible(true, Status::Idle, "/repo"));
    assert!(!eligible(false, Status::Idle, "/repo"));
    assert!(!eligible(true, Status::Working, "/repo"));
    assert!(!eligible(true, Status::Waiting, "/repo"));
    assert!(!eligible(true, Status::Idle, " "));
    assert_eq!(mark_of(Some("t1"), Some("t0")), "t1");
    assert_eq!(mark_of(None, Some("t0")), "t0");
    assert_eq!(mark_of(None, None), "");
}
