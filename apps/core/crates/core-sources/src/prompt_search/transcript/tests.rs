use std::cell::Cell;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use core_transcript::chat::page::turn_bounds;
use core_transcript::chat::Agent;
use serde_json::{json, Value};

use super::*;
use crate::prompt_search::text::{project_dir_name, prompt_search_terms};

static N: AtomicU64 = AtomicU64::new(0);

fn root() -> PathBuf {
    let d = std::env::temp_dir().join(format!("ccm-tsearch-{}-{}", std::process::id(), N.fetch_add(1, Ordering::SeqCst)));
    let _ = fs::remove_dir_all(&d);
    fs::create_dir_all(&d).unwrap();
    d
}

fn uuid(n: u64) -> String {
    format!("00000000-0000-4000-8000-{n:012}")
}

const CWD: &str = "/work/app";

fn user(text: &str) -> Value {
    json!({"parentUuid": null, "isSidechain": false, "cwd": CWD, "sessionId": "s", "type": "user", "uuid": "u1", "timestamp": "2026-10-20T08:00:00.000Z", "message": {"role": "user", "content": text}})
}

fn tool_result(text: &str) -> Value {
    json!({"isSidechain": false, "cwd": CWD, "type": "user", "message": {"role": "user", "content": [{"type": "tool_result", "tool_use_id": "t1", "content": text}]}, "toolUseResult": {}})
}

fn assistant(content: Value) -> Value {
    json!({"parentUuid": "u1", "isSidechain": false, "cwd": CWD, "type": "assistant", "uuid": "a1", "timestamp": "2026-10-20T08:00:01.000Z", "message": {"id": "m1", "model": "claude", "role": "assistant", "content": content}})
}

fn write_claude(root: &Path, n: u64, lines: &[Value]) -> PathBuf {
    let dir = root.join("projects").join(project_dir_name(CWD));
    fs::create_dir_all(&dir).unwrap();
    let file = dir.join(format!("{}.jsonl", uuid(n)));
    let body: Vec<String> = lines.iter().map(Value::to_string).collect();
    fs::write(&file, body.join("\n") + "\n").unwrap();
    file
}

fn claude_file(path: &Path, n: u64) -> TsFile {
    TsFile { agent: TsAgent::Claude, file: path.to_owned(), mtime_ms: 0.0, session_id: Some(uuid(n)) }
}

fn plain(t: &str) -> String {
    crate::mask::mask_secrets(t, "/home/me", "linux")
}

fn scan(f: &TsFile, q: &str) -> Option<SessionHits> {
    let terms = prompt_search_terms(q);
    scan_file(f, &terms, &plain, &|| false)
}

fn line_offset(path: &Path, needle: &str) -> u64 {
    let body = fs::read(path).unwrap();
    let at = memchr::memmem::find(&body, needle.as_bytes()).unwrap();
    memchr::memrchr(b'\n', &body[..at]).map_or(0, |i| i as u64 + 1)
}

#[test]
fn claude_matches_text_tool_names_and_touched_paths_at_the_right_turn() {
    let r = root();
    let path = write_claude(
        &r,
        1,
        &[
            user("first prompt"),
            assistant(json!([{"type": "text", "text": "nothing here"}])),
            user("second prompt about billing"),
            assistant(json!([{"type": "text", "text": "Line one\nThe Paywall screen is fixed\nline three"}, {"type": "tool_use", "id": "t1", "name": "Edit", "input": {"file_path": "/work/app/src/paywall.ts", "old_string": "a", "new_string": "b"}}])),
            tool_result("paywall inside a raw tool result"),
        ],
    );
    let s = scan(&claude_file(&path, 1), "paywall").unwrap();
    assert_eq!(s.cwd, CWD);
    assert_eq!(s.session_id, uuid(1));
    let turn = line_offset(&path, "second prompt about billing");
    assert!(s.hits.iter().all(|h| h.turn == Some(turn)));
    assert_eq!(s.hits[0].kind, Kind::Text);
    assert_eq!(s.hits[0].lines, vec!["The Paywall screen is fixed".to_owned(), "line three".to_owned()]);
    assert_eq!(s.hits[1].kind, Kind::File);
    assert_eq!(s.hits[1].lines, vec!["/work/app/src/paywall.ts".to_owned(), "Edit".to_owned()]);
    assert_eq!(s.hits.len(), 2);
    assert!(turn_bounds(&path, Agent::Claude, turn).unwrap().is_some());
    let tool = scan(&claude_file(&path, 1), "edit").unwrap();
    assert_eq!(tool.hits[0].kind, Kind::Tool);
    assert!(scan(&claude_file(&path, 1), "raw tool result").is_none());
}

