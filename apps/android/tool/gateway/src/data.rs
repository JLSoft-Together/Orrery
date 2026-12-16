use serde_json::{json, Value};

use crate::role::Role;
use crate::world::{iso, now_ms, PaneState, World, ROOT};

const TABS: [(&str, &str); 2] = [("tab1", "/work/demo"), ("tab2", "/work/api")];

fn pane_json(p: &PaneState) -> Value {
    let status = match p.rail.as_str() {
        "asked" => "waiting",
        "working" => "working",
        _ => "idle",
    };
    let mut v = json!({
        "key": p.key, "kind": "term", "preset": p.agent.unwrap_or("shell"), "title": p.title,
        "agent": p.agent, "cwd": TABS[p.tab].1, "branch": "main", "state": status, "rail": p.rail,
        "sessionId": format!("s{}", &p.key[4..]), "terminalId": p.terminal(), "dirty": false, "busy": p.rail == "working",
    });
    if p.asked() && !p.snoozed {
        v["attention"] = json!("waiting");
        v["waitText"] = json!(p.question.clone().unwrap_or_else(|| "permission".into()));
    }
    if p.rail == "done" {
        v["attention"] = json!("done");
    }
    if p.snoozed {
        v["snoozed"] = json!(true);
    }
    if let Some(q) = &p.question {
        v["question"] = json!(q);
    }
    if let Some(m) = &p.menu {
        v["menu"] = m.clone();
    }
    if let Some(reason) = &p.reason {
        let mut inbox = json!({"reason": reason, "since": iso(p.since)});
        if let Some(f) = p.file {
            inbox["file"] = json!(f);
        }
        if let Some(peer) = p.peer {
            inbox["peer"] = json!(peer);
        }
        v["inbox"] = inbox;
    }
    v
}

pub fn workspace(world: &World) -> Value {
    let tabs: Vec<Value> = TABS
        .iter()
        .enumerate()
        .map(|(i, (key, project))| {
            let panes: Vec<&PaneState> = world.panes.iter().filter(|p| p.tab == i).collect();
            let mut tree = json!({"pane": panes[0].key});
            for p in panes.iter().skip(1) {
                tree = json!({"dir": "row", "ratio": 0.5, "a": tree, "b": {"pane": p.key}});
            }
            json!({
                "key": key, "name": if i == 0 { "demo" } else { "api" }, "project": project, "tree": tree,
                "zoom": null, "folded": false, "panes": panes.iter().map(|p| pane_json(p)).collect::<Vec<_>>(),
            })
        })
        .collect();
    json!({"t": "ws.snapshot", "rev": world.rev, "closedCount": 0, "inbox": true, "tabs": tabs})
}

fn agents(world: &World) -> Vec<Value> {
    let mut out = Vec::new();
    for p in world.panes.iter().filter(|p| p.agent.is_some()) {
        let status = match p.rail.as_str() {
            "asked" => "waiting",
            "working" => "working",
            "failed" => "error",
            "done" => "completed",
            _ => "idle",
        };
        let id = format!("a{}", &p.key[4..]);
        out.push(json!({
            "id": id, "terminalId": p.terminal(), "role": "main", "status": status, "model": "claude-opus-4",
            "currentTool": if p.rail == "working" { "Edit" } else { "" },
            "currentToolSummary": if p.rail == "working" { "lib/main.dart" } else { "" },
            "contextPct": 20 + (p.key.as_bytes()[4] as u64 % 5) * 15, "totalTokens": 12_000 * (p.key.as_bytes()[4] as u64 - 48),
        }));
        if p.rail == "working" {
            out.push(json!({
                "id": format!("{id}s1"), "terminalId": p.terminal(), "role": "subagent", "parentId": id, "status": "working",
                "name": "explorer", "model": "claude-haiku-4", "currentTool": "Grep", "currentToolSummary": "TODO",
                "contextPct": 31, "totalTokens": 5400, "startedAt": iso(now_ms() - 90_000),
            }));
            out.push(json!({
                "id": format!("{id}s2"), "terminalId": p.terminal(), "role": "subagent", "parentId": id, "status": "completed",
                "name": "reviewer", "model": "claude-haiku-4", "contextPct": 12, "totalTokens": 2100,
                "startedAt": iso(now_ms() - 300_000), "completedAt": iso(now_ms() - 120_000),
            }));
        }
    }
    out
}

