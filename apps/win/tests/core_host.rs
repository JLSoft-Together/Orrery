#![cfg(feature = "host")]

use core_vm::workspace::{UiLayout, UiPane};
use host_core::{Asked, Caller, WorkspaceAction, WorkspaceHost};
use orrery_win::features::workspace::pane_sync::PaneLink;
use orrery_win::host::bridge::bridge;
use orrery_win::term::hub::HubHost;
use orrery_win::term::pane_input::HubPaneInput;
use orrery_win::term::remote::PaneIdent;
use orrery_win::term::{PaneHost, PaneOpen, TermFeed, TermSession};
use orrery_win::vm::commands::{ChannelCommands, CoreCommand, SessionCommands};
use orrery_win::vm::channels::Channels;
use orrery_win::vm::core_source::{CoreChannels, CoreSlot, CoreSource, Lookup};
use orrery_win::vm::dto::Terminal;
use orrery_win::vm::machines::{LOCAL_ID, SessionRef};
use orrery_win::vm::notify::RecordingNotifier;
use orrery_win::vm::pane_link_core::CorePaneLink;
use orrery_win::vm::pane_input::{AnswerOutcome, PaneInput, PidBook};
use orrery_win::vm::source::{Conn, SessionSource, SourceMsg};
use orrery_win::vm::state::MonitorState;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};

fn free_port() -> u16 {
    std::net::TcpListener::bind(("127.0.0.1", 0)).and_then(|l| l.local_addr()).map(|a| a.port()).unwrap_or(4499)
}

fn core_bin() -> PathBuf {
    let base = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../core/target");
    let name = format!("orrery-core{}", std::env::consts::EXE_SUFFIX);
    let debug = base.join("debug").join(&name);
    if debug.is_file() { debug } else { base.join("release").join(name) }
}

fn isolate(dir: &PathBuf, port: u16) -> Lookup {
    let _ = std::fs::remove_dir_all(dir);
    std::fs::create_dir_all(dir.join("claude").join("projects")).unwrap_or_default();
    let home = dir.to_string_lossy().into_owned();
    let vars: HashMap<&'static str, String> = HashMap::from([
        ("CCM_DATA_DIR", home.clone()),
        ("CCM_PORT", port.to_string()),
        ("HOME", home.clone()),
        ("USERPROFILE", home),
        ("CLAUDE_CONFIG_DIR", dir.join("claude").to_string_lossy().into_owned()),
        ("CCM_KEYRING_SERVICE", "Orrery Win Test".to_owned()),
        ("CCM_CODEX", "0".to_owned()),
        ("CCM_VERIFY_PROCESSES", "0".to_owned()),
        ("CCM_CORE_BIN", core_bin().to_string_lossy().into_owned()),
    ]);
    Arc::new(move |k| vars.get(k).cloned())
}

fn wait(rx: &async_channel::Receiver<SourceMsg>, state: &mut MonitorState, mut done: impl FnMut(&Conn, &MonitorState) -> bool, conn: &mut Conn) -> bool {
    let deadline = Instant::now() + Duration::from_secs(30);
    while Instant::now() < deadline {
        match rx.try_recv() {
            Ok(SourceMsg::Conn(c)) => *conn = c,
            Ok(SourceMsg::Events(evs)) => evs.into_iter().for_each(|e| {
                state.apply(e);
            }),
            Ok(_) => {}
            Err(_) => std::thread::sleep(Duration::from_millis(40)),
        }
        if done(conn, state) {
            return true;
        }
    }
    false
}

