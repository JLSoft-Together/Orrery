#[allow(dead_code)]
mod common;
#[allow(dead_code)]
mod rd;

use rd::{assert_rows, assert_same, check_fixtures, record, run_pairs, s, sn, Row, Step};
use serde_json::{json, Value};
use ui_api::deepseek::*;
use ui_api::git::fwd::NoArgs;

fn steps() -> Vec<Step> {
    vec![
        s("ccm:deepseek-status", json!([null])),
        s("ccm:deepseek-status", json!([true])),
        s("ccm:deepseek-cancel", json!([])),
        s("ccm:deepseek-login", json!([null])),
        s("ccm:deepseek-login", json!([42])),
        sn("ccm:deepseek-login", json!(["placeholder-credential-0000"])),
        s("ccm:deepseek-logout", json!([])),
        s("ccm:deepseek-telemetry", json!([true])),
        s("ccm:deepseek-telemetry", json!(["yes"])),
        s("ccm:deepseek-check-update", json!([])),
        s("ccm:deepseek-update", json!([])),
        s("ccm:deepseek-install", json!([])),
        s("ccm:deepseek-sync", json!([])),
        s("ccm:deepseek-status", json!([null])),
    ]
}

fn table() -> Vec<Row> {
    vec![
        row!("ccm:deepseek-status", DeepSeekStatusReq, DeepSeekStatus),
        row!("ccm:deepseek-install", NoArgs, DeepSeekResult),
        row!("ccm:deepseek-cancel", NoArgs, bool),
        row!("ccm:deepseek-login", DeepSeekLoginReq, DeepSeekResult),
        row!("ccm:deepseek-logout", NoArgs, DeepSeekResult),
        row!("ccm:deepseek-telemetry", DeepSeekTelemetryReq, DeepSeekResult),
        row!("ccm:deepseek-sync", NoArgs, DeepSeekSyncResult),
        row!("ccm:deepseek-check-update", NoArgs, DeepSeekUpdateCheck),
        row!("ccm:deepseek-update", NoArgs, DeepSeekResult),
    ]
}

fn inline() -> Vec<(&'static str, Value, Value)> {
    let status = json!({"installed": true, "needsDownload": false, "version": "0.8.1", "loggedIn": true, "telemetry": false, "installRoute": "npm", "origin": "npm", "sync": "stale", "syncedAt": 1700000000000u64, "busy": "sync"});
    vec![
        ("ccm:deepseek-status", json!([true]), status),
        ("ccm:deepseek-install", json!([]), json!({"ok": true})),
        ("ccm:deepseek-install", json!([]), json!({"ok": false, "code": "failed", "detail": "exit 1"})),
        ("ccm:deepseek-login", json!(["placeholder"]), json!({"ok": true})),
        ("ccm:deepseek-telemetry", json!([false]), json!({"ok": true})),
        ("ccm:deepseek-check-update", json!([]), json!({"ok": true, "current": "0.8.1", "latest": "0.9.0", "newer": true})),
        ("ccm:deepseek-sync", json!([]), json!({"ok": true, "files": [
            {"id": "agents", "file": "~/.codewhale/AGENTS.md", "action": "create"},
            {"id": "mcp", "file": "~/.codewhale/config.toml", "action": "skip", "reason": "nothingToAdd"}
        ], "mcpAdded": ["figma"]})),
        ("ccm:deepseek-cancel", json!([]), json!(true)),
    ]
}

#[test]
fn typed_handlers_match_the_old_ones() {
    std::env::set_var("CCM_DEEPSEEK_FEATURE", "1");
    let outs = run_pairs(&steps(), false, ui_api::deepseek::register);
    assert_same(&outs);
    record(&outs);
}

#[test]
fn login_request_debug_hides_the_key() {
    use ui_api::args::FromArgs;
    let req = DeepSeekLoginReq::from_args(&[json!("placeholder-credential-0000")]).unwrap();
    assert!(!format!("{req:?}").contains("placeholder"));
}

#[test]
fn event_payload_roundtrips() {
    for ev in [json!({"phase": "install", "line": "npm http fetch"}), json!({"phase": "download", "mb": 3.5, "totalMb": null, "pct": null}), json!({"phase": "download", "mb": 10, "totalMb": 40, "pct": 25})] {
        assert!(rd::resp_rt::<DeepSeekEvent>(&ev).is_empty());
    }
}

#[test]
fn fixtures_roundtrip_through_the_typed_structs() {
    let checked = check_fixtures(&table(), &inline());
    assert!(checked >= 12, "only {checked} fixtures");
}

#[test]
fn every_deepseek_channel_has_a_typed_row() {
    assert_rows(ui_api::deepseek::channels(), &table(), 9);
}
