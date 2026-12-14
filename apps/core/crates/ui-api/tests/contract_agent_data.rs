#[allow(dead_code)]
mod common;
#[allow(dead_code)]
mod rd;

use rd::{assert_rows, assert_same, check_fixtures, record, run_pairs, s, sd, sn, Row, Step};
use serde_json::{json, Value};
use std::time::{Duration, SystemTime};
use ui_api::agent_data::*;
use ui_api::git::fwd::NoArgs;

fn seed() {
    let claude = rd::world().base.join("home/.claude");
    let old = SystemTime::now() - Duration::from_secs(100 * 86400);
    for (rel, text, aged) in [
        ("projects/p1/s1.jsonl", "{\"type\":\"user\"}\n", true),
        ("debug/old.log", "old debug line\n", true),
        ("debug/new.log", "new debug line\n", false),
        ("shell-snapshots/snap.sh", "echo hi\n", true),
        ("settings.json", "{}\n", false),
        ("history.jsonl", "{}\n", false),
        ("mystery.bin", "xx", false),
    ] {
        let file = claude.join(rel);
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(&file, text).unwrap();
        if aged {
            std::fs::File::options().write(true).open(&file).unwrap().set_modified(old).unwrap();
        }
    }
}

fn steps() -> Vec<Step> {
    vec![
        s("ccm:agentdata-state", json!([])),
        s("ccm:agentdata-scan", json!([])),
        s("ccm:agentdata-cancel", json!([])),
        sd("ccm:agentdata-clean", json!([{"agent": "claude", "groups": ["debugLogs"], "olderDays": 0}])),
        s("ccm:agentdata-clean", json!([{"agent": "claude", "groups": ["appCache"], "olderDays": 0}])),
        s("ccm:agentdata-clean", json!([{"agent": "claude", "groups": [], "olderDays": 0}])),
        s("ccm:agentdata-clean", json!([{"agent": "claude", "groups": ["transcripts"], "olderDays": 0}])),
        s("ccm:agentdata-clean", json!([{"agent": "claude", "groups": ["debugLogs"], "olderDays": 5}])),
        s("ccm:agentdata-clean", json!([{"agent": "bogus", "groups": ["debugLogs"], "olderDays": 0}])),
        sn("ccm:agentdata-clean", json!([null])),
        s("ccm:agentdata-strip", json!([{"minDays": 30}])),
        s("ccm:agentdata-strip", json!([{"minDays": 10}])),
        sn("ccm:agentdata-strip", json!([null])),
        s("ccm:agentdata-move", json!([{"agent": "codex"}])),
        s("ccm:agentdata-move", json!([{"agent": "bogus"}])),
        sn("ccm:agentdata-move", json!([null])),
        s("ccm:agentdata-undo", json!([{"agent": "claude"}])),
        s("ccm:agentdata-undo", json!([{"agent": "bogus"}])),
        s("ccm:agentdata-delete-original", json!([{"agent": "claude"}])),
        s("ccm:agentdata-delete-original", json!([{}])),
        s("ccm:agentdata-discard", json!([{"agent": "codex"}])),
        s("ccm:agentdata-discard", json!([{"agent": 3}])),
        s("ccm:res-kill", json!([[]])),
        s("ccm:res-kill", json!([[{"pid": 2, "start": "x"}]])),
        s("ccm:res-kill", json!([[{"pid": 999999, "start": "Mon Jan  1 00:00:00 2024"}]])),
        sn("ccm:res-kill", json!([null])),
        s("ccm:agentdata-state", json!([])),
    ]
}

fn table() -> Vec<Row> {
    vec![
        row!("ccm:agentdata-state", NoArgs, AgentDataState),
        row!("ccm:agentdata-scan", NoArgs, Option<Vec<AgentDataRoot>>),
        row!("ccm:agentdata-cancel", NoArgs, bool),
        row!("ccm:agentdata-clean", AgentDataCleanReq, AgentDataOutcome),
        row!("ccm:agentdata-strip", AgentDataStripReq, AgentDataOutcome),
        row!("ccm:agentdata-move", AgentDataAgentReq, AgentDataOutcome),
        row!("ccm:agentdata-undo", AgentDataAgentReq, AgentDataOutcome),
        row!("ccm:agentdata-delete-original", AgentDataAgentReq, AgentDataOutcome),
        row!("ccm:agentdata-discard", AgentDataAgentReq, AgentDataOutcome),
        row!("ccm:res-kill", ResKillReq, ResKillResult),
    ]
}

