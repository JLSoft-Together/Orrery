use core_vm::workspace::compact::{CompactState, CompactStep, LocalStamp, COMPACT_STEP_TIMEOUT_MS};
use core_vm::workspace::layout::Size;
use core_vm::workspace::store::{CompactEnv, CompactNotice, CompactTick, SeqIds};
use core_vm::workspace::{PaneState, WorkspaceModel, WsEnv, WsStorage};
use serde_json::{json, Value};

const T0: f64 = 1_796_810_400_000.0;
const FILE: &str = "C:\\work\\A\\.planning\\HANDOFF-2026-12-09-1000.md";

fn tr(k: &str, p: Option<&Value>) -> String {
    match p.and_then(|p| p.get("file")).and_then(Value::as_str) {
        Some(f) => format!("{k}|{f}"),
        None => k.to_string(),
    }
}

fn env<'a>(status: Option<&'a str>, compactions: f64, auto: bool, now: f64) -> CompactEnv<'a> {
    CompactEnv { status, compactions, session_cwd: Some("C:\\work\\A"), name: "A", auto, now, stamp: LocalStamp::from_ms(1_796_810_400_000, 0), t: &tr }
}

fn setup() -> (WorkspaceModel, String) {
    let e = WsEnv { ids: Box::new(SeqIds::default()), now: T0, canvas: Size { w: 1600.0, h: 900.0 }, ..WsEnv::default() };
    let mut m = WorkspaceModel::load(&WsStorage::default(), e);
    let key = m.open("claude", Some("C:\\work\\A"), None, false);
    m.pane_mut(&key).unwrap().state = PaneState::Running;
    (m, key)
}

fn to_compact_step(m: &mut WorkspaceModel, key: &str, auto: bool) {
    assert!(m.compact_start(key, &env(Some("idle"), 0.0, auto, T0)).is_some());
    assert_eq!(m.compact_tick(key, &env(Some("working"), 0.0, auto, T0)), CompactTick::Idle);
    let CompactTick::Check { file } = m.compact_tick(key, &env(Some("idle"), 0.0, auto, T0)) else { panic!("no check") };
    assert_eq!(file, FILE);
    m.compact_file_checked(key, &file, false, &env(Some("idle"), 0.0, auto, T0 + 1.0));
}

fn clear_prefill(m: &mut WorkspaceModel, key: &str) {
    let mut p = serde_json::Map::new();
    for k in ["prefill", "prefillSubmit", "prefillAuto"] {
        p.insert(k.into(), Value::Null);
    }
    m.update(key, &p);
}

fn auto_at(m: &WorkspaceModel, key: &str) -> Option<f64> {
    m.pane(key).unwrap().extra.get("prefillAuto").and_then(Value::as_f64)
}

#[test]
fn a_busy_pane_never_gets_the_handoff_prompt() {
    for status in [Some("working"), Some("waiting"), Some("stale"), Some("unknown"), None] {
        let (mut m, key) = setup();
        assert!(m.compact_start(&key, &env(status, 0.0, true, T0)).is_none(), "{status:?}");
        let p = m.pane(&key).unwrap();
        assert!(p.prefill.is_none() && p.compact.is_none() && p.prefill_submit.is_none());
    }
}

#[test]
fn only_claude_and_codex_term_panes_can_compact() {
    let (mut m, key) = setup();
    assert_eq!(m.compact_state_of(&key, Some("idle")), Some(CompactState::Ready));
    assert_eq!(m.compact_state_of(&key, Some("working")), Some(CompactState::Busy));
    let sh = m.open("shell", Some("C:\\work\\B"), None, false);
    assert_eq!(m.compact_state_of(&sh, Some("idle")), None);
    let f = m.open_file("C:\\work\\B\\x.rs", None, Some("C:\\work\\B"), None);
    assert_eq!(m.compact_state_of(&f, Some("idle")), None);
    assert!(m.compact_start(&sh, &env(Some("idle"), 0.0, true, T0)).is_none());
}

