use super::*;
use crate::features::launch::extras::Extras;
use crate::features::launch::model::{LaunchMachine, LaunchProject};
use crate::vm::launch::LaunchAgent;
use crate::vm::machines::{LOCAL_ID, MachineInfo, MachineLink, MachineReach, PeerRole};
use std::collections::BTreeMap;

const A: &str = "11111111-2222-3333-4444-555555555555";
const B: &str = "aaaaaaaa-bbbb-cccc-dddd-eeeeeeeeeeee";
const C: &str = "01234567-89ab-cdef-0123-456789abcdef";

fn term(id: &str, session: Option<&str>, cwd: &str, provider: Option<&str>, ended: Option<&str>) -> Terminal {
    let (claude, codex) = match provider {
        Some("codex") => (None, session),
        _ => (session, None),
    };
    Terminal {
        id: id.into(),
        cwd: Some(cwd.into()),
        provider: provider.map(str::to_owned),
        ended_at: ended.map(str::to_owned),
        claude_session_id: claude.map(str::to_owned),
        codex_session_id: codex.map(str::to_owned),
        ..Default::default()
    }
}

fn state(list: Vec<Terminal>) -> MonitorState {
    let mut s = MonitorState::default();
    s.terminals = list;
    s
}

fn ids(items: &[ResumeItem]) -> Vec<&str> {
    items.iter().map(|r| r.id.as_str()).collect()
}

fn here(s: &MonitorState, open: &[&str], dir: &str, agent: &str) -> Vec<ResumeItem> {
    let open: HashSet<String> = open.iter().map(|o| (*o).to_owned()).collect();
    let (terms, live) = collect(s, &open);
    resumables(&terms, &live, dir, agent)
}

#[test]
fn session_id_comes_from_the_session_field_not_the_terminal_id() {
    let s = state(vec![term("term-1", Some(A), "/w/a", None, Some("2026-12-15T09:00:00Z"))]);
    let out = here(&s, &[], "/w/a", "claude");
    assert_eq!(ids(&out), [A]);
    assert_eq!(out[0].terminal_id, "term-1");
}

#[test]
fn terminals_without_a_valid_session_id_are_dropped() {
    let s = state(vec![
        term(A, None, "/w/a", None, Some("2026-12-15T09:00:00Z")),
        term("t2", Some("not-a-uuid"), "/w/a", None, Some("2026-12-15T09:00:00Z")),
        term("t3", Some(""), "/w/a", None, Some("2026-12-15T09:00:00Z")),
    ]);
    assert!(here(&s, &[], "/w/a", "claude").is_empty());
}

#[test]
fn codex_terminal_with_prefixed_id_uses_the_codex_session_id() {
    let s = state(vec![term("codex:abc", Some(B), "/w/a", Some("codex"), Some("2026-12-16T09:00:00Z")), term("t1", Some(A), "/w/a", None, Some("2026-12-15T09:00:00Z"))]);
    assert_eq!(ids(&here(&s, &[], "/w/a", "codex")), [B]);
    assert_eq!(ids(&here(&s, &[], "/w/a", "claude")), [A]);
    assert!(here(&s, &[], "/w/a", "shell").is_empty());
}

#[test]
fn a_resumed_session_that_is_running_again_is_hidden_by_session_id() {
    let s = state(vec![term("old", Some(A), "/w/a", None, Some("2026-12-15T09:00:00Z")), term("new", Some(A), "/w/a", None, None), term("other", Some(B), "/w/a", None, Some("2026-12-14T09:00:00Z"))]);
    assert_eq!(ids(&here(&s, &[], "/w/a", "claude")), [B]);
    let (terms, live) = collect(&s, &HashSet::new());
    assert_eq!(terms.len(), 2);
    assert!(live.contains(A) && !live.contains(B));
}

#[test]
fn two_terminals_with_the_same_session_id_make_one_row_with_the_newest() {
    let s = state(vec![term("t1", Some(A), "/w/a", None, Some("2026-12-10T09:00:00Z")), term("t2", Some(A), "/w/a", None, Some("2026-12-15T09:00:00Z"))]);
    let out = here(&s, &[], "/w/a", "claude");
    assert_eq!(ids(&out), [A]);
    assert_eq!(out[0].terminal_id, "t2");
}

#[test]
fn terminals_open_in_a_pane_are_skipped() {
    let s = state(vec![term("t1", Some(A), "/w/a", None, Some("2026-12-15T09:00:00Z")), term("t2", Some(B), "/w/a", None, Some("2026-12-14T09:00:00Z"))]);
    assert_eq!(ids(&here(&s, &["t1"], "/w/a", "claude")), [B]);
}

#[test]
fn cwd_with_control_characters_never_reaches_the_list() {
    assert!(safe_cwd("D:\\work\\x"));
    assert!(!safe_cwd(""));
    assert!(!safe_cwd("/w/a\nb"));
    assert!(!safe_cwd(&"x".repeat(2000)));
    let s = state(vec![term("t1", Some(A), "/w/a\nx", None, Some("2026-12-15T09:00:00Z"))]);
    assert!(collect(&s, &HashSet::new()).0.is_empty());
}

#[test]
fn newest_first_and_only_inside_the_project() {
    let s = state(vec![
        term("t1", Some(A), "/w/a/sub", None, Some("2026-12-14T09:00:00Z")),
        term("t2", Some(B), "/w/a", None, Some("2026-12-16T09:00:00Z")),
        term("t3", Some(C), "/w/b", None, Some("2026-12-17T09:00:00Z")),
    ]);
    assert_eq!(ids(&here(&s, &[], "/w/a", "claude")), [B, A]);
    assert_eq!(ids(&here(&s, &[], "/w/b", "claude")), [C]);
    assert!(here(&s, &[], "/w/zzz", "claude").is_empty());
}

