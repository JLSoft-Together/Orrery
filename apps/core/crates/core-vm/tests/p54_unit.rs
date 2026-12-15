use core_vm::workspace::drag::{AllowAll, DragConfig, DragGeom, DragRules, DragSource, DropAction, PaneDrag, PointerMove, TabListBox};
use core_vm::workspace::layout::{Edge, Rect, Size};
use core_vm::workspace::project_sets::{day_of, pair_key, record_day, suggest_pairs, Ordered, ProjectDays, ProjectSet, ProjectSetItem};
use core_vm::workspace::store::SeqIds;
use core_vm::workspace::tab_strip::StripItem;
use core_vm::workspace::{WorkspaceModel, WsEnv, WsStorage};

const A: &str = "/work/Orrery";
const B: &str = "/work/jin-workflow";
const C: &str = "/work/poseme";

fn days_with(entries: &[(&str, &[&str])]) -> ProjectDays {
    let mut days: ProjectDays = Ordered(Vec::new());
    for (day, roots) in entries {
        let roots: Vec<String> = roots.iter().map(|r| r.to_string()).collect();
        days = record_day(&days, day, &roots).0;
    }
    days
}

fn model() -> WorkspaceModel {
    let env = WsEnv { ids: Box::new(SeqIds::default()), now: 1_796_810_400_000.0, canvas: Size { w: 1600.0, h: 900.0 }, ..WsEnv::default() };
    WorkspaceModel::load(&WsStorage::default(), env)
}

fn rect(l: f64, t: f64, r: f64, b: f64) -> Rect {
    Rect { left: l, top: t, right: r, bottom: b }
}

fn geom() -> DragGeom {
    DragGeom {
        canvas: Some(rect(0.0, 40.0, 1000.0, 640.0)),
        strip: Some(rect(0.0, 0.0, 1000.0, 40.0)),
        panes: vec![("a".into(), rect(0.0, 40.0, 500.0, 640.0)), ("b".into(), rect(500.0, 40.0, 1000.0, 640.0))],
        tabs: vec![
            StripItem { key: "t1".into(), left: 0.0, width: 100.0 },
            StripItem { key: "t2".into(), left: 104.0, width: 60.0 },
            StripItem { key: "t3".into(), left: 168.0, width: 80.0 },
        ],
        tab_list: Some(TabListBox { left: 0.0, scroll_left: 0.0 }),
    }
}

fn pane(key: &str) -> DragSource {
    DragSource::Pane { key: key.into(), rail: false }
}

#[test]
fn suggest_pairs_keeps_insertion_order_of_roots() {
    let days = days_with(&[("2026-12-01", &[A, B]), ("2026-12-02", &[A, B, C]), ("2026-12-03", &[A, B]), ("2026-12-04", &[A, C])]);
    let got = suggest_pairs(&days, &[], &[], 3);
    assert_eq!(got.len(), 1);
    assert_eq!((got[0].a.as_str(), got[0].b.as_str(), got[0].days), (A, B, 3));
    assert!(suggest_pairs(&days, &[], &[pair_key(A, B)], 3).is_empty());
    let set = ProjectSet { id: "s".into(), name: "x".into(), items: vec![ProjectSetItem { root: B.into(), layout_id: None }, ProjectSetItem { root: A.into(), layout_id: None }], created_at: String::new() };
    assert!(suggest_pairs(&days, &[set], &[], 3).is_empty());
}

#[test]
fn suggest_pairs_ranks_by_days_then_pair_key() {
    let days = days_with(&[("2026-12-01", &[A, B, C]), ("2026-12-02", &[A, B, C]), ("2026-12-03", &[A, C]), ("2026-12-04", &[A, C])]);
    let got = suggest_pairs(&days, &[], &[], 2);
    assert_eq!(got.iter().map(|p| p.days).collect::<Vec<_>>(), vec![4, 2, 2]);
    assert_eq!(pair_key(&got[0].a, &got[0].b), pair_key(A, C));
}

#[test]
fn record_day_keeps_last_30_days_and_reports_no_change() {
    let mut days: ProjectDays = Ordered(Vec::new());
    for d in 1..=31 {
        days = record_day(&days, &format!("2026-10-{d:02}"), &[A.to_string()]).0;
    }
    days = record_day(&days, "2026-11-01", &[A.to_string()]).0;
    assert_eq!(days.0.len(), 30);
    assert!(days.get("2026-10-01").is_none() && days.get("2026-11-01").is_some());
    let (same, changed) = record_day(&days, "2026-11-01", &[A.to_uppercase()]);
    assert!(!changed);
    assert_eq!(same, days);
}

#[test]
fn day_of_uses_the_local_offset() {
    assert_eq!(day_of(1_796_810_400_000, 0), "2026-12-09");
    assert_eq!(day_of(1_796_860_800_000, 420), "2026-12-10");
    assert_eq!(day_of(1_796_860_800_000, -420), "2026-12-09");
    assert_eq!(day_of(1_796_860_800_000 - 1, 0), "2026-12-09");
}