#[test]
fn start_while_running_is_refused_and_keeps_the_flow() {
    let (mut m, key) = setup();
    assert!(m.compact_start(&key, &env(Some("idle"), 0.0, true, T0)).is_some());
    assert_eq!(m.compact_state_of(&key, Some("idle")), Some(CompactState::Running));
    assert!(m.compact_start(&key, &env(Some("idle"), 0.0, true, T0)).is_none());
    let flow = m.compact_flow(&key).unwrap();
    assert_eq!((flow.step, flow.file.as_str(), flow.auto), (CompactStep::Writing, FILE, Some(true)));
}

#[test]
fn a_working_agent_blocks_the_next_step_until_it_is_idle_again() {
    let (mut m, key) = setup();
    m.compact_start(&key, &env(Some("idle"), 0.0, true, T0));
    assert_eq!(m.compact_tick(&key, &env(Some("idle"), 0.0, true, T0)), CompactTick::Idle);
    assert_eq!(m.compact_tick(&key, &env(Some("working"), 0.0, true, T0)), CompactTick::Idle);
    assert_eq!(m.compact_tick(&key, &env(Some("waiting"), 0.0, true, T0)), CompactTick::Idle);
    assert!(m.compact_flow(&key).unwrap().worked);
    assert_eq!(m.pane(&key).unwrap().prefill.as_deref(), Some(&*format!("workspace.compact.prompt|{FILE}")));
    assert!(matches!(m.compact_tick(&key, &env(Some("idle"), 0.0, true, T0)), CompactTick::Check { .. }));
}

#[test]
fn auto_arms_enter_for_compact_then_for_the_resume_line_each_once() {
    let (mut m, key) = setup();
    to_compact_step(&mut m, &key, true);
    let p = m.pane(&key).unwrap();
    assert_eq!((p.prefill.as_deref(), p.prefill_submit), (Some("/compact"), Some(true)));
    assert!(auto_at(&m, &key).unwrap() > 0.0);
    assert_eq!(m.compact_flow(&key).unwrap().step, CompactStep::Compact);
    clear_prefill(&mut m, &key);
    let CompactTick::Resumed(n) = m.compact_tick(&key, &env(Some("idle"), 1.0, true, T0 + 5.0)) else { panic!("no resume") };
    assert_eq!(n.key, "workspace.compact.said.resumedAuto");
    let p = m.pane(&key).unwrap();
    assert_eq!((p.prefill.as_deref(), p.prefill_submit, p.compact.is_none()), (Some(&*format!("workspace.compact.resume|{FILE}")), Some(true), true));
    clear_prefill(&mut m, &key);
    m.compact_tick(&key, &env(Some("working"), 1.0, true, T0 + 6.0));
    m.compact_tick(&key, &env(Some("idle"), 1.0, true, T0 + 7.0));
    assert!(m.pane(&key).unwrap().prefill.is_none());
}

#[test]
fn auto_off_only_fills_in() {
    let (mut m, key) = setup();
    to_compact_step(&mut m, &key, false);
    let p = m.pane(&key).unwrap();
    assert_eq!((p.prefill.as_deref(), p.prefill_submit, auto_at(&m, &key)), (Some("/compact"), None, None));
    let CompactTick::Resumed(n) = m.compact_tick(&key, &env(Some("idle"), 1.0, false, T0)) else { panic!() };
    assert_eq!(n.key, "workspace.compact.said.resumed");
    assert_eq!(m.pane(&key).unwrap().prefill_submit, None);
}

#[test]
fn manual_typing_disarms_enter_and_the_flow_keeps_filling_in() {
    let (mut m, key) = setup();
    to_compact_step(&mut m, &key, true);
    let n = m.compact_stop_auto(&key, "A").unwrap();
    assert_eq!(n.key, "workspace.compact.said.manual");
    let p = m.pane(&key).unwrap();
    assert_eq!((p.prefill.as_deref(), p.prefill_submit, auto_at(&m, &key)), (Some("/compact"), None, None));
    assert_eq!(m.compact_flow(&key).unwrap().auto, Some(false));
    assert!(m.compact_stop_auto(&key, "A").is_none());
    m.compact_tick(&key, &env(Some("idle"), 1.0, true, T0));
    assert_eq!(m.pane(&key).unwrap().prefill_submit, None);
}

