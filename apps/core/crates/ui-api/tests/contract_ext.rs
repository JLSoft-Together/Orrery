#[allow(dead_code)]
mod common;
#[allow(dead_code)]
mod rd;

use rd::{assert_rows, assert_same, check_fixtures, record, run_pairs, s, sn, Row, Step};
use serde_json::{json, Value};
use ui_api::extensions::*;
use ui_api::wire::StrArg;

const SID: &str = "0f0ce96d-1111-2222-3333-444455556666";

fn write(path: std::path::PathBuf, body: Value) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, serde_json::to_string(&body).unwrap()).unwrap();
}

fn seed() -> String {
    let w = rd::world();
    let home = w.base.join("home");
    let proj = w.proj.to_string_lossy().to_string();
    write(home.join(".claude.json"), json!({"mcpServers": {"figma": {"command": "x"}}, "projects": {proj.clone(): {"mcpServers": {"loc": {"command": "c"}}}}}));
    write(home.join(".claude/settings.json"), json!({"enabledPlugins": {"a@m": true, "b@m": false}}));
    write(w.proj.join(".claude/settings.local.json"), json!({"enabledPlugins": {"c@m": true}}));
    std::fs::create_dir_all(home.join(".claude/skills/alpha")).unwrap();
    let line = json!({"type": "assistant", "message": {"content": [{"type": "tool_use", "id": "t1", "name": "mcp__figma__get", "input": {}}]}}).to_string();
    let t = home.join(".claude/projects/-demo").join(format!("{SID}.jsonl"));
    std::fs::create_dir_all(t.parent().unwrap()).unwrap();
    std::fs::write(t, line + "\n").unwrap();
    proj
}

fn steps(proj: &str) -> Vec<Step> {
    vec![
        s("ccm:ext-status", json!([null])),
        s("ccm:ext-status", json!([proj])),
        sn("ccm:ext-status", json!(["rel"])),
        sn("ccm:ext-status", json!([123])),
        s("ccm:ext-mcp", json!([null, null])),
        sn("ccm:ext-mcp", json!([proj, true])),
        sn("ccm:ext-mcp", json!(["rel", null])),
        s("ccm:ext-project", json!([proj, null])),
        sn("ccm:ext-project", json!([proj, true])),
        s("ccm:ext-project", json!(["rel", null])),
        s("ccm:ext-project-toggle", json!([{"dir": proj, "kind": "plugin", "name": "c@m", "enabled": false}])),
        s("ccm:ext-project-toggle", json!([{"dir": proj, "kind": "mcp", "name": "loc", "enabled": false}])),
        s("ccm:ext-project-toggle", json!([{"dir": proj, "changes": [{"kind": "plugin", "name": "c@m", "enabled": true}]}])),
        s("ccm:ext-project-toggle", json!([{"dir": proj, "kind": "mcp", "name": "orrery", "enabled": false}])),
        s("ccm:ext-project-toggle", json!([{"dir": proj, "kind": "mcp", "name": "loc"}])),
        s("ccm:ext-project", json!([proj, null])),
        s("ccm:ext-session-usage", json!([SID])),
        s("ccm:ext-session-usage", json!(["../etc"])),
        s("ccm:ext-session-usage", json!(["0f0ce96d-0000-0000-0000-000000000000"])),
        s("ccm:ext-install", json!([{"id": "figma", "values": {}, "scope": "user"}])),
        s("ccm:ext-install", json!([{"id": "figma", "values": {}, "scope": "project"}])),
        sn("ccm:ext-install", json!([null])),
        s("ccm:ext-remove", json!([{"kind": "mcp", "name": "figma", "scope": "user"}])),
        s("ccm:ext-remove", json!([{"kind": "plugin", "name": ["a@m", "b@m"], "scope": "user"}])),
        s("ccm:ext-source", json!([{"type": "marketplace", "repo": "owner/repo"}])),
        s("ccm:ext-source", json!([{"type": "mcp", "name": "n", "url": "https://example.com/mcp", "scope": "project"}])),
        s("ccm:ext-source", json!([{"type": "plugin", "ids": ["p@m"], "scope": "user"}])),
        s("ccm:ext-login", json!(["figma", proj])),
        s("ccm:ext-login", json!(["bad name!", null])),
        sn("ccm:ext-login", json!([null, null])),
        s("ccm:ext-login", json!(["figma", null])),
    ]
}

