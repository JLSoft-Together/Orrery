use core_vm::derive::rail::RailCluster;
use core_vm::derive::rail_tree::fold::{load_tree_fold, migrate_legacy, parse_tree_fold, serialize_tree_fold, FoldDefault, TreeFold, TREE_VERSION};
use core_vm::derive::rail_tree::{all_ids, build_rail_tree, MachineInput, RailTreeInput, TreeKind, PALETTE_PAGES};
use serde_json::{json, Value};

fn row(key: &str, state: &str, since: f64, extra: Value) -> Value {
    let mut r = json!({ "key": key, "paneKey": key, "tabKey": format!("t-{key}"), "kind": "agent", "pane": { "key": key, "preset": "claude" }, "preset": "claude", "agent": "Claude", "ordinal": "Claude", "state": state, "since": since });
    if let (Some(o), Some(e)) = (r.as_object_mut(), extra.as_object()) {
        for (k, v) in e {
            o.insert(k.clone(), v.clone());
        }
    }
    r
}

fn checkout(key: &str, path: &str, branch: &str, tag: Option<&str>, rows: Vec<Value>) -> Value {
    json!({ "key": key, "path": path, "branch": branch, "tag": tag, "primary": tag.is_none(), "active": false, "rows": rows, "groups": [] })
}

fn cluster(key: &str, live: bool, active: bool, checkouts: Vec<Value>) -> RailCluster {
    serde_json::from_value(json!({ "key": key, "name": key, "root": format!("/w/{key}"), "live": live, "active": active, "checkouts": checkouts, "tabKeys": [], "history": [] })).expect("cluster")
}

fn local<'a>(clusters: &'a [RailCluster]) -> Vec<MachineInput<'a>> {
    vec![MachineInput { id: "local", name: "local", local: true, clusters }]
}

fn ids(tree: &core_vm::derive::rail_tree::RailTree) -> Vec<String> {
    tree.nodes.iter().map(|n| n.id.clone()).collect()
}

fn sample() -> Vec<RailCluster> {
    vec![
        cluster("poker", true, true, vec![checkout("poker", "/w/poker", "main", None, vec![row("a", "working", 1000.0, json!({ "task": "Fix retry", "pane": { "key": "a", "preset": "claude", "launch": { "model": "opus" } } })), row("b", "asked", 500.0, json!({}))])]),
        cluster("ios", true, false, vec![checkout("ios", "/w/ios", "main", None, vec![row("c", "idle", 0.0, json!({}))]), checkout("ios-wt", "/w/ios-fix", "fix/crash", Some("worktree"), vec![row("d", "failed", 200.0, json!({})), row("e", "ended", 100.0, json!({}))])]),
        cluster("old", false, false, vec![checkout("old", "/w/old", "main", None, vec![row("f", "ended", 50.0, json!({}))])]),
    ]
}

#[test]
fn tree_has_four_levels_and_elides_the_worktree_level_for_a_single_checkout() {
    let clusters = sample();
    let machines = local(&clusters);
    let fold = TreeFold::default();
    let tree = build_rail_tree(&RailTreeInput { machines: &machines, fold: &fold, now_ms: 11_000.0, tasks: 0 });
    assert_eq!(ids(&tree), ["m:local", "p:poker", "s:a", "s:b", "p:ios", "w:ios", "s:c", "w:ios-wt", "s:d", "s:e", "p:old"]);
    let depth: Vec<u8> = tree.nodes.iter().map(|n| n.depth).collect();
    assert_eq!(depth, [0, 1, 2, 2, 1, 2, 3, 2, 3, 3, 1]);
    assert_eq!(tree.sessions, 6);
    assert_eq!(tree.needs, 1);
    let kinds: Vec<TreeKind> = tree.nodes.iter().map(|n| n.kind).collect();
    assert_eq!(kinds[4], TreeKind::Project);
    assert_eq!(kinds[5], TreeKind::Worktree);
}

#[test]
fn session_row_shows_dot_agent_model_age_and_counts_roll_up() {
    let clusters = sample();
    let machines = local(&clusters);
    let tree = build_rail_tree(&RailTreeInput { machines: &machines, fold: &TreeFold::default(), now_ms: 11_000.0, tasks: 2 });
    let a = tree.nodes.iter().find(|n| n.id == "s:a").expect("a");
    assert_eq!((a.dot, a.agent.as_deref(), a.model.as_deref(), a.age.as_deref(), a.label.as_str()), (Some("working"), Some("Claude"), Some("opus"), Some("10s"), "Fix retry"));
    let c = tree.nodes.iter().find(|n| n.id == "s:c").expect("c");
    assert_eq!((c.age.as_deref(), c.model.as_deref(), c.dot), (None, None, Some("idle")));
    let e = tree.nodes.iter().find(|n| n.id == "s:e").expect("e");
    assert_eq!((e.dot, e.live), (Some("completed"), false));
    let poker = tree.nodes.iter().find(|n| n.id == "p:poker").expect("poker");
    assert_eq!((poker.sessions, poker.needs, poker.failed), (2, 1, 0));
    let ios = tree.nodes.iter().find(|n| n.id == "p:ios").expect("ios");
    assert_eq!((ios.sessions, ios.needs, ios.failed), (3, 0, 1));
    let machine = &tree.nodes[0];
    assert_eq!((machine.sessions, machine.needs, machine.failed), (6, 1, 1));
}

