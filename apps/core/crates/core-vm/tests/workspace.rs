use core_vm::workspace::layout::{group, leaf, leaves, move_group, split, strict, GroupMeta, LayoutNode, SplitDir};
use core_vm::workspace::persist::{parse_saved, write_saved};
use core_vm::workspace::undo::{layout_signature, snapshot_layout, LayoutUndo};
use core_vm::workspace::{project_of, Tab};

fn tab(key: &str, root: LayoutNode, focus: &str, project: Option<&str>) -> Tab {
    Tab { key: key.into(), root, focus: focus.into(), project: project.map(str::to_string), name: None, folded: None, zoom: None }
}

#[test]
fn layout_undo_matches_create_layout_undo() {
    let before = vec![tab("t1", split(SplitDir::Row, 0.5, leaf("a"), leaf("b")), "a", Some("/p"))];
    let after = vec![tab("t1", leaf("a"), "a", Some("/p")), tab("t2", leaf("b"), "b", None)];
    let panes = [("a", None), ("b", Some("/q"))];
    let keys = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();

    let mut undo = LayoutUndo::default();
    let snap = snapshot_layout(&before, panes, Some("a"));
    let sig = layout_signature(&after);
    assert!(undo.record(snap.clone(), &sig));
    assert!(undo.can_undo(&sig, &keys(&["a", "b"])));
    assert!(!undo.can_undo(&layout_signature(&before), &keys(&["a", "b"])));
    assert!(!undo.can_undo(&sig, &keys(&["a", "b", "c"])));
    assert_eq!(undo.take(&sig, &keys(&["a", "b"])), Some(snap.clone()));
    assert!(!undo.can_undo(&sig, &keys(&["a", "b"])));

    let mut undo = LayoutUndo::default();
    assert!(!undo.record(snap.clone(), &snap.sig.clone()));
    assert!(undo.pending().is_none());

    let mut undo = LayoutUndo::default();
    undo.record(snapshot_layout(&before, panes, Some("a")), &layout_signature(&after));
    undo.clear();
    assert!(undo.take(&layout_signature(&after), &keys(&["a", "b"])).is_none());
}

#[test]
fn layout_signature_is_the_web_json() {
    let tabs = vec![tab("t1", split(SplitDir::Row, 0.5, leaf("a"), leaf("b")), "a", Some("/p"))];
    assert_eq!(layout_signature(&tabs), r#"[{"key":"t1","root":{"dir":"row","ratio":0.5,"a":{"pane":"a"},"b":{"pane":"b"}},"focus":"a","project":"/p"}]"#);
}

#[test]
fn move_group_tracks_group_identity_after_the_drop() {
    let g = |p: &str, k: &str| group(GroupMeta::default(), p, leaf(k));
    let root = split(SplitDir::Row, 0.5, g("A", "a"), split(SplitDir::Row, 0.5, g("B", "b"), g("C", "c")));
    let moved = move_group(&root, "A", "C", core_vm::workspace::layout::Edge::Right, &strict);
    assert_eq!(leaves(&moved), ["b", "c", "a"]);
    let back = move_group(&root, "C", "A", core_vm::workspace::layout::Edge::Left, &strict);
    assert_eq!(leaves(&back), ["c", "a", "b"]);
}

#[test]
fn worktree_folder_folds_to_its_repo() {
    assert_eq!(project_of(Some("C:\\work\\app-wt\\feat")).as_deref(), Some("C:\\work\\app"));
    assert_eq!(project_of(Some("/w/app-wt/feat/sub")).as_deref(), Some("/w/app"));
    assert_eq!(project_of(Some("/w/app-wt/")).as_deref(), Some("/w/app-wt/"));
    assert_eq!(project_of(Some("/w/-wt/x")).as_deref(), Some("/w/-wt/x"));
    assert_eq!(project_of(None), None);
}

#[test]
fn saved_workspace_round_trips_byte_for_byte() {
    let text = r#"{"panes":[{"key":"p1","preset":"claude","cwd":"C:\\work\\app","sessionId":"s1","agentSessionId":"00000000-0000-4000-8000-000000000000"},{"key":"p2","preset":"shell","project":"D:\\notes","ranCommand":true,"command":"npm run dev","job":"Login","parked":true},{"key":"p3","preset":"shell","kind":"file","path":"C:\\work\\app\\a.ts","line":12}],"tabs":[{"key":"t1","root":{"dir":"row","ratio":0.42,"a":{"pane":"p1"},"b":{"name":"API","tone":3,"group":"D:\\notes","node":{"pane":"p2"}}},"focus":"p1","project":"C:\\work\\app","name":"Login bug","folded":true},{"key":"t2","root":{"pane":"p3"},"focus":"p3"}],"active":"p1"}"#;
    let saved = parse_saved(text);
    assert_eq!(saved.panes.len(), 3);
    assert_eq!(saved.tabs.len(), 2);
    assert_eq!(write_saved(&saved), text);
}

#[test]
fn saved_workspace_reads_the_legacy_pane_list_and_drops_bad_layouts() {
    let legacy = parse_saved(r#"[{"key":"a","preset":"claude","sessionId":"s"}]"#);
    assert_eq!(legacy.tabs.len(), 1);
    assert_eq!(legacy.tabs[0].key, "ta");
    let bad = parse_saved(r#"{"panes":[],"tabs":[{"key":"t","root":{"dir":"up","ratio":1,"a":{"pane":"a"},"b":{"pane":"b"}},"focus":"a"}],"active":null}"#);
    assert!(bad.tabs.is_empty());
    assert_eq!(parse_saved("not json").panes.len(), 0);
}
