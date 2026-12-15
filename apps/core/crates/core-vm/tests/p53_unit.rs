use std::collections::{BTreeMap, BTreeSet};

use core_vm::workspace::close_flow::{asks_for, plan_close, plan_close_now, undo_info, CloseStep, FileSaver, UndoFlow};
use core_vm::workspace::layout::Size;
use core_vm::workspace::layouts::{capture_layout, CaptureOptions, SavedLayout};
use core_vm::workspace::restore::{gone_dirs, last_summary, login_hint_visible, project_name, show_picker, startup_plan, unique_dirs, PickAction, RestoreMode, RestorePicker, RunInfo};
use core_vm::workspace::store::{LastProject, SeqIds};
use core_vm::workspace::{Pane, PaneState, WorkspaceModel, WsEnv, WsStorage};
use serde_json::json;

fn env() -> WsEnv {
    WsEnv { ids: Box::new(SeqIds::default()), now: 1_796_810_400_000.0, canvas: Size { w: 1600.0, h: 900.0 }, ..WsEnv::default() }
}

fn model() -> WorkspaceModel {
    WorkspaceModel::load(&WsStorage::default(), env())
}

fn running(m: &mut WorkspaceModel, key: &str) {
    m.pane_mut(key).unwrap().state = PaneState::Running;
}

fn never_busy(_: &Pane) -> bool {
    false
}

struct Saver {
    results: BTreeMap<String, Result<(), String>>,
    saved: Vec<String>,
}

impl FileSaver for Saver {
    fn save(&mut self, key: &str) -> Option<Result<(), String>> {
        self.saved.push(key.to_string());
        self.results.get(key).cloned()
    }
}

fn opts(name: &str, resume: bool) -> CaptureOptions {
    CaptureOptions { project: "C:/work/a".into(), name: name.into(), resume, ..CaptureOptions::default() }
}

fn inside(p: &Pane) -> bool {
    p.cwd.as_deref().is_some_and(|c| c.starts_with("C:/work/a"))
}

#[test]
fn saved_layout_round_trips_through_open_layout() {
    let mut m = model();
    let a = m.open("claude", Some("C:/work/a"), Some("11111111-2222-4333-8444-555555555555"), true);
    let b = m.open_file("C:/work/a/x.rs", Some(3.0), Some("C:/work/a"), None);
    m.open("shell", Some("C:/work/other"), None, true);
    let draft = capture_layout(&m.tabs, &m.panes, &inside, &opts("  main  ", true)).unwrap();
    assert_eq!(draft.name, "main");
    assert_eq!(draft.panes.len(), 2);
    assert_eq!(draft.panes.values().filter_map(|p| p.resume.clone()).count(), 1);
    let saved = SavedLayout { id: "L1".into(), project: draft.project.clone(), name: draft.name.clone(), panes: draft.panes.clone(), tabs: draft.tabs.clone(), ..SavedLayout::default() };
    assert_eq!(saved.counts().agents, 1);
    let mut fresh = model();
    assert_eq!(fresh.open_layout(&saved.to_open()), draft.tabs.len());
    assert_eq!(fresh.panes.len(), 2);
    assert!(fresh.panes.iter().any(|p| p.preset == "claude" && p.resume.is_some()));
    assert!(fresh.panes.iter().any(|p| p.path.as_deref() == Some("C:/work/a/x.rs")));
    assert!(m.pane(&a).is_some() && m.pane(&b).is_some());
}

#[test]
fn capture_without_a_matching_tab_is_none() {
    let mut m = model();
    m.open("shell", Some("C:/work/other"), None, true);
    assert!(capture_layout(&m.tabs, &m.panes, &inside, &opts("x", false)).is_none());
}

#[test]
fn layout_dialog_helpers() {
    let mut m = model();
    m.open("claude", Some("C:/work/a"), Some("11111111-2222-4333-8444-555555555555"), true);
    let draft = capture_layout(&m.tabs, &m.panes, &inside, &opts("main", true)).unwrap();
    let mut saved = SavedLayout { id: "L1".into(), project: draft.project, name: draft.name, panes: draft.panes, tabs: draft.tabs, ..SavedLayout::default() };
    assert!(saved.keeps_resume());
    let o = saved.overwrite_options();
    assert_eq!((o.id.as_deref(), o.resume, o.open_on_start, o.name.as_str()), (Some("L1"), true, false, "main"));
    assert!(saved.renamed("   ").is_none());
    let renamed = saved.renamed(" new ").unwrap();
    assert_eq!((renamed.id.as_deref(), renamed.name.as_str()), (Some("L1"), "new"));
    assert_eq!(saved.start_toggle_target().as_deref(), Some("L1"));
    saved.open_on_start = Some(true);
    assert_eq!(saved.start_toggle_target(), None);
    assert!(saved.overwrite_options().open_on_start);
}