#[test]
fn drag_starts_after_5px_and_docks_on_an_edge() {
    let mut d = PaneDrag::new();
    let (g, cfg) = (geom(), DragConfig::default());
    assert!(d.down(100.0, 50.0, 1, 0, pane("a")));
    d.moved(PointerMove { x: 103.0, y: 52.0, id: 1, swap_key: false, tab_under: None }, &g, &AllowAll, &cfg);
    assert!(d.source().is_none());
    d.moved(PointerMove { x: 740.0, y: 300.0, id: 1, swap_key: false, tab_under: None }, &g, &AllowAll, &cfg);
    assert!(d.source().is_some());
    assert!(matches!(d.action(), Some(DropAction::Dock { key, edge: Edge::Top }) if key == "b"));
    let p = d.preview().unwrap();
    assert!(p.width > 0.0 && p.edge.is_some());
    let done = d.up(1).unwrap();
    assert_eq!(done.source, pane("a"));
    assert!(matches!(done.action, DropAction::Dock { ref key, .. } if key == "b"));
    assert!(d.source().is_none() && d.preview().is_none() && !d.tracking());
}

#[test]
fn drag_escape_cancels_and_ctrl_swaps() {
    let mut d = PaneDrag::new();
    let (g, cfg) = (geom(), DragConfig::default());
    d.down(100.0, 50.0, 1, 0, pane("a"));
    d.moved(PointerMove { x: 740.0, y: 300.0, id: 1, swap_key: true, tab_under: None }, &g, &AllowAll, &cfg);
    assert_eq!(d.action(), Some(&DropAction::Swap { key: "b".into() }));
    assert!(d.preview().unwrap().edge.is_none());
    d.swap_changed(false, &g, &AllowAll, &cfg);
    assert!(matches!(d.action(), Some(DropAction::Dock { .. })));
    assert!(d.escape());
    assert!(d.up(1).is_none() && d.source().is_none());
    assert!(!d.escape());
}

#[test]
fn drag_to_strip_and_reorder_tabs() {
    let (g, cfg) = (geom(), DragConfig::default());
    let mut d = PaneDrag::new();
    d.down(100.0, 100.0, 1, 0, pane("a"));
    d.moved(PointerMove { x: 300.0, y: 20.0, id: 1, swap_key: false, tab_under: None }, &g, &AllowAll, &cfg);
    assert!(d.to_strip());
    assert_eq!(d.action(), Some(&DropAction::NewTab));
    d.cancel();

    d.down(10.0, 20.0, 2, 0, DragSource::Tab { key: "t1".into() });
    d.moved(PointerMove { x: 150.0, y: 20.0, id: 2, swap_key: false, tab_under: None }, &g, &AllowAll, &cfg);
    assert_eq!(d.action(), Some(&DropAction::Reorder { slot: 2 }));
    assert_eq!(d.caret(), Some(166.0));
    d.moved(PointerMove { x: 40.0, y: 20.0, id: 2, swap_key: false, tab_under: None }, &g, &AllowAll, &cfg);
    assert!(d.action().is_none());
}

#[test]
fn project_and_rail_drags_need_the_canvas() {
    let (g, cfg) = (geom(), DragConfig::default());
    let src = DragSource::Project { key: "k".into(), dir: Some("/x".into()), name: "x".into() };
    let mut d = PaneDrag::new();
    d.down(10.0, 700.0, 1, 0, src);
    d.moved(PointerMove { x: 80.0, y: 700.0, id: 1, swap_key: false, tab_under: None }, &g, &AllowAll, &cfg);
    assert!(d.source().is_none());
    d.moved(PointerMove { x: 300.0, y: 300.0, id: 1, swap_key: false, tab_under: None }, &g, &AllowAll, &cfg);
    assert!(d.source().is_some());
    assert!(!d.down(0.0, 0.0, 9, 0, pane("a")));
    assert!(!PaneDrag::new().down(0.0, 0.0, 1, 2, pane("a")));
}

#[test]
fn compass_center_swaps_and_narrow_target_is_refused() {
    let (mut g, cfg) = (geom(), DragConfig { compass: true, ..DragConfig::default() });
    let mut d = PaneDrag::new();
    d.down(100.0, 100.0, 1, 0, pane("a"));
    d.moved(PointerMove { x: 750.0, y: 340.0, id: 1, swap_key: false, tab_under: None }, &g, &AllowAll, &cfg);
    assert_eq!(d.action(), Some(&DropAction::Swap { key: "b".into() }));
    assert!(d.preview().unwrap().from.is_some());
    d.cancel();
    g.panes[1].1 = rect(500.0, 40.0, 760.0, 640.0);
    d.down(100.0, 100.0, 1, 0, pane("a"));
    d.moved(PointerMove { x: 510.0, y: 340.0, id: 1, swap_key: false, tab_under: None }, &g, &AllowAll, &cfg);
    assert!(d.action().is_none());
    assert!(d.preview().unwrap().bad.is_some());
}