fn inline() -> Vec<(&'static str, Value, Value)> {
    let moved = json!({"agent": "claude", "source": "/h/.claude", "target": "/d/.claude", "backup": "/h/.claude.orrery-moved-1", "at": 1700000000000u64, "phase": "linked", "originalDeleted": false});
    let state = json!({"places": [
        {"agent": "claude", "root": "/h/.claude", "exists": true, "linkTarget": "/d/.claude", "move": moved},
        {"agent": "codex", "root": "/h/.codex", "exists": false, "linkTarget": null, "move": null}
    ], "claudeApp": "/h/Claude", "busy": "scan", "recovered": ["codex"]});
    let procs = json!({"ok": false, "error": "running", "procs": [{"pid": 4242, "name": "claude"}]});
    vec![
        ("ccm:agentdata-state", json!([]), state),
        ("ccm:agentdata-clean", json!([{"agent": "claude", "groups": ["debugLogs"], "olderDays": 7}]), json!({"ok": true, "files": 3, "bytes": 2048, "skipped": 1})),
        ("ccm:agentdata-clean", json!([{"agent": "claude", "groups": ["shellSnapshots"], "olderDays": 7}]), procs),
        ("ccm:agentdata-strip", json!([{"minDays": 30}]), json!({"ok": true, "files": 2, "bytes": 99, "skipped": 0, "path": "/b/orrery-transcripts-1"})),
        ("ccm:agentdata-strip", json!([{"minDays": 30}]), json!({"ok": false, "error": "failed", "files": 0, "bytes": 0, "skipped": 2, "path": "/b/x"})),
        ("ccm:agentdata-move", json!([{"agent": "claude"}]), json!({"ok": true, "files": 10, "bytes": 5000, "skipped": 0, "path": "/d/.claude"})),
        ("ccm:agentdata-move", json!([{"agent": "claude"}]), json!({"ok": false, "error": "no-space", "bytes": 5000})),
        ("ccm:agentdata-move", json!([{"agent": "claude"}]), json!({"ok": false, "error": "target-exists", "path": "/d/.claude"})),
        ("ccm:agentdata-undo", json!([{"agent": "claude"}]), json!({"ok": true, "files": 4, "skipped": 0, "path": "/d/.claude"})),
        ("ccm:agentdata-delete-original", json!([{"agent": "claude"}]), json!({"ok": true, "files": 4, "bytes": 800})),
        ("ccm:agentdata-delete-original", json!([{"agent": "claude"}]), json!({"ok": false, "error": "failed", "files": 1, "bytes": 8, "skipped": 2})),
        ("ccm:agentdata-discard", json!([{"agent": "codex"}]), json!({"ok": true})),
        ("ccm:agentdata-scan", json!([]), Value::Null),
        ("ccm:res-kill", json!([[{"pid": 4242, "start": "Mon Jan  1 00:00:00 2024", "label": "dev server"}]]), json!({"ok": true, "killed": 1})),
    ]
}

#[test]
fn typed_handlers_match_the_old_ones() {
    seed();
    let outs = run_pairs(&steps(), false, |desk, env| {
        ui_api::agent_data::register(desk, env);
    });
    assert_same(&outs);
    record(&outs);
}

#[test]
fn progress_payload_roundtrips() {
    for p in [json!({"op": "scan", "files": 3, "bytes": 99}), json!({"op": "move", "agent": "claude", "files": 0, "bytes": 5, "totalBytes": 50, "phase": "copy"})] {
        assert!(rd::resp_rt::<AgentDataProgress>(&p).is_empty());
    }
}

#[test]
fn fixtures_roundtrip_through_the_typed_structs() {
    let checked = check_fixtures(&table(), &inline());
    assert!(checked >= 24, "only {checked} fixtures");
}

#[test]
fn every_agent_data_channel_has_a_typed_row() {
    assert_rows(ui_api::agent_data::channels(), &table(), 10);
}