#[test]
fn close_without_busy_or_dirty_removes_silently() {
    let mut m = model();
    let a = m.open("shell", Some("C:/work/a"), None, true);
    running(&mut m, &a);
    let keys = vec![a.clone()];
    let none = BTreeSet::new();
    assert_eq!(plan_close(&keys, &m.panes, &never_busy, None, false, &none), CloseStep::Remove(keys.clone()));
    assert_eq!(plan_close(&keys, &m.panes, &|_| true, None, false, &none), CloseStep::Ask(keys.clone()));
    let dusting: BTreeSet<String> = keys.iter().cloned().collect();
    assert_eq!(plan_close(&keys, &m.panes, &never_busy, None, false, &dusting), CloseStep::Nothing);
}

#[test]
fn dirty_file_asks_or_saves_first_when_auto_save_is_on() {
    let mut m = model();
    let f = m.open_file("C:/work/a/x.rs", None, Some("C:/work/a"), None);
    m.set_dirty(&f, true);
    let keys = vec![f.clone()];
    let none = BTreeSet::new();
    assert_eq!(plan_close(&keys, &m.panes, &never_busy, None, false, &none), CloseStep::Ask(keys.clone()));
    assert_eq!(plan_close(&keys, &m.panes, &never_busy, None, true, &none), CloseStep::SaveThenClose(keys.clone()));
    assert_eq!(plan_close_now(&keys, &m.panes, &never_busy, None, &none), CloseStep::Ask(keys.clone()));
}

#[test]
fn run_close_hook_makes_a_pane_ask() {
    let mut m = model();
    let r = m.open_run("C:/work/a", None);
    let pane = m.pane(&r).unwrap().clone();
    assert!(!asks_for(&pane, &never_busy, None));
    let hook = |p: &Pane| p.kind == Some(core_vm::workspace::PaneKind::Run);
    assert!(asks_for(&pane, &never_busy, Some(&hook)));
}

#[test]
fn sheet_lists_busy_and_dirty_and_saving_closes_only_when_all_saved() {
    let mut m = model();
    let t = m.open("claude", Some("C:/work/a"), None, true);
    running(&mut m, &t);
    let f1 = m.open_file("C:/work/a/x.rs", None, Some("C:/work/a"), None);
    let f2 = m.open_file("C:/work/a/y.rs", None, Some("C:/work/a"), None);
    m.set_dirty(&f1, true);
    m.set_dirty(&f2, true);
    let busy = |p: &Pane| p.key == t;
    m.request_close(&[t.clone(), f1.clone(), f2.clone()], &|p| busy(p) || p.dirty == Some(true), true);
    let sheet = m.close_sheet(&busy).unwrap();
    assert_eq!((sheet.busy.clone(), sheet.dirty.clone()), (vec![t.clone()], vec![f1.clone(), f2.clone()]));
    let mut saver = Saver { results: BTreeMap::from([(f1.clone(), Ok(())), (f2.clone(), Err("disk full".into()))]), saved: vec![] };
    let failed = m.save_and_close(&mut saver);
    assert_eq!(failed.len(), 1);
    assert_eq!((failed[0].key.clone(), failed[0].error.as_str()), (f2.clone(), "disk full"));
    assert!(m.pending_close.is_some() && m.pane(&f1).is_some());
    saver.results.insert(f2.clone(), Ok(()));
    assert!(m.save_and_close(&mut saver).is_empty());
    assert!(m.pending_close.is_none() && m.pane(&f1).is_none() && m.pane(&t).is_none());
}

