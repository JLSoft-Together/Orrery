use core_vm::workspace::layout::Size;
use core_vm::workspace::pane_life::{kill_plan, Kill, LifeCtx, LifeEffect, PtyEvent, Reconnect, StartPlan, ERR_DISCONNECTED, ERR_GONE, ERR_PRESET, ERR_UNAVAILABLE};
use core_vm::workspace::pane_state::{mcp_missing, plan_refit, BootClock, McpFacts, Refit, BOOT_MAX_MS, BOOT_SLOW_MS, MCP_GRACE_MS};
use core_vm::workspace::store::SeqIds;
use core_vm::workspace::{PaneState, WorkspaceModel, WsEnv, WsStorage};
use serde_json::json;

fn model() -> WorkspaceModel {
    let env = WsEnv { ids: Box::new(SeqIds::default()), now: 1_796_810_400_000.0, canvas: Size { w: 1600.0, h: 900.0 }, ..WsEnv::default() };
    WorkspaceModel::load(&WsStorage::default(), env)
}

fn ready(id: &str, pid: u32, replay: bool) -> PtyEvent {
    PtyEvent::Ready { id: id.into(), pid, cwd: "C:/work/a".into(), replay }
}

fn extra(m: &WorkspaceModel, key: &str, field: &str) -> Option<serde_json::Value> {
    m.pane(key).and_then(|p| p.extra.get(field).cloned())
}

#[test]
fn ready_marks_the_pane_running_and_remembers_the_folder() {
    let mut m = model();
    let k = m.open("claude", Some("C:/work/a"), None, true);
    assert_eq!(m.pane(&k).unwrap().state, PaneState::Starting);
    let fx = m.on_pty_event(&k, ready("s1", 42, false), LifeCtx { visible: true, focused: true, ..LifeCtx::default() });
    let p = m.pane(&k).unwrap();
    assert_eq!((p.state, p.session_id.as_deref()), (PaneState::Running, Some("s1")));
    assert_eq!(extra(&m, &k, "pid"), Some(json!(42)));
    assert_eq!(m.recent_dirs.first().map(String::as_str), Some("C:/work/a"));
    assert_eq!(fx, vec![LifeEffect::ReleaseTicket { ok: true }, LifeEffect::ResizeToView, LifeEffect::Connected(true), LifeEffect::FocusTerm]);
}

#[test]
fn ready_replay_neither_remembers_nor_schedules_typing() {
    let mut m = model();
    let k = m.open("shell", Some("C:/work/a"), None, true);
    let mut patch = serde_json::Map::new();
    patch.insert("pendingCommand".into(), json!("npm run dev"));
    patch.insert("prefill".into(), json!("hello"));
    m.update(&k, &patch);
    let fx = m.on_pty_event(&k, ready("s1", 0, true), LifeCtx { prefill_armed: true, ..LifeCtx::default() });
    assert!(m.recent_dirs.is_empty());
    assert!(!fx.iter().any(|e| matches!(e, LifeEffect::SchedulePending { .. } | LifeEffect::ArmPrefill)));
    assert_eq!(extra(&m, &k, "pid"), None);
}

#[test]
fn typing_is_only_scheduled_for_text_the_owner_queued() {
    let mut m = model();
    let plain = m.open("shell", Some("C:/work/a"), None, true);
    let fx = m.on_pty_event(&plain, ready("s0", 1, false), LifeCtx::default());
    assert!(!fx.iter().any(|e| matches!(e, LifeEffect::SchedulePending { .. } | LifeEffect::ArmPrefill)));
    let queued = m.open("shell", Some("C:/work/b"), None, true);
    let mut patch = serde_json::Map::new();
    patch.insert("pendingCommand".into(), json!("ls"));
    patch.insert("prefill".into(), json!("hi"));
    patch.insert("openTicket".into(), json!("tk"));
    m.update(&queued, &patch);
    let fx = m.on_pty_event(&queued, ready("s1", 1, false), LifeCtx::default());
    assert!(fx.contains(&LifeEffect::SchedulePending { grace_ms: 4000 }) && fx.contains(&LifeEffect::ArmPrefill));
    assert!(m.pane(&queued).unwrap().open_ticket.is_none());
}

