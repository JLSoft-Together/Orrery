use super::*;
use crate::vm::git_log_sample::{SAMPLE_PAGE, SampleGitLogSource, sample_hash};
use core_vm::derive::local::FixedZone;
use core_vm::git_refs::{LogCmd, LogState};

fn pump(state: &mut LogState, src: &dyn GitLogSource, first: Vec<LogCmd>) -> Vec<LogCmd> {
    let mut queue = first;
    let mut seen = Vec::new();
    while !queue.is_empty() {
        let cmd = queue.remove(0);
        if let Some(reply) = run_cmd(src, &cmd) {
            queue.extend(deliver(state, reply, 0, &FixedZone(0)));
        }
        seen.push(cmd);
    }
    seen
}

fn started(total: usize) -> (LogState, SampleGitLogSource) {
    let src = SampleGitLogSource::with_total(total);
    let (mut state, cmds) = LogState::new("/repo", 250);
    pump(&mut state, &src, cmds);
    (state, src)
}

#[test]
fn start_loads_refs_first_page_and_selects_the_head_commit() {
    let (state, _) = started(1200);
    assert_eq!(state.commits.len(), SAMPLE_PAGE);
    assert_eq!(state.rows.len(), SAMPLE_PAGE);
    assert!(state.more && !state.loading);
    assert_eq!(state.selected.as_deref(), Some(sample_hash(0).as_str()));
    assert_eq!(state.detail.as_ref().and_then(|d| d["ok"].as_bool()), Some(true));
    assert_eq!(state.refs.as_ref().and_then(|r| r.head.branch.as_deref()), Some("main"));
}

#[test]
fn load_more_appends_the_next_page_without_duplicates() {
    let (mut state, src) = started(1200);
    let more = state.load_more(0, &FixedZone(0));
    assert!(matches!(more.first(), Some(LogCmd::Page { append: true, .. })));
    assert!(state.load_more(0, &FixedZone(0)).is_empty());
    pump(&mut state, &src, more);
    assert_eq!(state.commits.len(), SAMPLE_PAGE * 2);
    let mut hashes: Vec<&str> = state.commits.iter().map(|c| c.hash.as_str()).collect();
    hashes.sort_unstable();
    hashes.dedup();
    assert_eq!(hashes.len(), state.commits.len());
}

#[test]
fn a_stale_page_reply_is_dropped_after_the_filters_changed() {
    let (mut state, src) = started(60);
    let old = state.set_filters(&serde_json::Map::new());
    assert!(old.iter().any(|c| matches!(c, LogCmd::Debounce { .. })));
    let first = state.debounce_fired(0, &FixedZone(0));
    let stale = match first.first() {
        Some(cmd) => run_cmd(&src, cmd),
        None => None,
    };
    let mut patch = serde_json::Map::new();
    patch.insert("text".into(), serde_json::json!("Commit number 1"));
    state.set_filters(&patch);
    let fresh = state.debounce_fired(0, &FixedZone(0));
    if let Some(reply) = stale {
        deliver(&mut state, reply, 0, &FixedZone(0));
    }
    assert!(state.loading, "stale reply must not finish the newest load");
    pump(&mut state, &src, fresh);
    assert!(!state.loading);
    assert!(state.commits.iter().all(|c| c.subject.contains("Commit number 1")));
    assert!(state.commits.len() > 1);
}

#[test]
fn a_bad_regex_keeps_refs_and_reports_the_page_error() {
    let (mut state, src) = started(60);
    let mut patch = serde_json::Map::new();
    patch.insert("text".into(), serde_json::json!("("));
    patch.insert("regex".into(), serde_json::json!(true));
    let cmds = state.set_filters(&patch);
    pump(&mut state, &src, cmds);
    let fired = state.debounce_fired(0, &FixedZone(0));
    pump(&mut state, &src, fired);
    assert!(state.page_error.is_some());
    assert!(state.refs.is_some());
    assert!(state.commits.is_empty());
}

#[test]
fn refresh_reloads_only_when_refs_moved() {
    let (mut state, src) = started(60);
    let again = state.refresh_if_moved();
    let seen = pump(&mut state, &src, again);
    assert!(!seen.iter().any(|c| matches!(c, LogCmd::Page { .. })));
}

#[test]
fn parsers_map_core_desk_replies() {
    assert_eq!(parse_refs(json!({ "ok": false, "error": "no-git" })), Err("no-git".to_owned()));
    assert_eq!(parse_page(json!({ "ok": true, "commits": [], "more": false })), Ok(LogPage::default()));
    assert_eq!(parse_contains(&json!({ "ok": true, "branches": ["main", "x/y"] })), Ok(vec!["main".to_owned(), "x/y".to_owned()]));
    assert_eq!(parse_contains(&json!({ "ok": false })), Err("failed".to_owned()));
    let d = parse_diff(&json!({ "ok": true, "text": "t", "binary": false, "tooLarge": true }));
    assert_eq!(d, Ok(LogDiff { text: "t".into(), binary: false, too_large: true }));
    assert_eq!(parse_diff(&json!({ "ok": false, "error": "denied" })), Err("denied".to_owned()));
}

#[test]
fn the_unavailable_source_fails_every_call_and_the_reducer_survives() {
    let src = UnavailableGitLogSource;
    let (mut state, cmds) = LogState::new("/repo", 250);
    pump(&mut state, &src, cmds);
    assert!(state.error.is_some());
    assert!(state.commits.is_empty() && !state.loading);
    assert_eq!(src.commit("/r", "abcd")["error"], UNAVAILABLE);
}

#[test]
fn watch_and_debounce_commands_never_hit_the_source() {
    let src = UnavailableGitLogSource;
    for cmd in [LogCmd::Watch { root: "/r".into() }, LogCmd::Unwatch { root: "/r".into() }, LogCmd::Debounce { ms: 250 }, LogCmd::CancelDebounce] {
        assert_eq!(run_cmd(&src, &cmd), None);
    }
}