fn table() -> Vec<Row> {
    vec![
        row!("ccm:ext-status", ExtStatusReq, Option<ExtStatus>),
        row!("ccm:ext-mcp", ExtMcpReq, Option<ExtMcpList>),
        row!("ccm:ext-install", ExtInstallReq, ExtResult),
        row!("ccm:ext-remove", ExtRemoveReq, ExtResult),
        row!("ccm:ext-source", ExtSourceReq, ExtSourceOutcome),
        row!("ccm:ext-project", ExtProjectReq, ExtProjectOutcome),
        row!("ccm:ext-project-toggle", ExtProjectToggleReq, ExtResult),
        row!("ccm:ext-session-usage", StrArg, ExtUsageOutcome),
        row!("ccm:ext-login", ExtLoginReq, ExtResult),
    ]
}

fn inline() -> Vec<(&'static str, Value, Value)> {
    let dir = "/p/app";
    vec![
        ("ccm:ext-status", json!([dir]), json!({
            "cli": true, "dir": dir, "prereqs": {"node": true, "uv": false, "docker": true},
            "plugins": [{"id": "a@m", "scope": "user", "enabled": true}], "marketplaces": ["m"],
            "configured": [{"name": "figma", "scopes": ["user", "local"]}],
            "skills": {"user": ["alpha"], "project": []}, "skillDirs": {"user": "/h/.claude/skills", "project": "/p/app/.claude/skills"}
        })),
        ("ccm:ext-mcp", json!([dir, true]), json!({"at": 1700000000000u64, "servers": [
            {"name": "figma", "state": "connected", "scopes": ["user"]},
            {"name": "plugin:gh:gh", "state": "failed", "scopes": [], "plugin": "gh"},
            {"name": "claude.ai Gmail", "state": "needsAuth", "scopes": [], "connector": true}
        ]})),
        ("ccm:ext-install", json!([{"id": "github", "values": {"GITHUB_PAT": "placeholder"}, "scope": "user"}]), json!({"ok": true})),
        ("ccm:ext-install", json!([{"id": "pm-skills", "values": {}, "scope": "local", "dir": dir, "plugins": ["pm-toolkit"]}]), json!({"ok": false, "code": "needsTerminal", "detail": "run it in a terminal"})),
        ("ccm:ext-remove", json!([{"kind": "plugin", "name": ["a@m"], "scope": "user"}]), json!({"ok": true})),
        ("ccm:ext-source", json!([{"type": "marketplace", "repo": "o/r"}]), json!({"ok": true, "marketplace": "r", "plugins": [{"id": "p@r", "name": "p", "marketplace": "r", "description": "d"}]})),
        ("ccm:ext-source", json!([{"type": "mcp", "name": "n", "url": "https://x", "header": "A: b", "scope": "local", "dir": dir}]), json!({"ok": true})),
        ("ccm:ext-project", json!([dir, null]), json!({"ok": true, "dir": dir, "mcp": [
            {"name": "orrery", "scope": "user", "enabled": true, "locked": true},
            {"name": "loc", "scope": "local", "enabled": false}
        ], "plugins": [{"name": "a@m", "enabled": true, "scope": "user"}]})),
        ("ccm:ext-project-toggle", json!([{"dir": dir, "kind": "plugin", "name": "a@m", "enabled": true}]), json!({"ok": true})),
        ("ccm:ext-session-usage", json!([SID]), json!({"ok": true, "total": 3, "servers": {"figma": 2}, "namespaces": {"caveman": 1}})),
        ("ccm:ext-login", json!(["figma", dir]), json!({"ok": true})),
    ]
}

#[test]
fn typed_handlers_match_the_old_ones() {
    let proj = seed();
    let outs = run_pairs(&steps(&proj), false, ui_api::extensions::register);
    assert_same(&outs);
    record(&outs);
}

#[test]
fn request_debug_hides_field_values() {
    use ui_api::args::FromArgs;
    let req = ExtInstallReq::from_args(&[json!({"id": "github", "values": {"GITHUB_PAT": "placeholder-value"}, "scope": "user"})]).unwrap();
    assert!(!format!("{req:?}").contains("placeholder-value"));
}

#[test]
fn fixtures_roundtrip_through_the_typed_structs() {
    let checked = check_fixtures(&table(), &inline());
    assert!(checked >= 20, "only {checked} fixtures");
}

#[test]
fn every_ext_channel_has_a_typed_row() {
    assert_rows(ui_api::extensions::channels(), &table(), 9);
}
