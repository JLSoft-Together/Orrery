use super::*;
use serde_json::json;

fn started(q: &str) -> (Search, String) {
    let mut s = Search::new(7);
    s.query = q.into();
    s.start();
    let id = s.id.clone().unwrap();
    (s, id)
}

#[test]
fn start_cancels_the_previous_run_and_uses_a_valid_id() {
    let (mut s, first) = started("  fix rail ");
    s.query = "other".into();
    s.days = 0;
    let cmds = s.start();
    assert_eq!(cmds[0], CoreCommand::PromptSearchCancel { id: first.clone() });
    let id = s.id.clone().unwrap();
    assert_ne!(id, first);
    assert!(id.len() <= 64 && id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-'));
    assert_eq!(cmds[1], CoreCommand::PromptSearchStart { id, query: "other".into(), days: 0 });
}

#[test]
fn query_is_cut_at_the_core_limit_and_blank_clears() {
    let (s, _) = started(&"x".repeat(300));
    assert_eq!(s.terms()[0].len(), QUERY_MAX);
    let (mut s, id) = started("a");
    s.query = "   ".into();
    assert_eq!(s.start(), [CoreCommand::PromptSearchCancel { id }]);
    assert_eq!((s.phase, s.id.clone()), (Phase::Idle, None));
}

#[test]
fn a_late_answer_of_an_older_search_is_dropped() {
    let (mut s, first) = started("a");
    s.query = "b".into();
    s.start();
    assert!(!s.apply(&json!({"searchId": first, "state": "done", "hits": [{"sessionId": "x"}]})));
    assert!(s.hits.is_empty() && s.running());
    let id = s.id.clone().unwrap();
    assert!(s.apply(&json!({"searchId": id, "filesDone": 2, "filesTotal": 4, "hits": [{"sessionId": "y", "cwdExists": true, "matches": 2, "snippets": ["b"]}, {"cwd": "/no-id"}]})));
    assert_eq!((s.hits.len(), s.progress(), s.phase), (1, 0.5, Phase::Running));
    assert!(s.apply(&json!({"searchId": id, "state": "capped", "filesDone": 4, "filesTotal": 4, "hits": []})));
    assert_eq!(s.phase, Phase::Capped);
}

#[test]
fn the_deadline_only_fails_a_search_that_stopped_moving() {
    let (mut s, id) = started("a");
    let before = s.beats;
    s.apply(&json!({"searchId": id, "filesDone": 1, "filesTotal": 4}));
    assert!(s.expire(before).is_empty());
    assert!(s.running());
    assert_eq!(s.expire(s.beats), [CoreCommand::PromptSearchCancel { id: id.clone() }]);
    assert_eq!(s.phase, Phase::Failed);
    assert!(!s.apply(&json!({"searchId": id, "state": "done"})));
}

#[test]
fn a_cancelled_search_ignores_what_still_arrives() {
    let (mut s, id) = started("a");
    assert_eq!(s.cancel().len(), 1);
    assert!(!s.apply(&json!({"searchId": id, "state": "done", "hits": [{"sessionId": "x"}]})));
    assert_eq!(s.phase, Phase::Cancelled);
    assert!(s.cancel().is_empty());
}

#[test]
fn excerpt_keeps_the_match_visible_and_marks_it() {
    let long = format!("{}Deploy the RELAY now\nplease", "é".repeat(60));
    let (out, marks) = excerpt(&long, &["relay".into(), "deploy".into()]);
    assert!(out.starts_with('\u{2026}') && !out.contains('\n'));
    assert_eq!(marks.iter().map(|r| &out[r.clone()]).collect::<Vec<_>>(), ["Deploy", "RELAY"]);
    let (out, marks) = excerpt("abcabc", &["abc".into(), "bca".into()]);
    assert_eq!((out.as_str(), marks.len(), marks[0].clone()), ("abcabc", 1, 0..6));
    assert!(excerpt("İstanbul", &["x".into()]).1.is_empty());
}