#[test]
fn remembered_project_is_folded_by_default_and_fold_hides_the_subtree() {
    let clusters = sample();
    let machines = local(&clusters);
    let mut fold = TreeFold::default();
    let tree = build_rail_tree(&RailTreeInput { machines: &machines, fold: &fold, now_ms: 0.0, tasks: 0 });
    let old = tree.nodes.iter().find(|n| n.id == "p:old").expect("old");
    assert!(old.folded && old.expandable);
    assert!(!ids(&tree).contains(&"s:f".to_string()));
    fold.set("p:old", false, true);
    fold.set("p:ios", true, false);
    let tree = build_rail_tree(&RailTreeInput { machines: &machines, fold: &fold, now_ms: 0.0, tasks: 0 });
    assert_eq!(ids(&tree), ["m:local", "p:poker", "s:a", "s:b", "p:ios", "p:old", "s:f"]);
    fold.set("m:local", true, false);
    let tree = build_rail_tree(&RailTreeInput { machines: &machines, fold: &fold, now_ms: 0.0, tasks: 0 });
    assert_eq!(ids(&tree), ["m:local"]);
}

#[test]
fn fold_persists_round_trips_and_ignores_a_stale_version() {
    let mut fold = TreeFold::default();
    fold.set("p:poker", true, false);
    fold.set("p:old", false, true);
    fold.set_scroll(321.7);
    let raw = serialize_tree_fold(&fold);
    assert_eq!(parse_tree_fold(Some(&raw)), Some(fold.clone()));
    assert_eq!(parse_tree_fold(Some(&raw.replace(&format!("\"version\":{TREE_VERSION}"), "\"version\":0"))), None);
    assert_eq!(parse_tree_fold(Some("{nope")), None);
    assert_eq!(parse_tree_fold(None), None);
    assert_eq!(fold.scroll_top, 321.0);
    let mut toggled = TreeFold::default();
    assert!(toggled.toggle("p:x", false));
    assert!(!toggled.toggle("p:x", false));
    assert!(toggled.folded.is_empty() && toggled.opened.is_empty());
    toggled.set("p:gone", true, false);
    toggled.prune(&["p:x".to_string()]);
    assert!(toggled.folded.is_empty());
}

#[test]
fn legacy_mode_maps_to_tree() {
    let legacy = migrate_legacy(Some("status"), Some(r#"["poker","ios"]"#));
    assert_eq!(legacy.default, FoldDefault::Needs);
    assert_eq!(legacy.folded, ["p:poker", "p:ios"]);
    assert_eq!(migrate_legacy(Some("job"), None).default, FoldDefault::Live);
    assert_eq!(migrate_legacy(None, Some("garbage")), TreeFold::default());
    assert_eq!(load_tree_fold(None, Some("status"), None).default, FoldDefault::Needs);
    let current = serialize_tree_fold(&TreeFold { scroll_top: 9.0, ..TreeFold::default() });
    assert_eq!(load_tree_fold(Some(&current), Some("status"), None).scroll_top, 9.0);
    let clusters = sample();
    let machines = local(&clusters);
    let tree = build_rail_tree(&RailTreeInput { machines: &machines, fold: &legacy, now_ms: 0.0, tasks: 0 });
    assert_eq!(ids(&tree), ["m:local", "p:poker", "p:ios", "p:old"]);
}

#[test]
fn needs_default_keeps_only_projects_that_wait_for_you_open() {
    let mut clusters = sample();
    clusters.push(cluster("quiet", true, false, vec![checkout("quiet", "/w/quiet", "main", None, vec![row("q", "idle", 0.0, json!({}))])]));
    let machines = local(&clusters);
    let fold = TreeFold { default: FoldDefault::Needs, ..TreeFold::default() };
    let tree = build_rail_tree(&RailTreeInput { machines: &machines, fold: &fold, now_ms: 0.0, tasks: 0 });
    assert_eq!(ids(&tree), ["m:local", "p:poker", "s:a", "s:b", "p:ios", "w:ios", "s:c", "w:ios-wt", "s:d", "s:e", "p:old", "p:quiet"]);
}

#[test]
fn another_machine_gets_its_own_branch_and_app_pages_carry_badges() {
    let clusters = sample();
    let remote = vec![cluster("web", true, false, vec![checkout("web", "/r/web", "main", None, vec![row("r1", "asked", 1.0, json!({}))])])];
    let machines = vec![MachineInput { id: "local", name: "local", local: true, clusters: &clusters }, MachineInput { id: "mac-mini", name: "Mac mini", local: false, clusters: &remote }];
    let tree = build_rail_tree(&RailTreeInput { machines: &machines, fold: &TreeFold::default(), now_ms: 0.0, tasks: 3 });
    let list = ids(&tree);
    assert!(list.contains(&"m:mac-mini".to_string()) && list.contains(&"s:r1".to_string()));
    assert_eq!(tree.needs, 2);
    let pages: Vec<(&str, Option<usize>)> = tree.pages.iter().map(|p| (p.id, p.badge)).collect();
    assert_eq!(pages, [("search", None), ("inbox", Some(2)), ("tasks", Some(3))]);
    let quiet = build_rail_tree(&RailTreeInput { machines: &[], fold: &TreeFold::default(), now_ms: 0.0, tasks: 0 });
    assert!(quiet.nodes.is_empty());
    assert!(quiet.pages.iter().all(|p| p.badge.is_none()));
    assert_eq!(PALETTE_PAGES, ["usage", "history", "devices", "disk", "extensions", "telegram"]);
    let all = all_ids(&RailTreeInput { machines: &machines, fold: &TreeFold::default(), now_ms: 0.0, tasks: 0 });
    assert!(all.contains(&"w:ios-wt".to_string()) && all.contains(&"s:e".to_string()));
}