struct Deny;

impl DragRules for Deny {
    fn can_dock_on(&self, _s: &DragSource, key: &str, _swap: bool) -> bool {
        key != "b"
    }

    fn can_spring(&self, _s: &DragSource, tab: &str) -> bool {
        tab == "t2"
    }
}

#[test]
fn rules_block_targets_and_spring_arms_once() {
    let (g, cfg) = (geom(), DragConfig { compass: true, min_pane: None, spring_ms: Some(600) });
    let mut d = PaneDrag::new();
    d.down(100.0, 100.0, 1, 0, pane("a"));
    d.moved(PointerMove { x: 750.0, y: 340.0, id: 1, swap_key: false, tab_under: None }, &g, &Deny, &cfg);
    assert!(d.action().is_none() && d.preview().is_none());
    let arm = d.moved(PointerMove { x: 750.0, y: 340.0, id: 1, swap_key: false, tab_under: Some("t2") }, &g, &Deny, &cfg).unwrap();
    assert_eq!((arm.key.as_str(), arm.ms), ("t2", 600));
    assert!(d.moved(PointerMove { x: 750.0, y: 340.0, id: 1, swap_key: false, tab_under: Some("t2") }, &g, &Deny, &cfg).is_none());
    assert_eq!(d.fire_spring(arm.n + 1), None);
    assert_eq!(d.fire_spring(arm.n).as_deref(), Some("t2"));
    assert!(d.spring().is_none());
    let again = d.moved(PointerMove { x: 750.0, y: 340.0, id: 1, swap_key: false, tab_under: Some("t3") }, &g, &Deny, &cfg);
    assert!(again.is_none() && d.spring().is_none());
}

#[test]
fn insert_into_goes_straight_to_an_awake_pane_and_activates_it() {
    let mut m = model();
    let a = m.open("claude", Some("C:/work/alpha"), None, false);
    let b = m.open("claude", Some("C:/work/beta"), None, false);
    m.insert_into(&a, "hello");
    let req = m.insert_request().unwrap().clone();
    assert_eq!((req.pane_key.as_str(), req.text.as_deref(), req.image), (a.as_str(), Some("hello"), false));
    assert_eq!(m.active_key.as_deref(), Some(a.as_str()));
    m.insert_image(&b);
    assert!(m.insert_request().unwrap().image && m.insert_request().unwrap().id > req.id);
    assert!(m.take_insert().is_some() && m.insert_request().is_none());
}

#[test]
fn insert_into_a_parked_pane_is_deferred_until_delivered() {
    let mut m = model();
    let a = m.open("claude", Some("C:/work/alpha"), None, false);
    m.pane_mut(&a).unwrap().state = core_vm::workspace::PaneState::Parked;
    m.insert_into(&a, "later");
    assert!(m.insert_request().is_none());
    assert!(m.is_sleep_pending(&a));
    m.request_restart(&a);
    assert!(m.restart_request().is_none());
    m.deliver_deferred(&a);
    assert_eq!(m.insert_request().unwrap().text.as_deref(), Some("later"));
    assert_eq!(m.restart_request().unwrap().pane_key, a);
    assert!(!m.is_sleep_pending(&a));
}

#[test]
fn removing_a_pane_drops_its_deferred_requests() {
    let mut m = model();
    let a = m.open("claude", Some("C:/work/alpha"), None, false);
    m.pane_mut(&a).unwrap().state = core_vm::workspace::PaneState::Parked;
    m.insert_into(&a, "x");
    m.remove(&a);
    m.deliver_deferred(&a);
    assert!(m.insert_request().is_none());
}

#[test]
fn launch_shell_with_types_the_keys_into_a_new_shell_pane() {
    let mut m = model();
    let key = m.launch_shell_with("C:/work/alpha", "codex review --uncommitted\r").unwrap();
    let p = m.pane(&key).unwrap();
    assert_eq!(p.preset, "shell");
    assert_eq!(p.type_keys.as_deref(), Some("codex review --uncommitted\r"));
    assert_eq!(p.cwd.as_deref(), Some("C:/work/alpha"));
}

#[test]
fn open_changes_reuses_the_pane_for_the_same_folder() {
    let mut m = model();
    let a = m.open_changes("C:/work/alpha", None, Some("src/a.rs"), None);
    let b = m.open_changes("C:/work/alpha", None, None, None);
    assert_eq!(a, b);
    assert_eq!(m.pane(&a).unwrap().select.as_deref(), Some("src/a.rs"));
}