#[test]
fn typing_while_the_agent_still_writes_keeps_the_prompt_but_stops_auto() {
    let (mut m, key) = setup();
    m.compact_start(&key, &env(Some("idle"), 0.0, true, T0));
    assert!(m.compact_stop_auto(&key, "A").is_some());
    let p = m.pane(&key).unwrap();
    assert_eq!(p.prefill_submit, Some(true));
    assert_eq!(m.compact_flow(&key).unwrap().auto, Some(false));
}

#[test]
fn cancel_drops_the_armed_compact() {
    let (mut m, key) = setup();
    to_compact_step(&mut m, &key, true);
    let n = m.compact_cancel(&key, "A").unwrap();
    assert_eq!(n, CompactNotice { key: "workspace.compact.said.cancelled".into(), name: "A".into(), file: None });
    let p = m.pane(&key).unwrap();
    assert!((p.prefill.is_none(), p.prefill_submit.is_none(), p.compact.is_none()) == (true, true, true));
    assert!(auto_at(&m, &key).is_none());
    assert!(m.compact_cancel(&key, "A").is_none());
}

#[test]
fn a_step_waiting_over_ten_minutes_falls_back_to_fill_in() {
    let (mut m, key) = setup();
    to_compact_step(&mut m, &key, true);
    let at = auto_at(&m, &key).unwrap();
    let name = |_: &str| "A".to_string();
    let (n, live) = m.compact_sweep(at + COMPACT_STEP_TIMEOUT_MS - 1.0, &name);
    assert!(n.is_empty() && live);
    let (n, live) = m.compact_sweep(at + COMPACT_STEP_TIMEOUT_MS + 1.0, &name);
    assert_eq!(n.len(), 1);
    assert_eq!(n[0].key, "workspace.compact.said.timeout");
    assert!(!live);
    let p = m.pane(&key).unwrap();
    assert_eq!((p.prefill.as_deref(), p.prefill_submit, auto_at(&m, &key)), (Some("/compact"), None, None));
    assert_eq!(m.compact_flow(&key).unwrap().auto, Some(false));
}

#[test]
fn a_missing_handoff_file_keeps_waiting_and_says_so_once() {
    let (mut m, key) = setup();
    m.compact_start(&key, &env(Some("idle"), 0.0, true, T0));
    m.compact_tick(&key, &env(Some("working"), 0.0, true, T0));
    let CompactTick::Check { file } = m.compact_tick(&key, &env(Some("idle"), 0.0, true, T0)) else { panic!() };
    let n = m.compact_file_checked(&key, &file, true, &env(Some("idle"), 0.0, true, T0)).unwrap();
    assert_eq!((n.key.as_str(), n.file.as_deref()), ("workspace.compact.said.missing", Some(FILE)));
    let flow = m.compact_flow(&key).unwrap();
    assert_eq!((flow.step, flow.missing), (CompactStep::Writing, Some(true)));
    assert!(m.pane(&key).unwrap().prefill.as_deref().unwrap().starts_with("workspace.compact.prompt"));
    assert!(m.compact_file_checked(&key, &file, true, &env(Some("idle"), 0.0, true, T0)).is_none());
    assert!(m.compact_file_checked(&key, "other.md", false, &env(Some("idle"), 0.0, true, T0)).is_none());
}

#[test]
fn a_pane_that_is_no_longer_running_drops_its_flow() {
    let (mut m, key) = setup();
    m.compact_start(&key, &env(Some("idle"), 0.0, true, T0));
    m.pane_mut(&key).unwrap().state = PaneState::Exited;
    assert_eq!(m.compact_tick(&key, &env(Some("idle"), 1.0, true, T0)), CompactTick::Idle);
    assert!(m.pane(&key).unwrap().compact.is_none());
    let _ = json!(null);
}