#[test]
fn exit_gone_error_and_close_set_the_pane_state() {
    let mut m = model();
    let a = m.open("claude", Some("C:/work/a"), None, true);
    m.on_pty_event(&a, ready("s1", 1, false), LifeCtx::default());
    let fx = m.on_pty_event(&a, PtyEvent::Exit { code: 3 }, LifeCtx::default());
    assert_eq!(fx, vec![LifeEffect::StopBoot, LifeEffect::ResetDev, LifeEffect::ReleaseTicket { ok: false }]);
    assert_eq!((m.pane(&a).unwrap().state, extra(&m, &a, "exitCode")), (PaneState::Exited, Some(json!(3))));

    let b = m.open("claude", Some("C:/work/b"), None, true);
    m.on_pty_event(&b, PtyEvent::Gone, LifeCtx::default());
    assert_eq!((m.pane(&b).unwrap().state, extra(&m, &b, "error")), (PaneState::Gone, Some(json!(ERR_GONE))));

    let c = m.open("claude", Some("C:/work/c"), None, true);
    m.on_pty_event(&c, PtyEvent::Gone, LifeCtx { restored_on_mount: true, ..LifeCtx::default() });
    assert!(m.pane(&c).is_none());

    let d = m.open("claude", Some("C:/work/d"), None, true);
    m.remember("C:/work/d");
    m.on_pty_event(&d, PtyEvent::Error { message: "cwd".into() }, LifeCtx::default());
    assert_eq!((m.pane(&d).unwrap().state, extra(&m, &d, "error")), (PaneState::Error, Some(json!("workspace.error.cwd"))));
    assert!(!m.recent_dirs.iter().any(|x| x == "C:/work/d"));
}

#[test]
fn closed_socket_errors_only_a_live_pane() {
    let mut m = model();
    let a = m.open("claude", Some("C:/work/a"), None, true);
    m.on_pty_event(&a, ready("s1", 1, false), LifeCtx::default());
    m.on_pty_event(&a, PtyEvent::Closed, LifeCtx::default());
    assert_eq!((m.pane(&a).unwrap().state, extra(&m, &a, "error")), (PaneState::Error, Some(json!(ERR_DISCONNECTED))));
    m.on_pty_event(&a, PtyEvent::Exit { code: 0 }, LifeCtx::default());
    m.on_pty_event(&a, PtyEvent::Closed, LifeCtx::default());
    assert_eq!(m.pane(&a).unwrap().state, PaneState::Exited);
    m.on_pty_event(&a, PtyEvent::OpenFailed, LifeCtx::default());
    assert_eq!(extra(&m, &a, "error"), Some(json!(ERR_UNAVAILABLE)));
    m.on_pty_event(&a, PtyEvent::PresetOff, LifeCtx::default());
    assert_eq!(extra(&m, &a, "error"), Some(json!(ERR_PRESET)));
}

#[test]
fn side_events_patch_live_fields() {
    let mut m = model();
    let a = m.open("shell", Some("C:/work/a"), None, true);
    m.on_pty_event(&a, PtyEvent::Branch(Some("main".into())), LifeCtx::default());
    m.on_pty_event(&a, PtyEvent::Cwd(Some("C:/work/a/src".into())), LifeCtx::default());
    m.on_pty_event(&a, PtyEvent::Pid(77), LifeCtx::default());
    let p = m.pane(&a).unwrap();
    assert_eq!((p.branch.as_deref(), p.live_cwd.as_deref()), (Some("main"), Some("C:/work/a/src")));
    assert_eq!(extra(&m, &a, "pid"), Some(json!(77)));
    m.on_pty_event(&a, PtyEvent::Branch(None), LifeCtx::default());
    m.on_pty_event(&a, PtyEvent::Cwd(None), LifeCtx::default());
    assert_eq!(m.pane(&a).unwrap().branch, None);
    assert_eq!(m.pane(&a).unwrap().live_cwd.as_deref(), Some("C:/work/a/src"));
    assert_eq!(m.on_pty_event(&a, PtyEvent::Resized, LifeCtx::default()), vec![LifeEffect::SetSized(true)]);
}