#[test]
fn secrets_are_masked_and_never_searchable() {
    let r = root();
    let path = write_claude(
        &r,
        2,
        &[user("go"), assistant(json!([{"type": "text", "text": "deploy key ghp_abcdefghijklmnop1234 for deploy"}, {"type": "text", "text": "home /home/me/notes/deploy.md"}]))],
    );
    let s = scan(&claude_file(&path, 2), "deploy").unwrap();
    let all: String = s.hits.iter().flat_map(|h| h.lines.clone()).collect::<Vec<_>>().join("\n");
    assert!(!all.contains("ghp_"), "{all}");
    assert!(all.contains("[masked]"));
    assert!(all.contains("~/notes/deploy.md"));
    assert!(!all.contains("/home/me"));
    assert!(scan(&claude_file(&path, 2), "abcdefghijklmnop1234").is_none());
}

#[test]
fn per_session_cap_and_sidechain_and_broken_lines() {
    let r = root();
    let mut lines = vec![user("go")];
    for i in 0..10 {
        lines.push(assistant(json!([{"type": "text", "text": format!("widget number {i}")}])));
    }
    let path = write_claude(&r, 3, &lines);
    let s = scan(&claude_file(&path, 3), "widget").unwrap();
    assert_eq!(s.hits.len(), TS_PER_SESSION);

    let side = write_claude(&r, 4, &[user("go"), json!({"isSidechain": true, "cwd": CWD, "type": "assistant", "message": {"content": [{"type": "text", "text": "widget"}]}})]);
    assert!(scan(&claude_file(&side, 4), "widget").is_none());

    let junk = write_claude(&r, 5, &[]);
    fs::write(&junk, [0u8, 159, 146, 150, b'\n', b'{', b'\n', b'x']).unwrap();
    assert!(scan(&claude_file(&junk, 5), "widget").is_none());
    let mixed = write_claude(&r, 7, &[]);
    let mut m = b"{\"type\":\"assistant\",\"message\":{\"content\":[{\"type\":\"text\",\"text\":\"widget\n".to_vec();
    m.extend_from_slice(&[0xff, b'w', b'i', b'd', b'g', b'e', b't', b'\n', b'\n']);
    m.extend_from_slice(format!("{}\n{}", user("go"), assistant(json!([{"type": "text", "text": "widget ok"}]))).as_bytes());
    fs::write(&mixed, m).unwrap();
    let ok = scan(&claude_file(&mixed, 7), "widget").unwrap();
    assert_eq!(ok.hits.len(), 1);
    assert_eq!(ok.hits[0].lines, vec!["widget ok".to_owned()]);
    assert_eq!(ok.hits[0].turn, Some(line_offset(&mixed, "\"content\":\"go\"")));
    let missing = claude_file(&r.join("nope.jsonl"), 6);
    assert!(scan(&missing, "widget").is_none());
}

fn codex_line(ty: &str, payload: Value) -> String {
    json!({"timestamp": "2026-10-20T08:00:00.000Z", "type": ty, "payload": payload}).to_string()
}

#[test]
fn codex_reads_assistant_text_tools_and_patched_paths_not_tool_output() {
    let r = root();
    let id = "0199a1b2-c3d4-7e5f-8a9b-0c1d2e3f4a5b";
    let dir = r.join("sessions/2026/10/20");
    fs::create_dir_all(&dir).unwrap();
    let path = dir.join(format!("rollout-2026-10-20T08-00-00-{id}.jsonl"));
    let lines = [
        codex_line("session_meta", json!({"id": id, "timestamp": "2026-10-20T08:00:00.000Z", "cwd": CWD, "originator": "codex-tui"})),
        codex_line("response_item", json!({"type": "message", "role": "user", "content": [{"type": "input_text", "text": "# AGENTS.md instructions\nrefund"}]})),
        codex_line("response_item", json!({"type": "message", "role": "user", "content": [{"type": "input_text", "text": "fix the refund flow"}]})),
        codex_line("response_item", json!({"type": "message", "role": "assistant", "content": [{"type": "output_text", "text": "Refund flow now retries"}]})),
        codex_line("response_item", json!({"type": "custom_tool_call", "name": "apply_patch", "call_id": "c1", "input": "*** Begin Patch\n*** Update File: src/refund.rs\n@@\n-a\n+b\n*** End Patch"})),
        codex_line("response_item", json!({"type": "function_call_output", "call_id": "c1", "output": "refund secret output"})),
        codex_line("event_msg", json!({"type": "item_completed", "item": {"type": "FileChange", "id": "f1", "changes": {"/work/app/lib/refund_view.dart": {"type": "update", "unified_diff": "@@"}}}})),
    ];
    fs::write(&path, lines.join("\n") + "\n").unwrap();
    let files = list_codex(&r.join("sessions"));
    assert_eq!(files.len(), 1);
    let s = scan(&files[0], "refund").unwrap();
    assert_eq!((s.agent, s.session_id.as_str(), s.cwd.as_str()), (TsAgent::Codex, id, CWD));
    let turn = line_offset(&path, "fix the refund flow");
    assert!(s.hits.iter().all(|h| h.turn == Some(turn)));
    let kinds: Vec<Kind> = s.hits.iter().map(|h| h.kind).collect();
    assert_eq!(kinds, vec![Kind::Text, Kind::File, Kind::File]);
    assert!(turn_bounds(&path, Agent::Codex, turn).unwrap().is_some());
    assert!(scan(&files[0], "secret output").is_none());
}

