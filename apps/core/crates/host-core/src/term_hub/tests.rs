use super::*;

#[test]
fn launches_map_to_hub_messages() {
    let Some(Launch::Attach { id, mode }) = (TermOpen::Attach { id: "p1".into(), view: true }).launch() else { panic!() };
    assert_eq!((id.as_str(), mode), ("p1", AttachMode::View));
    assert!((TermOpen::Attach { id: String::new(), view: false }).launch().is_none());
    let Some(Launch::Spawn(spec)) = (TermOpen::Shell { cwd: Some("/tmp".into()) }).launch() else { panic!() };
    assert_eq!((spec.preset.as_str(), spec.cwd.as_deref()), ("shell", Some("/tmp")));
    let Some(Launch::Spawn(spec)) = (TermOpen::Agent { preset: "claude".into(), cwd: None, model: Some("opus".into()), permission: None, effort: None, resume: None }).launch() else { panic!() };
    assert_eq!(spec.launch.and_then(|l| l.model).as_deref(), Some("opus"));
    assert!((TermOpen::Agent { preset: "rm".into(), cwd: None, model: None, permission: None, effort: None, resume: None }).launch().is_none());
}

#[test]
fn agent_launch_carries_permission_and_effort() {
    let Some(Launch::Spawn(spec)) = (TermOpen::Agent { preset: "claude".into(), cwd: None, model: None, permission: Some("plan".into()), effort: Some("high".into()), resume: None }).launch() else { panic!() };
    let l = spec.launch.expect("opts");
    assert_eq!((l.model, l.permission.as_deref(), l.effort.as_deref()), (None, Some("plan"), Some("high")));
    let Some(Launch::Spawn(spec)) = (TermOpen::Agent { preset: "codex".into(), cwd: None, model: None, permission: Some(String::new()), effort: None, resume: None }).launch() else { panic!() };
    assert!(spec.launch.is_none());
}

#[test]
fn agent_resume_reaches_the_spawn_spec_and_drops_the_launch_flags() {
    let id = "0f8fad5b-d9cb-469f-a165-70867728950e";
    for preset in ["claude", "codex"] {
        let open = TermOpen::Agent { preset: preset.into(), cwd: Some("/r".into()), model: Some("opus".into()), permission: Some("plan".into()), effort: Some("high".into()), resume: Some(id.into()) };
        let Some(Launch::Spawn(spec)) = open.launch() else { panic!() };
        assert_eq!((spec.preset.as_str(), spec.resume.as_deref(), spec.cwd.as_deref()), (preset, Some(id), Some("/r")));
        assert!(spec.launch.is_none());
        let value = spec.to_value(80, 24);
        assert_eq!(value["resume"], id);
        assert!(value.get("launch").is_none());
    }
    let Some(Launch::Spawn(spec)) = (TermOpen::Agent { preset: "claude".into(), cwd: None, model: None, permission: None, effort: None, resume: Some(String::new()) }).launch() else { panic!() };
    assert!(spec.resume.is_none());
    let Some(Launch::Spawn(spec)) = (TermOpen::Agent { preset: "claude".into(), cwd: None, model: Some("opus".into()), permission: None, effort: None, resume: None }).launch() else { panic!() };
    assert!(spec.resume.is_none() && spec.launch.is_some());
    assert!(spec.to_value(80, 24).get("resume").is_none());
}

#[test]
fn the_agent_shim_switch_only_changes_panes_that_would_carry_it() {
    let shim = |open: TermOpen, on: bool| {
        let Launch::Spawn(spec) = with_shim(open.launch().expect("launch"), on) else { panic!() };
        spec.to_value(80, 24).get("shim").cloned()
    };
    let agent = |preset: &str| TermOpen::Agent { preset: preset.into(), cwd: None, model: None, permission: None, effort: None, resume: None };
    let ticket = TermOpen::Ticket { preset: "claude".into(), cwd: None, resume: None, ticket: "tk".into() };
    for open in [agent("claude"), agent("codex"), ticket] {
        assert_eq!(shim(open.clone(), true), Some(json!(true)));
        assert_ne!(shim(open, false), Some(json!(true)));
    }
    assert_eq!((shim(TermOpen::Shell { cwd: None }, true), shim(TermOpen::Shell { cwd: None }, false)), (None, None));
}

