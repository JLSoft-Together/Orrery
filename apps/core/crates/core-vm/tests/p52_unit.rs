use core_vm::workspace::layout::Size;
use core_vm::workspace::store::{SeqIds, SessionTarget, TypedState};
use core_vm::workspace::{WorkspaceModel, WsAction, WsEnv, WsOut, WsStorage};
use serde_json::{json, Map};

fn model() -> WorkspaceModel {
    let env = WsEnv { ids: Box::new(SeqIds::default()), now: 1_796_810_400_000.0, canvas: Size { w: 1600.0, h: 900.0 }, ..WsEnv::default() };
    WorkspaceModel::load(&WsStorage::default(), env)
}

#[test]
fn search_request_gets_a_fresh_id_and_is_taken_once() {
    let mut m = model();
    m.dispatch(WsAction::RequestSearch { query: json!({ "text": "foo" }), root: Some("C:/work/a".into()) });
    let first = m.search_request().unwrap().clone();
    assert_eq!((first.query["text"].as_str(), first.root.as_deref()), (Some("foo"), Some("C:/work/a")));
    m.dispatch(WsAction::RequestSearch { query: json!({ "text": "bar" }), root: None });
    assert!(m.search_request().unwrap().id > first.id);
    assert!(m.take_search().is_some() && m.search_request().is_none());
}

#[test]
fn touch_keeps_the_latest_stamp_per_pane() {
    let mut m = model();
    assert_eq!(m.last_seen("p1"), None);
    m.dispatch(WsAction::Touch { key: "p1".into(), at: 5.0 });
    m.dispatch(WsAction::Touch { key: "p1".into(), at: 9.0 });
    assert_eq!(m.last_seen("p1"), Some(9.0));
}

#[test]
fn recent_tabs_puts_the_active_tab_first_then_most_recently_focused() {
    let mut m = model();
    let a = m.open("claude", Some("C:/work/a"), None, true);
    let b = m.open("claude", Some("C:/work/b"), None, true);
    let c = m.open("claude", Some("C:/work/c"), None, true);
    let tab = |m: &WorkspaceModel, p: &str| m.tabs[m.tab_of(p).unwrap()].key.clone();
    let (ta, tb, tc) = (tab(&m, &a), tab(&m, &b), tab(&m, &c));
    m.pane_mut(&a).unwrap().focused_at = Some(300.0);
    m.pane_mut(&b).unwrap().focused_at = Some(100.0);
    m.pane_mut(&c).unwrap().focused_at = Some(200.0);
    m.activate(&c);
    m.pane_mut(&c).unwrap().focused_at = Some(200.0);
    assert_eq!(m.recent_tabs(&[]), vec![tc.clone(), ta.clone(), tb.clone()]);
    assert_eq!(m.recent_tabs(&[tb.clone(), ta.clone()]), vec![ta, tb]);
}

#[test]
fn last_projects_count_terminal_panes_per_project() {
    let last = json!({
        "at": "2026-12-09T10:00:00.000Z",
        "panes": [
            { "key": "p1", "preset": "claude", "cwd": "C:/a" },
            { "key": "p2", "preset": "shell", "cwd": "C:/a", "home": "C:/h" },
            { "key": "p3", "preset": "claude", "kind": "file", "cwd": "C:/b" },
            { "key": "p4", "preset": "claude", "cwd": "C:/c" }
        ],
        "tabs": [
            { "key": "t1", "root": { "dir": "row", "ratio": 0.5, "a": { "pane": "p1" }, "b": { "pane": "p2" } }, "focus": "p1" },
            { "key": "t2", "root": { "pane": "p3" }, "focus": "p3" },
            { "key": "t3", "root": { "pane": "p4" }, "focus": "p4", "project": "C:/proj" }
        ]
    });
    let m = WorkspaceModel::load(&WsStorage { last: Some(last.to_string()), ..WsStorage::default() }, WsEnv { ids: Box::new(SeqIds::default()), ..WsEnv::default() });
    let got: Vec<(String, usize)> = m.last_projects().into_iter().map(|p| (p.key, p.sessions)).collect();
    assert_eq!(got, vec![("C:/a".to_string(), 2), ("C:/proj".to_string(), 1)]);
    assert_eq!(m.last_moved_dirs(), vec!["C:/a".to_string()]);
}

#[test]
fn a_last_pane_of_a_removed_agent_leaves_the_rest_of_its_tab() {
    let last = json!({
        "panes": [
            { "key": "p1", "preset": "claude", "cwd": "C:/a" },
            { "key": "p2", "preset": "deepseek", "cwd": "C:/a" },
            { "key": "p3", "preset": "deepseek", "cwd": "C:/b" },
            { "key": "p4", "preset": "codex", "cwd": "C:/c" }
        ],
        "tabs": [
            { "key": "t1", "root": { "dir": "row", "ratio": 0.5, "a": { "pane": "p1" }, "b": { "pane": "p2" } }, "focus": "p2" },
            { "key": "t2", "root": { "pane": "p3" }, "focus": "p3" },
            { "key": "t3", "root": { "dir": "row", "ratio": 0.5, "a": { "pane": "p4" }, "b": { "pane": "gone" } }, "focus": "p4" }
        ]
    });
    let mut m = WorkspaceModel::load(&WsStorage { last: Some(last.to_string()), ..WsStorage::default() }, WsEnv { ids: Box::new(SeqIds::default()), ..WsEnv::default() });
    let got: Vec<(String, usize)> = m.last_projects().into_iter().map(|p| (p.key, p.sessions)).collect();
    assert_eq!(got, vec![("C:/a".to_string(), 1)]);
    m.restore_last(None, None);
    assert_eq!(m.panes.iter().map(|p| p.preset.as_str()).collect::<Vec<_>>(), ["claude"]);
}

#[test]
fn typed_state_follows_the_pending_keys_and_give_up_clears_them() {
    let mut m = model();
    let key = m.launch_shell_with("C:/work/a", "ls\r").unwrap();
    assert_eq!(m.typed_state(&key), TypedState::Wait);
    m.dispatch(WsAction::GiveUpTyped(key.clone()));
    assert_eq!(m.typed_state(&key), TypedState::Typed);
    assert_eq!(m.typed_state("nope"), TypedState::Gone);
}

#[test]
fn telegram_wrappers_resolve_the_project_pane() {
    let mut m = model();
    let key = m.open("claude", Some("C:/work/a"), None, false);
    m.pane_mut(&key).unwrap().state = core_vm::workspace::PaneState::Running;
    let target = SessionTarget::default();
    let out = m.telegram_keys("C:/work/a", "1", &target);
    assert_eq!(out, WsOut::Key(key.clone()));
    assert_eq!(m.pane(&key).unwrap().type_keys.as_deref(), Some("1"));
    assert_eq!(m.telegram_keys("C:/work/a", "2", &target), WsOut::Text("busy".into()));
}

#[test]
fn dirty_panes_lists_only_file_panes_marked_dirty() {
    let mut m = model();
    let f = m.open_file("C:/work/a/x.rs", None, Some("C:/work/a"), None);
    let t = m.open("claude", Some("C:/work/a"), None, false);
    m.set_dirty(&f, true);
    m.set_dirty(&t, true);
    assert_eq!(m.dirty_panes(), vec![f.clone()]);
    m.set_dirty(&f, false);
    assert!(m.dirty_panes().is_empty());
    let _ = Map::new();
}