fn searcher(r: &Path, now: Option<Box<dyn Fn() -> f64 + Send + Sync>>) -> TranscriptSearcher {
    TranscriptSearcher::new(r.join("projects"), Some(r.join("sessions")), TsDeps { now, home: "/home/me".into(), platform: "linux", budget_ms: TS_BUDGET_MS, progress_ms: 0.0 })
}

fn run(s: &TranscriptSearcher, q: &str) -> Vec<Value> {
    let mut events = Vec::new();
    s.start(1, &TsRequest { search_id: "x1".into(), query: q.into() }, &mut |v| events.push(v));
    events
}

#[test]
fn searcher_streams_sessions_and_stops_at_the_session_cap() {
    let r = root();
    for n in 0..(TS_MAX_SESSIONS as u64 + 5) {
        write_claude(&r, 100 + n, &[user("go"), assistant(json!([{"type": "text", "text": "gizmo"}]))]);
    }
    let s = searcher(&r, None);
    let ev = run(&s, "gizmo");
    let done = ev.last().unwrap();
    assert_eq!(done["type"], "transcriptSearch.done");
    assert_eq!(done["payload"]["state"], "capped");
    let got: usize = ev.iter().filter(|e| e["type"] == "transcriptSearch.progress").map(|e| e["payload"]["sessions"].as_array().unwrap().len()).sum();
    assert_eq!(got, TS_MAX_SESSIONS);
    let first = ev.iter().find(|e| e["type"] == "transcriptSearch.progress").unwrap();
    assert_eq!(first["payload"]["sessions"][0]["agent"], "claude");
    assert_eq!(first["payload"]["sessions"][0]["hits"][0]["kind"], "text");
    assert_eq!(run(&s, "   ").last().unwrap()["payload"]["state"], "failed");
}

#[test]
fn searcher_stops_when_the_time_budget_runs_out() {
    let r = root();
    for n in 0..5 {
        write_claude(&r, 200 + n, &[user("go"), assistant(json!([{"type": "text", "text": "nomatch"}]))]);
    }
    let tick = std::sync::Arc::new(AtomicU64::new(0));
    let t = tick.clone();
    let s = searcher(&r, Some(Box::new(move || t.fetch_add(1, Ordering::SeqCst) as f64 * 400.0)));
    let ev = run(&s, "gizmo");
    let done = &ev.last().unwrap()["payload"];
    assert_eq!(done["state"], "timeout");
    assert!(done["filesDone"].as_u64().unwrap() < 5);
}

#[test]
fn a_stop_mid_file_returns_what_was_found() {
    let r = root();
    let path = write_claude(&r, 300, &[user("go"), assistant(json!([{"type": "text", "text": "gizmo"}]))]);
    let calls = Cell::new(0);
    let stop = || {
        calls.set(calls.get() + 1);
        true
    };
    let terms = prompt_search_terms("gizmo");
    assert!(scan_file(&claude_file(&path, 300), &terms, &plain, &stop).is_none());
    assert!(calls.get() >= 1);
}

#[test]
fn snippets_keep_two_lines_and_cut_long_ones() {
    let terms = prompt_search_terms("needle");
    let long = format!("{} needle {}", "a".repeat(400), "b".repeat(400));
    let l = snippet_lines(&format!("intro\n\n{long}"), &terms, TS_LINE_MAX).unwrap();
    assert_eq!(l.len(), 2);
    assert_eq!(l[0], "intro");
    assert!(l[1].contains("needle") && l[1].encode_utf16().count() <= TS_LINE_MAX);
    assert!(snippet_lines("nothing", &terms, TS_LINE_MAX).is_none());
    let big = format!("{}needle{}", "x".repeat(TS_TEXT_WINDOW), "y".repeat(TS_TEXT_WINDOW));
    assert!(window_of(&big, &terms).contains("needle"));
    assert!(window_of(&big, &terms).len() <= TS_TEXT_WINDOW);
}
