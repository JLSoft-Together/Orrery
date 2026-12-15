use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use core_store::TerminalSession;
use core_vm::derive::inbox::{inbox_items, InboxInput, InboxPane, InboxReason};
use core_vm::derive::inbox_answer::{clean_answer_text, menu_sig, AnswerMenu, AnswerMenuItem, MenuKind};
use core_vm::derive::status::{clean_status_text, parse_agent_status};
use serde_json::json;

fn session(v: serde_json::Value) -> Arc<TerminalSession> {
    Arc::new(serde_json::from_value(v).unwrap())
}

#[test]
fn inbox_reads_store_sessions_and_pane_rows() {
    let terminals = vec![
        session(json!({ "id": "w", "title": "w", "status": "waiting", "waitingFor": " Permission Prompt ", "statusSince": "2026-12-01T00:00:00.000Z" })),
        session(json!({ "id": "c", "title": "c", "status": "idle", "cwd": "D:/repo/app/" })),
        session(json!({ "id": "s", "title": "s", "status": "stale", "statusSince": "2026-12-01T00:00:00.000Z" })),
    ];
    let (loops, stuck, done) = (HashMap::new(), HashSet::new(), HashSet::from(["s".to_string()]));
    let roots = vec!["d:\\REPO".to_string()];
    let panes = vec![
        InboxPane { key: "p".into(), terminal_id: Some("w".into()), failed: false, asked: true, since: None },
        InboxPane { key: "q".into(), terminal_id: None, failed: true, asked: false, since: Some(0.0) },
    ];
    let pane_of = |id: &str| (id == "w").then(|| "p".to_string());
    let dismissed = HashMap::new();
    let input = InboxInput {
        terminals: &terminals,
        loops: &loops,
        stuck: &stuck,
        failed_roots: &roots,
        done_unseen: &done,
        notes: None,
        menus: &[],
        clashes: &[],
        panes: &panes,
        pane_of: Some(&pane_of),
        snoozed: None,
        dismissed: &dismissed,
    };
    let items = inbox_items(&input);
    let rows: Vec<(&str, InboxReason, Option<&str>, &str)> =
        items.iter().map(|i| (i.id.as_str(), i.reason, i.pane_key.as_deref(), i.stamp.as_str())).collect();
    assert_eq!(
        rows,
        vec![
            ("w", InboxReason::Permission, Some("p"), "permission|waiting|2026-12-01T00:00:00.000Z"),
            ("c", InboxReason::Checks, None, "checks|idle|"),
            ("pane:q", InboxReason::Failed, Some("q"), "failed|pane|"),
        ]
    );
    assert_eq!(items[2].since, None);
}

#[test]
fn answer_text_and_status_text_follow_js_whitespace() {
    assert_eq!(clean_answer_text("\u{1}\u{2}port\t\u{85}3000\u{feff} "), "port 3000");
    let long = "\u{1f600}".repeat(300);
    assert_eq!(clean_answer_text(&long).encode_utf16().count(), 500);
    assert_eq!(clean_status_text(Some(&json!("a\u{2066}b")), 40), "a b");
    assert!(parse_agent_status("{\"phase\":\"x\"", 1.0).is_none());
}

#[test]
fn menu_sig_hashes_utf16_units() {
    let menu = AnswerMenu {
        kind: MenuKind::Ask,
        agent: "claude".into(),
        items: vec![AnswerMenuItem { index: 1, label: "Đúng \u{1f600}".into(), row: 3, is_other: false, is_submit: false }],
        numbered: true,
    };
    assert_eq!(menu_sig(&menu, "Q?"), "c5a67634");
}