fn screen_until(session: &TermSession, secs: u64, mut ok: impl FnMut(&str) -> bool) -> String {
    let deadline = Instant::now() + Duration::from_secs(secs);
    loop {
        let text = session.model().screen_text();
        if ok(&text) || Instant::now() > deadline {
            return text;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
}

fn paste_reaches_the_shell_without_enter(slot: &Arc<CoreSlot>, session: &TermSession) {
    let ask: &[u8] = if cfg!(windows) { b"echo pid-$PID-end\r" } else { b"echo pid-$$-end\r" };
    session.write(ask);
    let text = screen_until(session, 10, |t| t.contains("-end\n") || t.lines().any(|l| l.starts_with("pid-")));
    let pid: u32 =
        text.lines().find_map(|l| l.trim().strip_prefix("pid-").and_then(|r| r.strip_suffix("-end"))).and_then(|p| p.parse().ok()).unwrap_or_else(|| panic!("no pid: {text}"));
    let book = PidBook::default();
    let mut state = MonitorState::default();
    state.terminals.push(Terminal { id: "t-hub".into(), process_id: Some(pid), ..Default::default() });
    book.sync(&state);
    let host: Arc<dyn PaneHost> = Arc::new(HubHost::new(slot.clone()));
    let input = HubPaneInput::new(host, book);
    let target = SessionRef::new(LOCAL_ID, "t-hub");
    assert_eq!(input.insert(&target, "echo orrery-r8-paste\n"), AnswerOutcome::Sent);
    let text = screen_until(session, 5, |t| t.contains("orrery-r8-paste"));
    std::thread::sleep(Duration::from_millis(600));
    let text = if text.contains("orrery-r8-paste") { session.model().screen_text() } else { text };
    assert_eq!(text.matches("orrery-r8-paste").count(), 1, "paste ran or missing: {text}");
    assert_eq!(input.answer(&target, "7"), AnswerOutcome::Sent);
    let typed = |t: &str| t.contains("orrery-r8-paste7") || (cfg!(windows) && t.lines().any(|l| l.trim_end() == "7"));
    let text = screen_until(session, 5, typed);
    assert!(typed(&text), "key not typed: {text}");
    assert_eq!(input.answer(&target, "7\r"), AnswerOutcome::Refused);
    session.write(b"\x03");
}

fn done_toasts(rx: &async_channel::Receiver<SourceMsg>, want: bool) -> bool {
    let deadline = Instant::now() + Duration::from_secs(15);
    while Instant::now() < deadline {
        match rx.try_recv() {
            Ok(SourceMsg::Host(h)) if h.notify.as_ref().is_some_and(|n| n["kinds"]["done"] == want) => return true,
            Ok(_) => {}
            Err(_) => std::thread::sleep(Duration::from_millis(40)),
        }
    }
    false
}

fn the_phone_can_type_into_and_close_a_ui_pane(slot: &Arc<CoreSlot>, hub: &HubHost, dir: &std::path::Path) {
    let link = CorePaneLink(slot.clone());
    let key = link.new_key();
    let cwd = dir.to_string_lossy().into_owned();
    let (wake, woke) = async_channel::bounded(64);
    let feed = TermFeed::new(80, 24, wake);
    let ident = PaneIdent { key: key.clone(), ..PaneIdent::default() };
    let pane = hub.open_as(&ident, &PaneOpen::Shell(Some(cwd.clone())), 80, 24, feed.clone()).unwrap_or_else(|e| panic!("keyed shell: {e}"));
    let session = TermSession::remote(&feed, pane);
    let ui = UiLayout { panes: vec![UiPane { key: key.clone(), preset: "shell".into(), cwd: Some(cwd), started: true, ..UiPane::default() }], active: Some(key.clone()) };
    assert_eq!(link.sync(&ui).expect("sync").len(), 1);
    let phone = |action, cmd: serde_json::Value| slot.core().expect("core").workspace_service().ask(action, serde_json::json!({ "device": "Pixel", "cmd": cmd }), &Caller::Phone, Duration::ZERO);
    let deadline = Instant::now() + Duration::from_secs(20);
    let mut sent = false;
    while Instant::now() < deadline && !session.model().screen_text().contains("phone-42") {
        if woke.try_recv().is_ok() && !sent {
            session.write(b"echo ready\r");
            sent = hub.send_keys(&key, b"echo phone-$((40+2))\r");
        }
        std::thread::sleep(Duration::from_millis(40));
    }
    assert!(session.model().screen_text().contains("phone-42"), "key {key} is not the terminal id: {}", session.model().screen_text());
    let mut out = phone(WorkspaceAction::WsClose, serde_json::json!({ "paneKey": key }));
    if matches!(&out, Asked::Reply(v) if v.get("needsConfirm").is_some()) {
        out = slot.core().expect("core").workspace_service().ask(WorkspaceAction::WsClose, serde_json::json!({ "device": "Pixel", "cmd": { "paneKey": key }, "confirmed": true }), &Caller::Phone, Duration::ZERO);
    }
    assert!(matches!(&out, Asked::Reply(v) if v["ok"] == true), "{out:?}");
    assert!(link.sync(&ui).expect("sync").is_empty(), "closed on the phone must close here too");
}

#[test]
fn in_process_core_boots_serves_the_monitor_and_runs_a_hub_shell() {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("core-host-{}", std::process::id()));
    let port = free_port();
    let lookup = isolate(&dir, port);
    let slot = CoreSlot::new();
    let (ui, fx, _calls, _flags) = bridge(Arc::new(RecordingNotifier::default()), "Open".into());
    let (commands, cmd_rx) = ChannelCommands::pair();
    let (tx, rx) = async_channel::unbounded();
    Box::new(CoreSource::new(slot.clone(), ui, fx).with_lookup(lookup).headless().with_commands(cmd_rx)).start(tx);
    let (mut state, mut conn) = (MonitorState::default(), Conn::Connecting);
    assert!(wait(&rx, &mut state, |c, _| *c == Conn::Live, &mut conn), "never live: {conn:?}");
    assert!(wait(&rx, &mut state, |_, s| s.rev > 0, &mut conn), "no vm frame reached the monitor state");
    assert!(slot.core().is_some_and(|c| c.data_dir == dir));
    let channels = CoreChannels::new(slot.clone());
    for channel in ["ccm:diskmap-volumes", "ccm:diskmap-status", "ccm:organize-state"] {
        let reply = channels.call(channel, &[]);
        assert!(reply.is_ok(), "{channel} not served after boot: {reply:?}");
    }
    assert!(commands.send(CoreCommand::ToolSpans { since: "2026-01-01T00:00:00Z".into() }));
    for want in [true, false, true] {
        assert!(commands.send(CoreCommand::Notify(serde_json::json!({ "kinds": { "done": want } }))));
        assert!(done_toasts(&rx, want), "the core never confirmed done = {want}");
    }
    let hub = HubHost::new(slot.clone());
    if core_bin().is_file() {
        let (wake, woke) = async_channel::bounded(64);
        let feed = TermFeed::new(80, 24, wake);
        let pane = hub.open(&PaneOpen::Shell(Some(dir.to_string_lossy().into_owned())), 80, 24, feed.clone());
        let session = TermSession::remote(&feed, pane.unwrap_or_else(|e| panic!("hub shell: {e}")));
        let deadline = Instant::now() + Duration::from_secs(20);
        let mut sent = false;
        let mut seen = false;
        while Instant::now() < deadline && !seen {
            if woke.try_recv().is_ok() && !sent {
                session.write(b"echo orrery-$((40+2))\r");
                sent = true;
            }
            std::thread::sleep(Duration::from_millis(40));
            seen = session.model().screen_text().contains("orrery-42");
        }
        assert!(seen, "hub shell never echoed: {}", session.model().screen_text());
        paste_reaches_the_shell_without_enter(&slot, &session);
        drop(session);
        the_phone_can_type_into_and_close_a_ui_pane(&slot, &hub, &dir);
    }
    slot.shutdown();
    let deadline = Instant::now() + Duration::from_secs(10);
    while std::net::TcpListener::bind(("127.0.0.1", port)).is_err() && Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(100));
    }
    assert!(std::net::TcpListener::bind(("127.0.0.1", port)).is_ok(), "port still held after shutdown");
    assert!(hub.owner(&[1]).is_none());
    let saved = std::fs::read_to_string(dir.join("notify.json")).unwrap_or_default();
    let saved: serde_json::Value = serde_json::from_str(&saved).unwrap_or_default();
    assert_eq!(saved["kinds"]["done"], true, "{saved}");
    let _ = std::fs::remove_dir_all(dir);
}
