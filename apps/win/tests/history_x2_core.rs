#![cfg(feature = "host")]

use orrery_win::host::bridge::bridge;
use orrery_win::vm::commands::{ChannelCommands, CoreCommand, SessionCommands};
use orrery_win::vm::core_source::{CoreSlot, CoreSource, Lookup};
use orrery_win::vm::history_feed::HistoryFeed;
use orrery_win::vm::host_view::HostView;
use orrery_win::vm::notify::RecordingNotifier;
use orrery_win::vm::source::{SessionSource, SourceMsg};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

const SID: &str = "11111111-2222-3333-4444-555555555555";

fn free_port() -> u16 {
    std::net::TcpListener::bind(("127.0.0.1", 0)).and_then(|l| l.local_addr()).map(|a| a.port()).unwrap_or(4498)
}

fn seed(dir: &Path) {
    let project = dir.join("claude").join("projects").join("-w-app");
    std::fs::create_dir_all(&project).expect("projects");
    let line = serde_json::json!({"type": "user", "cwd": "/w/app", "sessionId": SID, "timestamp": "2026-12-20T09:00:00Z",
        "message": {"role": "user", "content": "orrery needle with sk-ant-api03-AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA"}});
    std::fs::write(project.join(format!("{SID}.jsonl")), format!("{line}\n")).expect("transcript");
    let record = serde_json::json!([{"id": "old-1", "title": "Finished work", "cwd": "/w/app", "sessionId": SID, "model": "claude-opus-5",
        "startedAt": "2026-12-20T09:00:00.000Z", "endedAt": "2026-12-20T09:30:00.000Z", "inputTokens": 1, "outputTokens": 2, "cacheReadTokens": 3, "subagents": 0}]);
    std::fs::write(dir.join("history.json"), record.to_string()).expect("history");
}

fn isolate(dir: &Path, port: u16) -> Lookup {
    let _ = std::fs::remove_dir_all(dir);
    std::fs::create_dir_all(dir).expect("dir");
    seed(dir);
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
    ]);
    Arc::new(move |k| vars.get(k).cloned())
}

fn wait(rx: &async_channel::Receiver<SourceMsg>, view: &mut HostView, done: impl Fn(&HistoryFeed) -> bool) -> bool {
    let deadline = Instant::now() + Duration::from_secs(30);
    while Instant::now() < deadline {
        match rx.try_recv() {
            Ok(SourceMsg::Host(feed)) => {
                view.apply(*feed);
            }
            Ok(_) => {}
            Err(_) => std::thread::sleep(Duration::from_millis(40)),
        }
        if done(&view.history) {
            return true;
        }
    }
    false
}

#[test]
fn history_commands_come_back_through_the_real_core() {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("history-x2-{}", std::process::id()));
    let lookup = isolate(&dir, free_port());
    let slot = CoreSlot::new();
    let (ui, fx, _calls, _flags) = bridge(Arc::new(RecordingNotifier::default()), "Open".into());
    let (commands, cmd_rx) = ChannelCommands::pair();
    let (tx, rx) = async_channel::unbounded();
    Box::new(CoreSource::new(slot.clone(), ui, fx).with_lookup(lookup).headless().with_commands(cmd_rx)).start(tx);
    for c in [CoreCommand::HistoryGet, CoreCommand::TimelineGet, CoreCommand::HeatmapGet, CoreCommand::ToolStatsGet] {
        assert!(commands.send(c));
    }
    let mut view = HostView::default();
    let all = |h: &HistoryFeed| h.sessions.is_some() && h.timeline.is_some() && h.heatmap.is_some() && h.tool_stats.is_some();
    assert!(wait(&rx, &mut view, all), "{:?}", view.history);
    let records = view.history.sessions.clone().unwrap_or_default();
    assert_eq!(records.first().and_then(|r| r["title"].as_str()), Some("Finished work"), "{records:?}");
    assert!(view.history.tool_stats.as_ref().is_some_and(|t| t["used30"].is_object()));
    assert!(commands.send(CoreCommand::PromptSearchStart { id: "win-1".into(), query: "needle".into(), days: 0 }));
    let finished = |h: &HistoryFeed| h.search.as_ref().is_some_and(|s| s["searchId"] == "win-1" && s["state"].is_string());
    assert!(wait(&rx, &mut view, finished), "{:?}", view.history.search);
    let search = view.history.search.clone().unwrap_or_default();
    assert_eq!((search["state"].as_str(), search["hits"][0]["sessionId"].as_str()), (Some("done"), Some(SID)), "{search}");
    assert!(!search.to_string().contains("AAAAAAAAAAAA"), "secret not masked");
    assert!(commands.send(CoreCommand::PromptSearchCancel { id: "win-1".into() }));
    slot.shutdown();
    let _ = std::fs::remove_dir_all(&dir);
}