pub fn snapshot(world: &World) -> Value {
    let terminals: Vec<Value> = world
        .panes
        .iter()
        .map(|p| {
            let status = match p.rail.as_str() {
                "asked" => "waiting",
                "working" => "working",
                "failed" => "error",
                "done" => "completed",
                _ => "idle",
            };
            let mut t = json!({
                "id": p.terminal(), "title": p.title, "status": status, "cwd": TABS[p.tab].1, "provider": p.agent.unwrap_or("shell"),
                "gitBranch": "main", "statusSince": iso(p.since),
            });
            if p.asked() {
                t["waitingFor"] = json!(p.question.clone().unwrap_or_default());
            }
            if p.key == "pane1" {
                t["alias"] = json!("Main agent");
            }
            t
        })
        .collect();
    json!({
        "t": "snapshot", "seq": world.seq,
        "data": {
            "protocolVersion": 1, "terminals": terminals, "agents": agents(world), "activity": [],
            "modelNames": {"claude-opus-4": "Opus 4", "claude-haiku-4": "Haiku 4"},
        },
    })
}

pub fn machine_state(world: &World) -> Value {
    json!({"ok": true, "at": now_ms(), "panes": world.panes.len(), "projects": [
        {"name": "demo", "branch": "main", "ahead": 2, "behind": 0, "handoff": {"name": "HANDOFF-2026-12-17.md", "at": now_ms() - 3_600_000}, "pipeline": 3, "agents": ["pane1", "pane2", "pane7"]},
        {"name": "api", "branch": "feature/auth", "ahead": 0, "behind": 1, "pipeline": 0, "agents": ["pane3", "pane5", "pane6"]},
    ]})
}

pub fn pipeline(_world: &World) -> Value {
    json!({"ok": true, "at": now_ms(), "projects": [
        {"name": "demo", "pane": "pane1",
         "pipelines": [{"id": "pl1", "kind": "release", "args": "--dry", "status": "waiting",
            "phases": [{"id": "audit", "status": "done"}, {"id": "build", "status": "done", "note": "debug build ok"}, {"id": "test", "status": "running"}, {"id": "ship", "status": "todo"}],
            "waiting": {"gate": "approve-ship", "note": "Approve shipping the build"}}],
         "wps": [
            {"n": "1", "report": "DONE", "pane": "pane7", "diff": {"files": 4, "added": 120, "removed": 18, "ahead": 2, "merged": false}},
            {"n": "2", "report": "PARTIAL", "pane": "pane1", "waiting": true, "diff": {"files": 2, "added": 30, "removed": 4, "ahead": 1, "merged": false}},
            {"n": "3", "diff": {"files": 1, "added": 5, "removed": 0, "ahead": 1, "merged": true}}]},
        {"name": "api", "pane": "pane3", "pipelines": [], "wps": [{"n": "7", "report": "BLOCKED", "pane": "pane6"}]},
    ]})
}

pub fn qa_devices(world: &World) -> Value {
    json!({"adb": true, "full": world.role == Role::Full,
        "devices": [
            {"id": "R58M12345AB", "name": "Galaxy Test", "state": "device", "ready": true, "emulator": false, "transport": "usb"},
            {"id": "emulator-5554", "name": "Pixel 8 emu", "state": "device", "ready": true, "emulator": true, "transport": "usb"},
            {"id": "R58M99999ZZ", "name": "Old Phone", "state": "unauthorized", "ready": false, "emulator": false, "transport": "usb"}],
        "apps": [
            {"session": "rs1", "pkg": "dev.demo.app", "name": "Demo", "variant": "debug", "install": true, "size": 41_943_040, "at": now_ms() - 600_000, "cwd": ROOT},
            {"session": "rs2", "pkg": "dev.demo.app", "name": "Demo", "variant": "release-aab", "install": false, "at": now_ms() - 1_200_000, "cwd": ROOT}]})
}