#[test]
fn start_plan_follows_state_and_session() {
    let mut m = model();
    let a = m.open("claude", Some("C:/work/a"), None, true);
    assert_eq!(m.start_plan(&a), Some((StartPlan::Spawn, false)));
    m.on_pty_event(&a, ready("s1", 1, false), LifeCtx::default());
    assert_eq!(m.start_plan(&a), Some((StartPlan::Attach { id: "s1".into() }, true)));
    m.pane_mut(&a).unwrap().state = PaneState::Parked;
    assert_eq!(m.start_plan(&a), Some((StartPlan::Parked, true)));
    assert_eq!(m.start_plan("nope"), None);
}

#[test]
fn reconnect_attaches_or_falls_back_to_restart() {
    let mut m = model();
    let a = m.open("claude", Some("C:/work/a"), None, true);
    assert_eq!(m.begin_reconnect(&a), Some(Reconnect::Restart));
    m.on_pty_event(&a, ready("s1", 1, false), LifeCtx::default());
    m.on_pty_event(&a, PtyEvent::Closed, LifeCtx::default());
    assert_eq!(m.begin_reconnect(&a), Some(Reconnect::Attach { id: "s1".into() }));
    assert_eq!((m.pane(&a).unwrap().state, extra(&m, &a, "error")), (PaneState::Starting, None));
}

#[test]
fn restart_clears_the_session_and_mints_a_new_claude_id() {
    let mut m = model();
    let a = m.open("claude", Some("C:/work/a"), None, true);
    m.on_pty_event(&a, ready("s1", 1, false), LifeCtx::default());
    let kill = m.begin_restart(&a, false);
    assert_eq!(kill, Some(Kill::ById("s1".into())));
    let p = m.pane(&a).unwrap();
    assert_eq!((p.state, p.session_id.clone()), (PaneState::Starting, None));
    assert!(p.minted_session.is_some() && p.minted_session == p.agent_session_id);
}

#[test]
fn restart_keeping_the_session_resumes_it() {
    let mut m = model();
    let a = m.open("claude", Some("C:/work/a"), None, true);
    m.on_pty_event(&a, ready("s1", 1, false), LifeCtx::default());
    let mut patch = serde_json::Map::new();
    patch.insert("agentSessionId".into(), json!("conv-9"));
    m.update(&a, &patch);
    m.begin_restart(&a, true);
    let p = m.pane(&a).unwrap();
    assert_eq!((p.resume.as_deref(), p.agent_session_id.as_deref(), p.minted_session.as_deref()), (Some("conv-9"), Some("conv-9"), None));
}

#[test]
fn restart_of_a_shell_that_ran_claude_comes_back_as_claude() {
    let mut m = model();
    let a = m.open("shell", Some("C:/work/a"), None, true);
    let mut patch = serde_json::Map::new();
    patch.insert("agent".into(), json!("claude"));
    patch.insert("agentSessionId".into(), json!("11111111-2222-4333-8444-555555555555"));
    m.update(&a, &patch);
    m.begin_restart(&a, false);
    let p = m.pane(&a).unwrap();
    assert_eq!((p.preset.as_str(), p.resume.as_deref(), p.agent.clone()), ("claude", Some("11111111-2222-4333-8444-555555555555"), None));
}

