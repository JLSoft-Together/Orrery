use std::sync::Arc;

use serde_json::json;

use super::*;
use crate::core::ShellKind;
use crate::testing::{temp_core, FakeUi, FakeWorkspace};

#[test]
fn a_failed_start_is_retried_at_most_every_five_seconds() {
    let now = Instant::now();
    assert!(retry_due(None, now));
    assert!(!retry_due(Some(now), now + Duration::from_secs(4)));
    assert!(retry_due(Some(now), now + Duration::from_secs(5)));
}

#[test]
fn a_deleted_config_is_written_again() {
    let dir = crate::config::test_temp_dir().join(format!("orrery-mcp-cfg-{}-{}", std::process::id(), crate::config::random_hex(4)));
    let file = dir.join(CONFIG_FILE);
    let _ = std::fs::remove_dir_all(&dir);
    assert!(write_config(&file));
    std::fs::remove_file(&file).unwrap();
    assert!(write_config(&file));
    assert_eq!(std::fs::read_to_string(&file).unwrap(), MCP_CONFIG_JSON);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn the_config_names_the_env_not_the_token() {
    let v: Value = serde_json::from_str(MCP_CONFIG_JSON).unwrap();
    assert_eq!(v["mcpServers"]["orrery"]["url"], "${ORRERY_API}/mcp");
    assert_eq!(v["mcpServers"]["orrery"]["headers"]["Authorization"], "Bearer ${ORRERY_TOKEN}");
}

#[test]
fn an_offline_workspace_answers_unavailable_like_before() {
    let (core, dir) = temp_core("mcp-offline");
    let ws = Arc::new(FakeWorkspace::new());
    core.attach(Arc::new(FakeUi::new()), ShellKind::Page(ws.clone()));
    let bridge = WorkspaceBridge::new(Arc::downgrade(&core));
    assert_eq!(bridge.ask("session.list", json!({}), "pane-1", 8000), json!({ "ok": false, "error": "unavailable" }));
    let call = ws.calls().remove(0);
    assert_eq!(call.action, WorkspaceAction::SessionList);
    assert_eq!(call.caller, Caller::Mcp { pane: "pane-1".into() });
    assert_eq!(call.caller.to_json(), json!({ "source": "mcp", "pane": "pane-1" }));
    assert_eq!(call.deadline, Duration::from_millis(8000));
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn a_reply_passes_through_and_unknown_actions_fail() {
    let (core, dir) = temp_core("mcp-reply");
    let ws = Arc::new(FakeWorkspace::new().online().reply(WorkspaceAction::RunStatus, json!({ "ok": true, "runs": [] })));
    core.attach(Arc::new(FakeUi::new()), ShellKind::Page(ws.clone()));
    let bridge = WorkspaceBridge::new(Arc::downgrade(&core));
    assert_eq!(bridge.ask("run.status", json!({}), "p", 100), json!({ "ok": true, "runs": [] }));
    assert_eq!(bridge.ask("no.such", json!({}), "p", 100), json!({ "ok": false, "error": "failed" }));
    assert_eq!(ws.calls().len(), 1);
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn a_dropped_core_makes_the_bridge_unavailable() {
    let (core, dir) = temp_core("mcp-drop");
    let bridge = WorkspaceBridge::new(Arc::downgrade(&core));
    drop(core);
    assert_eq!(bridge.ask("session.list", json!({}), "p", 10), json!({ "ok": false, "error": "unavailable" }));
    assert_eq!(bridge.desk("desk:x", json!({})), json!({ "ok": false, "error": "failed" }));
    bridge.note(json!({ "type": "x" }));
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn notes_without_serve_are_dropped_and_desk_calls_fail_without_a_desk() {
    let (core, dir) = temp_core("mcp-note");
    let bridge = WorkspaceBridge::new(Arc::downgrade(&core));
    bridge.note(json!({ "type": "mcp-note" }));
    assert!(core.serve_tap().is_none());
    assert_eq!(bridge.desk("desk:x", json!({})), json!({ "ok": false, "error": "failed" }));
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn the_link_stays_off_until_started_and_lives_on_the_core() {
    let (core, dir) = temp_core("mcp-link");
    assert!(core.mcp_link().is_none());
    core.start_mcp();
    let link = core.mcp_link().expect("mcp link");
    assert!(link.port > 0);
    assert_eq!(link.config.as_deref(), Some(dir.join(CONFIG_FILE).as_path()));
    let (other, other_dir) = temp_core("mcp-link-2");
    other.start_mcp();
    assert_ne!(other.mcp_link().expect("second link").port, link.port);
    drop(other);
    let _ = std::fs::remove_dir_all(dir);
    let _ = std::fs::remove_dir_all(other_dir);
}
