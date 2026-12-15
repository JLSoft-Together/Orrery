use core_vm::workspace::layout::{Size, SplitDir};
use core_vm::workspace::persist::{LAST_KEY, STORAGE_KEY};
use core_vm::workspace::store::SeqIds;
use core_vm::workspace::{WorkspaceModel, WsAction, WsEnv, WsStorage};
use serde_json::{json, Map, Value};

fn env() -> WsEnv {
    WsEnv { ids: Box::new(SeqIds::default()), now: 1_796_810_400_000.0, canvas: Size { w: 1600.0, h: 900.0 }, ..WsEnv::default() }
}

fn written(writes: &[(String, String)], key: &str) -> Option<String> {
    writes.iter().rev().find(|(k, _)| k == key).map(|(_, v)| v.clone())
}

#[test]
fn saved_workspace_round_trips_byte_for_byte() {
    let mut m = WorkspaceModel::load(&WsStorage::default(), env());
    let a = m.open("claude", Some("C:/work/alpha"), None, false);
    let b = m.split(&a, SplitDir::Row, None, Some("D:/code/beta"), None).unwrap();
    let mut patch = Map::new();
    patch.insert("sessionId".into(), json!("s1"));
    m.dispatch(WsAction::Update { key: a.clone(), patch: patch.clone() });
    patch.insert("sessionId".into(), json!("s2"));
    m.dispatch(WsAction::Update { key: b, patch });
    assert!(m.persist("2026-12-09T10:00:00.000Z"));
    let writes = m.take_writes();
    let session = written(&writes, STORAGE_KEY).unwrap();
    let last = written(&writes, LAST_KEY).unwrap();

    let mut again = WorkspaceModel::load(&WsStorage { session: Some(session.clone()), last: Some(last), ..WsStorage::default() }, env());
    assert_eq!(serde_json::to_string(&again.saved()).unwrap(), session);
    assert!(!again.persist("x"));
    assert!(again.take_writes().is_empty());
}

#[test]
fn load_drops_unusable_panes_and_keeps_unknown_fields() {
    let session = json!({
        "panes": [
            { "key": "p1", "preset": "claude", "sessionId": "s1", "future": { "x": 1 } },
            { "key": "p2", "preset": "claude" },
            { "key": "p3", "preset": "shell", "kind": "changes", "cwd": "rel" }
        ],
        "tabs": [{ "key": "t1", "root": { "dir": "row", "ratio": 2, "a": { "pane": "p1" }, "b": { "pane": "p2" } }, "focus": "p2" }],
        "active": "p2"
    });
    let m = WorkspaceModel::load(&WsStorage { session: Some(session.to_string()), ..WsStorage::default() }, env());
    assert_eq!(m.panes.len(), 1);
    assert_eq!(m.panes[0].extra.get("future"), Some(&json!({ "x": 1 })));
    assert_eq!(m.tabs[0].focus, "p1");
    assert_eq!(m.active_key.as_deref(), Some("p1"));
    assert_eq!(serde_json::to_value(&m.tabs[0].root).unwrap(), json!({ "pane": "p1" }));
}

#[test]
fn bad_storage_loads_empty() {
    for text in ["", "null", "5", "{\"panes\": 3}", "{\"panes\": [], \"tabs\": {}}"] {
        let m = WorkspaceModel::load(&WsStorage { session: Some(text.into()), ..WsStorage::default() }, env());
        assert!(m.panes.is_empty() && m.tabs.is_empty(), "{text}");
    }
    let m = WorkspaceModel::load(&WsStorage { last: Some(Value::Null.to_string()), ..WsStorage::default() }, env());
    assert!(m.last.is_none());
}
