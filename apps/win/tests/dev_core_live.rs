use orrery_win::vm::dev_core::DevCoreSource;
use orrery_win::vm::source::{Conn, SessionSource, SourceMsg};
use orrery_win::vm::state::MonitorState;
use orrery_win::vm::tree::build;
use std::time::{Duration, Instant};

#[test]
#[ignore = "needs orrery-core serve --dev with the demo fixture; set ORRERY_WIN_CORE_ADDR"]
fn live_dev_core_sends_snapshot() {
    let addr = std::env::var("ORRERY_WIN_CORE_ADDR").unwrap_or_else(|_| "127.0.0.1:4517".into());
    let (tx, rx) = async_channel::unbounded();
    Box::new(DevCoreSource::new(addr)).start(tx);
    let mut state = MonitorState::default();
    let mut live = false;
    let deadline = Instant::now() + Duration::from_secs(10);
    while Instant::now() < deadline && (state.terminals.is_empty() || !live) {
        match rx.try_recv() {
            Ok(SourceMsg::Conn(Conn::Live)) => live = true,
            Ok(SourceMsg::Events(evs)) => evs.into_iter().for_each(|e| {
                state.apply(e);
            }),
            Ok(_) => {}
            Err(_) => std::thread::sleep(Duration::from_millis(50)),
        }
    }
    assert!(live);
    let tree = build(&state, jiff::Timestamp::now());
    eprintln!("terminals={} agents={} projects={} waiting={}", state.terminals.len(), state.agents.len(), tree.machines[0].projects.len(), tree.waiting);
    assert!(!state.terminals.is_empty());
}