#[test]
fn fork_settles_into_the_minted_session() {
    let mut m = model();
    let a = m.open("claude", Some("C:/work/a"), None, true);
    let mut patch = serde_json::Map::new();
    patch.insert("fork".into(), json!(true));
    patch.insert("sessionName".into(), json!("n"));
    patch.insert("resume".into(), json!("old"));
    patch.insert("mintedSession".into(), json!("new"));
    m.update(&a, &patch);
    m.settle_fork(&a);
    let p = m.pane(&a).unwrap();
    assert_eq!((p.fork, p.session_name.clone(), p.resume.clone(), p.agent_session_id.as_deref()), (None, None, None, Some("new")));
}

#[test]
fn kill_plan_prefers_the_open_connection() {
    assert_eq!(kill_plan(Some("s1"), true), Kill::Connection);
    assert_eq!(kill_plan(Some("s1"), false), Kill::ById("s1".into()));
    assert_eq!(kill_plan(Some(""), false), Kill::Nothing);
    assert_eq!(kill_plan(None, false), Kill::Nothing);
}

#[test]
fn boot_clock_stops_on_output_timeout_or_max() {
    let mut c = BootClock::default();
    assert!(!c.tick(10, None));
    c.start(1000);
    assert!(c.tick(1500, Some(&["  ".to_string()])));
    assert!(!c.slow());
    assert!(c.tick(1000 + BOOT_SLOW_MS, None) && c.slow());
    assert!(!c.tick(1500, Some(&["claude v1".to_string()])));
    c.start(0);
    assert!(!c.tick(BOOT_MAX_MS, None) && !c.active());
    c.start(0);
    c.on_output(&["\u{2800}".to_string()]);
    assert!(c.active());
    c.on_output(&["x".to_string()]);
    assert!(!c.active());
}

#[test]
fn mcp_missing_needs_a_running_agent_that_never_called() {
    let mut m = model();
    let a = m.open("claude", Some("C:/work/a"), None, true);
    let facts = McpFacts { has_token: true, called: false, age_ms: MCP_GRACE_MS - 1 };
    assert!(!mcp_missing(m.pane(&a).unwrap(), &facts));
    m.on_pty_event(&a, ready("s1", 1, false), LifeCtx::default());
    let p = m.pane(&a).unwrap().clone();
    assert!(!mcp_missing(&p, &facts));
    assert!(mcp_missing(&p, &McpFacts { age_ms: MCP_GRACE_MS, ..facts }));
    assert!(mcp_missing(&p, &McpFacts { has_token: false, called: false, age_ms: 0 }));
    assert!(!mcp_missing(&p, &McpFacts { called: true, age_ms: MCP_GRACE_MS * 9, ..facts }));
    let sh = m.open("shell", Some("C:/work/b"), None, true);
    m.on_pty_event(&sh, ready("s2", 1, false), LifeCtx::default());
    assert!(!mcp_missing(m.pane(&sh).unwrap(), &McpFacts::default()));
}

#[test]
fn reload_mcp_waits_for_the_owner_click() {
    let mut m = model();
    let a = m.open("claude", Some("C:/work/a"), None, true);
    m.on_pty_event(&a, ready("s1", 1, false), LifeCtx::default());
    assert!(!m.reload_mcp(&a, false));
    assert!(m.take_restart().is_none());
    assert!(m.reload_mcp(&a, true));
    assert_eq!(m.take_restart().map(|r| r.pane_key), Some(a.clone()));
    let sh = m.open("shell", Some("C:/work/b"), None, true);
    m.on_pty_event(&sh, ready("s2", 1, false), LifeCtx::default());
    assert!(!m.reload_mcp(&sh, true));
}

#[test]
fn refit_shrinks_the_server_first_only_on_the_normal_buffer() {
    assert_eq!(plan_refit(100, Some((80, 24)), true, true), Refit::ShrinkFirst { cols: 80, rows: 24, fit_after_ms: 100 });
    assert_eq!(plan_refit(100, Some((80, 24)), false, true), Refit::Fit);
    assert_eq!(plan_refit(100, Some((120, 24)), true, true), Refit::Fit);
    assert_eq!(plan_refit(100, Some((80, 24)), true, false), Refit::Fit);
    assert_eq!(plan_refit(100, None, true, true), Refit::Fit);
}
