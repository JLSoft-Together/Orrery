#![cfg(feature = "host")]

use orrery_win::app::host_bridge::bridge;
use orrery_win::term::hub::HubHost;
use orrery_win::term::{PaneHost, PaneOpen, TermFeed, TermSession};
use orrery_win::vm::commands::{ChannelCommands, CoreCommand, SessionCommands};
use orrery_win::vm::core_source::{CoreSlot, CoreSource};
use orrery_win::vm::notify::RecordingNotifier;
use orrery_win::vm::source::{Conn, SessionSource, SourceMsg};
use orrery_win::vm::state::MonitorState;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};

fn free_port() -> u16 {
    std::net::TcpListener::bind(("127.0.0.1", 0)).and_then(|l| l.local_addr()).map(|a| a.port()).unwrap_or(4499)
}

fn isolate(dir: &PathBuf, port: u16) {
    let _ = std::fs::remove_dir_all(dir);
    std::fs::create_dir_all(dir.join("claude").join("projects")).unwrap_or_default();
    let vars = [
        ("CCM_DATA_DIR", dir.to_string_lossy().into_owned()),
        ("CCM_PORT", port.to_string()),
        ("HOME", dir.to_string_lossy().into_owned()),
        ("CLAUDE_CONFIG_DIR", dir.join("claude").to_string_lossy().into_owned()),
        ("CCM_KEYRING_SERVICE", "Orrery Win Test".to_owned()),
        ("CCM_CODEX", "0".to_owned()),
        ("CCM_DEEPSEEK", "0".to_owned()),
        ("CCM_VERIFY_PROCESSES", "0".to_owned()),
    ];
    for (k, v) in vars {
        unsafe { std::env::set_var(k, v) };
    }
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

#[test]
fn in_process_core_boots_serves_the_monitor_and_runs_a_hub_shell() {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("core-host-{}", std::process::id()));
    let port = free_port();
    isolate(&dir, port);
    let slot = CoreSlot::new();
    let (ui, fx, _calls, _flags) = bridge(Arc::new(RecordingNotifier::default()), "Open".into());
    let (commands, cmd_rx) = ChannelCommands::pair();
    let (tx, rx) = async_channel::unbounded();
    Box::new(CoreSource::new(slot.clone(), ui, fx).with_commands(cmd_rx)).start(tx);
    let (mut state, mut conn) = (MonitorState::default(), Conn::Connecting);
    assert!(wait(&rx, &mut state, |c, _| *c == Conn::Live, &mut conn), "never live: {conn:?}");
    assert!(slot.core().is_some_and(|c| c.data_dir == dir));
    assert!(commands.send(CoreCommand::ToolSpans { since: "2026-01-01T00:00:00Z".into() }));
    let hub = HubHost::new(slot.clone());
    let core_bin = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../core/target/release/orrery-core");
    if core_bin.is_file() {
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
        drop(session);
    }
    slot.shutdown();
    let deadline = Instant::now() + Duration::from_secs(10);
    while std::net::TcpListener::bind(("127.0.0.1", port)).is_err() && Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(100));
    }
    assert!(std::net::TcpListener::bind(("127.0.0.1", port)).is_ok(), "port still held after shutdown");
    assert!(hub.owner(&[1]).is_none());
    let _ = std::fs::remove_dir_all(dir);
}