#[cfg(not(windows))]
#[test]
fn the_agent_shim_is_on_until_the_owner_turns_it_off() {
    let (core, dir) = crate::testing::temp_core("term-shim");
    let hub = TermHub::new(Arc::downgrade(&core));
    assert!(hub.shim_on());
    core.use_prefs(Arc::new(core_prefs::Prefs::open(&dir).expect("prefs")));
    assert!(hub.shim_on());
    assert!(crate::services::app_flags::set(&core, &[(KEY_SHIM.to_owned(), false)]));
    assert!(!hub.shim_on());
    assert!(crate::services::app_flags::set(&core, &[(KEY_SHIM.to_owned(), true)]));
    assert!(hub.shim_on());
    core.shutdown();
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn a_ticket_open_sends_the_ticket_and_only_known_presets() {
    let open = |preset: &str, ticket: &str| TermOpen::Ticket { preset: preset.into(), cwd: Some("/r".into()), resume: Some("s1".into()), ticket: ticket.into() }.launch();
    let Some(Launch::Spawn(agent)) = open("claude", "tk") else { panic!() };
    let value = agent.to_value(80, 24);
    assert_eq!((&value["open"], &value["resume"], &value["shim"]), (&json!("tk"), &json!("s1"), &json!(true)));
    let Some(Launch::Spawn(shell)) = open("shell", "tk") else { panic!() };
    assert_eq!((shell.open.as_deref(), shell.resume, shell.integrate, shell.shim), (Some("tk"), None, Some(true), None));
    assert!(open("rm", "tk").is_none() && open("claude", "").is_none());
}

#[test]
fn owners_reply_keeps_only_numeric_pids() {
    let reply = json!({ "t": "owners", "owners": { "42": "pane-a", "x": "pane-b", "7": 3 } });
    let got = owners_of(&reply);
    assert_eq!(got.len(), 1);
    assert_eq!(got.get(&42).map(String::as_str), Some("pane-a"));
    assert!(owners_of(&json!({ "t": "other" })).is_empty());
}

#[test]
fn events_end_on_gone_or_disconnect() {
    assert_eq!(map_event(ClientEvent::Gone), Some(TermEvent::Gone));
    assert_eq!(map_event(ClientEvent::Disconnected { code: None }), Some(TermEvent::Closed));
    assert_eq!(map_event(ClientEvent::Exit { code: 3 }), Some(TermEvent::Exit { code: 3 }));
    assert_eq!(map_event(ClientEvent::Pid(5)), None);
    assert_eq!(map_event(ClientEvent::Resized { cols: 90, rows: 30 }), Some(TermEvent::Resized { cols: 90, rows: 30 }));
}

fn runner(view: bool) -> (Runner, Arc<Mutex<Vec<TermEvent>>>, Arc<TermBoard>) {
    let got = Arc::new(Mutex::new(Vec::new()));
    let seen = got.clone();
    let board = Arc::new(TermBoard::default());
    let r = Runner { board: board.clone(), track: Arc::new(Mutex::new(Track::new(80, 24))), sink: Arc::new(move |e| lock(&seen).push(e)), view, own: None, id: None, pending: None, tap: None };
    (r, got, board)
}

fn ready(id: &str, pid: u32) -> ClientEvent {
    ClientEvent::Ready { id: id.into(), preset: "shell".into(), pid, cwd: "/w".into(), replay: false, si: None, account_missing: false }
}

#[test]
fn a_view_reports_the_hub_size_in_ready_and_registers_the_owner() {
    let (mut r, got, board) = runner(true);
    r.on_event(ready("p1", 77));
    assert!(lock(&got).is_empty());
    r.on_event(ClientEvent::Resized { cols: 120, rows: 40 });
    assert_eq!(lock(&got)[0], TermEvent::Ready { id: "p1".into(), pid: 77, cwd: "/w".into(), replay: false, cols: 120, rows: 40 });
    assert_eq!(board.owner_of(77).as_deref(), Some("p1"));
    r.on_event(ClientEvent::Resized { cols: 100, rows: 30 });
    assert_eq!(lock(&got)[1], TermEvent::Resized { cols: 100, rows: 30 });
    assert!(r.on_event(ClientEvent::Gone));
    r.finish();
    assert!(board.owner_of(77).is_none());
}

#[test]
fn an_own_pane_is_ready_at_once_and_data_before_resize_flushes_a_view() {
    let (mut r, got, _) = runner(false);
    r.on_event(ready("p2", 5));
    assert!(matches!(lock(&got)[0], TermEvent::Ready { cols: 80, rows: 24, .. }));
    let (mut v, got, _) = runner(true);
    v.on_event(ready("p3", 6));
    v.on_event(ClientEvent::Data(term_core::flow::Chunk::plain(b"hi")));
    let list = lock(&got).clone();
    assert!(matches!(list[0], TermEvent::Ready { cols: 80, rows: 24, .. }));
    assert_eq!(list[1], TermEvent::Data(b"hi".to_vec()));
}

#[test]
fn shell_marks_reach_the_sink_and_a_reattach_resets_them() {
    let (mut r, got, _) = runner(false);
    r.on_event(ClientEvent::Ready { id: "p4".into(), preset: "shell".into(), pid: 9, cwd: "/w".into(), replay: false, si: Some("n1".into()), account_missing: false });
    r.on_event(ClientEvent::Data(term_core::flow::Chunk::plain(b"\x1b]633;A\x07$ \x1b]633;B\x07\x1b]633;E;false;n1\x07\x1b]633;C\x07\r\n\x1b]633;D;1\x07")));
    let marks: Vec<MarksDelta> = lock(&got).iter().filter_map(|e| if let TermEvent::Marks(m) = e { Some(m.clone()) } else { None }).collect();
    assert!(marks.iter().any(|m| m.finished.len() == 1 && m.bookmarks.len() == 1 && m.history.len() == 1), "{marks:?}");
    r.on_event(ClientEvent::Reattaching { attempt: 1 });
    let last = lock(&got).last().cloned();
    assert!(matches!(last, Some(TermEvent::Marks(m)) if m.bookmarks_dropped.len() == 1));
}

#[test]
fn answer_keys_take_only_a_plain_numbered_choice() {
    let menu = TermMenu {
        kind: TermMenuKind::Permission,
        agent: "claude",
        items: vec![
            TermMenuItem { index: 1, label: "Yes".into(), row: 1, selected: true, checked: None, is_other: false, is_submit: false },
            TermMenuItem { index: 2, label: "Other".into(), row: 2, selected: false, checked: None, is_other: true, is_submit: false },
        ],
        highlighted: Some(1),
        numbered: true,
        confident: true,
        first_row: 1,
        last_row: 2,
    };
    assert_eq!(answer_keys(&menu, 0).unwrap(), b"1".to_vec());
    assert!(answer_keys(&menu, 1).is_err());
    assert!(answer_keys(&menu, 5).is_err());
    let c = menu_choices("p", &BoardMenu { menu, question: "Go?".into(), since_ms: 3 });
    assert_eq!((c.owner.as_str(), c.items.len(), c.since_ms), ("p", 2, 3));
}

#[test]
fn answer_menu_refuses_once_the_menu_on_screen_changed() {
    let menu = TermMenu {
        kind: TermMenuKind::Permission,
        agent: "claude",
        items: vec![
            TermMenuItem { index: 1, label: "Yes".into(), row: 1, selected: true, checked: None, is_other: false, is_submit: false },
            TermMenuItem { index: 2, label: "No".into(), row: 2, selected: false, checked: None, is_other: false, is_submit: false },
        ],
        highlighted: Some(1),
        numbered: true,
        confident: true,
        first_row: 1,
        last_row: 2,
    };
    let pane = |running: bool, m: Option<TermMenu>| BoardPane { id: "p".into(), pid: 1, running, screen: ScreenAsk::Menu, menu: m.map(|menu| BoardMenu { menu, question: "Go?".into(), since_ms: 0 }) };
    assert!(menu_unchanged(&menu, Some(&pane(true, Some(menu.clone())))));
    assert!(!menu_unchanged(&menu, None));
    assert!(!menu_unchanged(&menu, Some(&pane(true, None))));
    assert!(!menu_unchanged(&menu, Some(&pane(false, Some(menu.clone())))));
    let mut moved = menu.clone();
    moved.items[0].selected = false;
    moved.items[1].selected = true;
    assert!(!menu_unchanged(&menu, Some(&pane(true, Some(moved)))));
    let mut other = menu.clone();
    other.items[1].label = "No, and tell Claude".into();
    assert!(!menu_unchanged(&menu, Some(&pane(true, Some(other)))));
}

#[test]
fn a_hub_without_the_core_binary_cannot_open() {
    let (core, dir) = crate::testing::temp_core("term-hub");
    let hub = TermHub::new(Arc::downgrade(&core));
    let err = hub.open(&TermOpen::Shell { cwd: None }, 80, 24, Arc::new(|_| {})).err().unwrap_or_default();
    assert!(err.contains("orrery-core not found"), "{err}");
    assert!(hub.owners(&[1, 2]).is_empty());
    assert!(hub.owner_of(1).is_none());
    assert!(hub.send_keys("p", b"1").is_err());
    assert!(hub.send_keys("", b"1").is_err());
    assert!(hub.answer_menu("p", 0).is_err());
    core.shutdown();
    let _ = std::fs::remove_dir_all(dir);
}