#[test]
fn collect_keeps_only_the_newest() {
    let list: Vec<Terminal> = (0..(RESUME_KEEP + 20)).map(|i| term(&format!("t{i}"), Some(&format!("{i:08}-2222-3333-4444-555555555555")), "/w/a", None, Some("2026-12-15T09:00:00Z"))).collect();
    assert_eq!(collect(&state(list), &HashSet::new()).0.len(), RESUME_KEEP);
}

#[test]
fn paging_shows_eight_then_all() {
    let items: Vec<ResumeItem> = (0..11).map(|i| ResumeItem { id: format!("{i}"), terminal_id: "t".into(), name: "n".into(), cwd: "/w/a".into(), ended_at: String::new() }).collect();
    assert_eq!(visible(&items, false).len(), RESUME_SHOWN);
    assert_eq!(visible(&items, true).len(), 11);
    assert_eq!(visible(&items[..3], false).len(), 3);
    assert_eq!(hidden(11, false), 3);
    assert_eq!(hidden(11, true), 0);
    assert_eq!(hidden(3, false), 0);
}

fn info(id: &str, local: bool) -> MachineInfo {
    MachineInfo { id: id.into(), name: id.into(), link: if local { MachineLink::Local } else { MachineLink::Lan }, reach: MachineReach::Online, role: if local { None } else { Some(PeerRole::Full) }, last_seen: None }
}

fn project(p: &str) -> LaunchProject {
    LaunchProject { path: p.into(), name: p.rsplit('/').next().unwrap_or(p).into(), worktrees: Vec::new() }
}

fn session() -> NewSession {
    let machines = vec![
        LaunchMachine { info: info(LOCAL_ID, true), session_count: 0, projects: vec![project("/w/a"), project("/w/b")] },
        LaunchMachine { info: info("peer", false), session_count: 0, projects: vec![project("/w/a")] },
    ];
    let s = state(vec![
        term("t1", Some(A), "/w/a/sub", None, Some("2026-12-15T09:00:00Z")),
        term("codex:x", Some(B), "/w/a", Some("codex"), Some("2026-12-14T09:00:00Z")),
        term("t3", Some(C), "/w/b", None, Some("2026-12-13T09:00:00Z")),
    ]);
    let (resumes, live_sessions) = collect(&s, &HashSet::new());
    let extras = Extras { resumes, live_sessions, repos: [core_vm::entities::dir_key("/w/a")].into_iter().collect(), ..Default::default() };
    NewSession::new(machines, Some("/w/a"), LaunchAgent::Claude, BTreeMap::new()).with_extras(extras)
}

#[test]
fn resumes_follow_project_and_agent() {
    let mut m = session();
    assert_eq!(ids(&m.resumes_here()), [A]);
    m.set_agent(LaunchAgent::Codex);
    assert_eq!(ids(&m.resumes_here()), [B]);
    m.set_agent(LaunchAgent::Claude);
    m.select_project("/w/b");
    assert_eq!(ids(&m.resumes_here()), [C]);
    m.set_agent(LaunchAgent::Shell);
    assert!(!m.show_resume());
    assert!(m.resumes_here().is_empty());
}

#[test]
fn resume_request_builds_the_resume_command_in_the_session_cwd() {
    let m = session();
    let r = m.resume_request(A).expect("resume");
    assert_eq!(r.command().as_deref(), Some("claude --resume 11111111-2222-3333-4444-555555555555"));
    assert_eq!(r.cwd().as_deref(), Some("/w/a/sub"));
    assert_eq!(r.project.as_deref(), Some("/w/a"));
    assert_eq!(r.prefill, None);
    assert_eq!(r.model_value(), None);
    assert_eq!(m.resume_request(B), None);
    assert_eq!(m.resume_request("nope"), None);
}

#[test]
fn codex_resume_uses_the_codex_command() {
    let mut m = session();
    m.set_agent(LaunchAgent::Codex);
    let r = m.resume_request(B).expect("resume");
    assert_eq!(r.command().as_deref(), Some("codex resume aaaaaaaa-bbbb-cccc-dddd-eeeeeeeeeeee"));
}

#[test]
fn remote_machine_gets_no_resume() {
    let mut m = session();
    assert_eq!(m.resumes_here().len(), 1);
    assert!(m.select_machine("peer"));
    assert!(!m.show_resume());
    assert!(m.resumes_here().is_empty());
    assert_eq!(m.resume_request(A), None);
}

#[test]
fn quick_launches_do_not_write_project_defaults() {
    let mut m = session();
    assert!(m.remembered(&Default::default()).is_some());
    m.remember = false;
    assert!(m.remembered(&Default::default()).is_none());
}

#[test]
fn quick_context_reads_repo_and_machine() {
    let mut m = session();
    let c = m.quick_ctx(false);
    assert!(c.local && c.has_project && c.repo && !c.browsing);
    assert_eq!(m.quick_project(), Some("/w/a"));
    m.select_project("/w/b");
    assert!(!m.quick_ctx(true).repo);
    assert!(m.quick_ctx(true).browsing);
    m.machine_id = "peer".into();
    assert_eq!(m.quick_project(), None);
    assert!(!m.quick_ctx(false).local);
}
