use core_store::model::Provider;
use core_store::{Agent, AgentPatch, TerminalPatch, TerminalSession};
use serde_json::json;

#[test]
fn an_old_deepseek_terminal_still_reads_and_drops_the_session_id_on_write() {
    let t: TerminalSession = serde_json::from_value(json!({
        "id": "deepseek:abc",
        "title": "old",
        "status": "idle",
        "provider": "deepseek",
        "deepseekSessionId": "abc",
        "cwd": "/p"
    }))
    .unwrap();
    assert_eq!(t.provider, Some(Provider::Unknown));
    assert_eq!(t.cwd.as_deref(), Some("/p"));
    let out = serde_json::to_value(&t).unwrap();
    assert!(out.get("deepseekSessionId").is_none());
    assert_eq!(out["provider"], "unknown");
}

#[test]
fn an_old_deepseek_patch_and_agent_still_read() {
    let p: TerminalPatch = serde_json::from_value(json!({ "id": "t", "deepseekSessionId": "abc", "provider": "deepseek" })).unwrap();
    assert_eq!(p.provider, Some(Some(Provider::Unknown)));
    assert!(serde_json::to_value(&p).unwrap().get("deepseekSessionId").is_none());
    let a: Agent = serde_json::from_value(json!({ "id": "a", "terminalId": "t", "role": "main", "status": "idle", "provider": "deepseek" })).unwrap();
    assert_eq!(a.provider, Some(Provider::Unknown));
    let ap: AgentPatch = serde_json::from_value(json!({ "id": "a", "provider": "deepseek" })).unwrap();
    assert_eq!(ap.provider, Some(Some(Provider::Unknown)));
}

#[test]
fn other_unknown_fields_are_still_refused() {
    assert!(serde_json::from_value::<TerminalSession>(json!({ "id": "t", "title": "x", "status": "idle", "bogus": 1 })).is_err());
}
