use serde_json::{json, Map, Value};

use super::*;
use crate::remote::test_util::{temp_dir, TestHost};
use crate::state::lock;

fn summary() -> Value {
    json!({ "rev": 3, "tabs": [
        { "key": "t1", "panes": [
            { "key": "p1", "kind": "term", "agent": "claude", "cwd": "/work/api/" },
            { "key": "p2", "kind": "term", "agent": "shell", "cwd": "/work/api" },
            { "key": "p3", "kind": "file", "agent": "claude", "cwd": "/work/other" },
            { "key": "p4", "agent": "codex", "cwd": "C:\\work\\web" },
        ] },
        { "key": "t2", "panes": [
            { "key": "bad key", "kind": "term", "agent": "claude", "cwd": "/work/api" },
            { "key": "p5", "kind": "term", "agent": "claude", "cwd": "relative/dir" },
            { "key": "p6", "kind": "term", "agent": "claude", "cwd": "//server/share" },
        ] },
    ] })
}

#[test]
fn projects_come_from_terminal_pane_folders_with_their_agent_panes() {
    let (panes, list) = projects_of(&summary());
    assert_eq!(panes, 7);
    assert_eq!(list, vec![Project { root: "/work/api".into(), agents: vec!["p1".into()] }, Project { root: "C:\\work\\web".into(), agents: vec!["p4".into()] }]);
    assert_eq!(name_of("/work/api"), "api");
    assert_eq!(name_of("C:\\work\\web"), "web");
    let many: Vec<Value> = (0..10).map(|i| json!({ "key": format!("k{i}"), "agent": "claude", "cwd": format!("/w/p{i}") })).collect();
    assert_eq!(projects_of(&json!({ "tabs": [{ "panes": many }] })).1.len(), PROJECTS_MAX);
}

#[test]
fn the_pipeline_count_is_the_phases_not_done_of_a_live_pipeline() {
    assert_eq!(pipeline_left(r#"{"status":"running","phases":[{"id":"a","status":"done"},{"id":"b","status":"running"},{"id":"c","status":"todo"}]}"#), 2);
    assert_eq!(pipeline_left(r#"{"status":"waiting","phases":[{"id":"a","status":"failed"}]}"#), 1);
    assert_eq!(pipeline_left(r#"{"status":"done","phases":[{"id":"a","status":"todo"}]}"#), 0);
    assert_eq!(pipeline_left("not json"), 0);
    let dir = temp_dir("mstate-pipe");
    std::fs::create_dir_all(dir.join(".planning")).unwrap();
    std::fs::write(dir.join(".planning").join("pipeline.json"), r#"{"phases":[{"id":"a","status":"todo"}]}"#).unwrap();
    assert_eq!(read_pipeline(&dir.to_string_lossy()), 1);
    assert_eq!(read_pipeline("/nope/missing"), 0);
}

#[test]
fn git_counts_are_only_sent_with_an_upstream_and_handoffs_only_by_name_and_time() {
    let mut out = Map::new();
    git_fields(&json!({ "ok": true, "branch": "main", "upstream": "origin/main", "ahead": 2, "behind": 1, "entries": [{ "path": "/secret" }] }), &mut out);
    assert_eq!(Value::Object(out), json!({ "branch": "main", "ahead": 2, "behind": 1 }));
    let mut none = Map::new();
    git_fields(&json!({ "ok": true, "branch": "dev", "upstream": null, "ahead": 0, "behind": 0 }), &mut none);
    assert_eq!(Value::Object(none), json!({ "branch": "dev" }));
    let mut denied = Map::new();
    git_fields(&json!({ "ok": false, "error": "denied" }), &mut denied);
    assert!(denied.is_empty());
    assert_eq!(handoff_field(&json!([{ "name": "HANDOFF-2026-12-15.md", "modifiedAt": 5, "bytes": 9 }])), Some(json!({ "name": "HANDOFF-2026-12-15.md", "at": 5 })));
    assert_eq!(handoff_field(&json!([{ "name": "../x.md", "modifiedAt": 5 }])), None);
    assert_eq!(handoff_field(&json!([])), None);
}

#[test]
fn the_reply_asks_git_and_handoffs_per_project_and_never_returns_the_root() {
    let host = TestHost::default();
    *lock(&host.viewer) = Some(Box::new(|_, channel, args, _| match channel {
        "ccm:changes-status" if args[0] == "/work/api" => json!({ "raw": { "ok": true, "branch": "main", "upstream": "o/main", "ahead": 3, "behind": 0 } }),
        "ccm:changes-status" => json!({ "needsConfirm": { "title": "x" } }),
        "ccm:handoff-list" if args[0] == "/work/api" => json!({ "raw": [{ "name": "HANDOFF-a.md", "modifiedAt": 9 }] }),
        _ => json!({ "raw": [] }),
    }));
    let v = reply(&host, "owner", Some(&summary()));
    let projects = &v["raw"]["projects"];
    assert_eq!(v["raw"]["panes"], 7);
    assert_eq!(projects[0], json!({ "name": "api", "branch": "main", "ahead": 3, "behind": 0, "handoff": { "name": "HANDOFF-a.md", "at": 9 }, "pipeline": 0, "agents": ["p1"] }));
    assert_eq!(projects[1], json!({ "name": "web", "pipeline": 0, "agents": ["p4"] }));
    assert!(!v.to_string().contains("/work/api"));
    assert_eq!(reply(&host, "owner", None), json!({ "error": "offline" }));
}