#[test]
fn a_file_without_a_saver_reports_unavailable_and_clean_files_are_skipped() {
    let mut m = model();
    let f = m.open_file("C:/work/a/x.rs", None, Some("C:/work/a"), None);
    let clean = m.open_file("C:/work/a/z.rs", None, Some("C:/work/a"), None);
    m.set_dirty(&f, true);
    let mut saver = Saver { results: BTreeMap::new(), saved: vec![] };
    let failed = m.save_all_dirty(&mut saver);
    assert_eq!((failed.len(), failed[0].error.as_str()), (1, "unavailable"));
    assert_eq!(saver.saved, vec![f.clone()]);
    assert!(!saver.saved.contains(&clean));
}

#[test]
fn kill_targets_are_live_terminal_sessions_only() {
    let mut m = model();
    let a = m.open("claude", Some("C:/work/a"), None, true);
    let b = m.open("shell", Some("C:/work/b"), None, true);
    let f = m.open_file("C:/work/a/x.rs", None, Some("C:/work/a"), None);
    for (k, s) in [(&a, "s1"), (&b, "s2")] {
        m.pane_mut(k).unwrap().session_id = Some(s.into());
        running(&mut m, k);
    }
    m.pane_mut(&b).unwrap().state = PaneState::Exited;
    assert_eq!(m.kill_targets(&[a.clone(), b.clone(), f.clone()]), vec!["s1".to_string()]);
}

#[test]
fn undo_flow_shows_new_entries_and_hides_when_gone_or_hidden() {
    let mut u = UndoFlow::default();
    u.on_stack(&[]);
    assert_eq!(u.shown(), None);
    u.on_stack(&[1]);
    assert_eq!(u.shown(), Some(1));
    u.dismiss();
    u.on_stack(&[1]);
    assert_eq!(u.shown(), None);
    u.on_stack(&[1, 2]);
    assert_eq!(u.shown(), Some(2));
    u.on_stack(&[1]);
    assert_eq!(u.shown(), None);
    u.on_stack(&[1, 3]);
    u.on_visible(false);
    assert_eq!(u.shown(), None);
}

#[test]
fn reopen_notes_how_many_shells_come_back_empty() {
    let mut m = model();
    let a = m.open("shell", Some("C:/work/a"), None, true);
    let b = m.open("claude", Some("C:/work/b"), None, true);
    let entry = m.record_closed(&[a, b]).unwrap();
    let info = undo_info(&entry);
    assert_eq!((info.count(), info.shells, info.shell_note()), (2, 1, true));
}

#[test]
fn closed_stack_keeps_the_last_ten_and_reopen_restores_position() {
    let mut m = model();
    let mut keys = Vec::new();
    for i in 0..12 {
        let k = m.open("shell", Some(&format!("C:/work/p{i}")), None, true);
        keys.push(k);
    }
    for k in &keys {
        m.request_close(std::slice::from_ref(k), &never_busy, true);
    }
    assert_eq!(m.closed_stack.len(), 10);
    let back = m.reopen_closed().unwrap();
    assert_eq!(back.keys.len(), 1);
    assert_eq!(m.closed_stack.len(), 9);
}

#[test]
fn restore_mode_defaults_to_ask_and_ignores_junk() {
    assert_eq!(RestoreMode::read(None), RestoreMode::Ask);
    assert_eq!(RestoreMode::read(Some("auto")), RestoreMode::Auto);
    assert_eq!(RestoreMode::read(Some("OFF")), RestoreMode::Ask);
    assert_eq!(RestoreMode::ALL.map(RestoreMode::as_str), ["ask", "auto", "off"]);
    assert!(show_picker(RestoreMode::Ask, true) && !show_picker(RestoreMode::Off, true) && !show_picker(RestoreMode::Ask, false));
}

#[test]
fn startup_plan_restores_automatically_only_on_an_empty_first_window() {
    let run = RunInfo { first: true, unclean: true };
    assert_eq!(startup_plan(RunInfo { first: false, unclean: true }, RestoreMode::Auto, true, true), None);
    let auto = startup_plan(run, RestoreMode::Auto, true, true).unwrap();
    assert_eq!((auto.auto_restore, auto.capture_interrupted, auto.unclean_flag), (true, false, false));
    let ask = startup_plan(run, RestoreMode::Ask, true, true).unwrap();
    assert_eq!((ask.auto_restore, ask.capture_interrupted, ask.unclean_flag), (false, true, true));
    let busy = startup_plan(RunInfo { first: true, unclean: false }, RestoreMode::Auto, true, false).unwrap();
    assert_eq!((busy.auto_restore, busy.capture_interrupted, busy.unclean_flag), (false, false, false));
}

#[test]
fn gone_dirs_pairs_unique_dirs_with_the_exists_answer() {
    let dirs = vec!["C:/a".to_string(), "C:/b".to_string(), "C:/a".to_string()];
    assert_eq!(unique_dirs(&dirs), vec!["C:/a".to_string(), "C:/b".to_string()]);
    assert_eq!(gone_dirs(&dirs, Some(&[Some(false), Some(true)])), BTreeSet::from(["C:/a".to_string()]));
    assert!(gone_dirs(&dirs, Some(&[None, None])).is_empty());
    assert!(gone_dirs(&dirs, None).is_empty());
    assert!(gone_dirs(&[], Some(&[])).is_empty());
}

fn last_model() -> WorkspaceModel {
    let last = json!({
        "at": "2026-12-09T10:00:00.000Z",
        "panes": [
            { "key": "p1", "preset": "claude", "cwd": "C:/a", "resume": "r1" },
            { "key": "p2", "preset": "claude", "cwd": "C:/b", "resume": "r2" },
            { "key": "p3", "preset": "shell", "cwd": "C:/b" }
        ],
        "tabs": [
            { "key": "t1", "root": { "pane": "p1" }, "focus": "p1" },
            { "key": "t2", "root": { "dir": "row", "ratio": 0.5, "a": { "pane": "p2" }, "b": { "pane": "p3" } }, "focus": "p2" }
        ]
    });
    WorkspaceModel::load(&WsStorage { last: Some(last.to_string()), ..WsStorage::default() }, env())
}

#[test]
fn picker_ticks_everything_after_a_crash_and_counts_sessions() {
    let m = last_model();
    let mut p = RestorePicker::new(m.last_projects(), true);
    assert!(p.pickable() && p.all_picked());
    assert_eq!(p.action(), PickAction::Run(3));
    p.toggle("C:/b");
    assert_eq!((p.run_count(), p.action(), p.all_picked()), (1, PickAction::Run(1), false));
    p.toggle_all();
    assert!(p.all_picked());
    p.toggle_all();
    assert_eq!((p.action(), p.result()), (PickAction::LayoutOnly, Some(BTreeSet::new())));
    let calm = RestorePicker::new(m.last_projects(), false);
    assert_eq!(calm.action(), PickAction::LayoutOnly);
    let single = RestorePicker::new(vec![LastProject { key: "k".into(), cwd: None, sessions: 2 }], false);
    assert_eq!(single.result(), None);
}

#[test]
fn summary_names_and_login_hint() {
    let m = last_model();
    let s = last_summary(m.last.as_ref().unwrap());
    assert_eq!((s.tabs, s.panes, s.agents), (2, 3, 2));
    let named = |cwd: Option<&str>| project_name(&LastProject { key: String::new(), cwd: cwd.map(str::to_string), sessions: 0 });
    assert_eq!(named(Some("F:\\work\\orrery\\")).as_deref(), Some("orrery"));
    assert_eq!(named(Some("/")).as_deref(), Some("/"));
    assert_eq!(named(None), None);
    assert!(login_hint_visible(false, true, Some(false)));
    assert!(!login_hint_visible(true, true, Some(false)) && !login_hint_visible(false, false, Some(false)) && !login_hint_visible(false, true, Some(true)) && !login_hint_visible(false, true, None));
}

#[test]
fn restore_last_runs_chosen_projects_and_parks_the_rest() {
    let mut m = last_model();
    let run = BTreeSet::from(["C:/a".to_string()]);
    m.restore_last(Some(&run), Some(&BTreeSet::new()));
    assert_eq!(m.tabs.len(), 2);
    let states: Vec<(String, PaneState)> = m.panes.iter().map(|p| (p.cwd.clone().unwrap_or_default(), p.state)).collect();
    assert!(states.contains(&("C:/a".to_string(), PaneState::Starting)));
    assert_eq!(states.iter().filter(|(c, s)| c == "C:/b" && *s == PaneState::Parked).count(), 2);
    assert!(m.last.is_none());
}

#[test]
fn restore_last_without_a_selection_runs_everything() {
    let mut m = last_model();
    m.restore_last(None, None);
    assert_eq!(m.panes.len(), 3);
    assert!(m.panes.iter().all(|p| p.state != PaneState::Parked));
}
