#![cfg(feature = "host")]

use host_core::config::BootOptions;
use orrery_win::host::bridge::bridge;
use orrery_win::vm::channels::Channels;
use orrery_win::vm::commands::ChannelCommands;
use orrery_win::vm::core_source::{CoreChannels, CoreSlot, CoreSource, Lookup};
use orrery_win::vm::disk_agent as ad;
use orrery_win::vm::disk_organize as org;
use orrery_win::vm::notify::RecordingNotifier;
use orrery_win::vm::source::SessionSource;
use serde_json::{Value, json};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

fn free_port() -> u16 {
    std::net::TcpListener::bind(("127.0.0.1", 0)).and_then(|l| l.local_addr()).map(|a| a.port()).unwrap_or(4497)
}

fn isolate(dir: &Path) -> Lookup {
    let _ = std::fs::remove_dir_all(dir);
    for sub in ["claude/debug", "codex", "downloads", "desktop", "picked"] {
        std::fs::create_dir_all(dir.join(sub)).expect("dir");
    }
    std::fs::write(dir.join("downloads").join("photo.png"), b"png").expect("file");
    std::fs::write(dir.join("claude").join("debug").join("a.log"), b"log").expect("file");
    let text = |p: &Path| p.to_string_lossy().into_owned();
    let env = [
        ("HOME", text(dir)),
        ("USERPROFILE", text(dir)),
        ("CLAUDE_CONFIG_DIR", text(&dir.join("claude"))),
        ("CODEX_HOME", text(&dir.join("codex"))),
        ("CCM_E2E_ORGANIZE_DOWNLOADS", text(&dir.join("downloads"))),
        ("CCM_E2E_ORGANIZE_DESKTOP", text(&dir.join("desktop"))),
        ("CCM_E2E_ORGANIZE_PICK", text(&dir.join("picked"))),
        ("CCM_E2E_ORGANIZE_STABLE_MS", "0".to_owned()),
        ("CCM_E2E_AGENT_TARGET", text(&dir.join("picked"))),
        ("CCM_E2E_AGENT_BACKUP", text(&dir.join("picked"))),
        ("CCM_DATA_DIR", text(&dir.join("data"))),
        ("CCM_KEYRING_SERVICE", "Orrery Win Test".to_owned()),
        ("CCM_CODEX", "0".to_owned()),
        ("CCM_VERIFY_PROCESSES", "0".to_owned()),
        ("CCM_UPDATE_FEED", "http://127.0.0.1:9/none".to_owned()),
    ];
    for (k, v) in &env {
        unsafe { std::env::set_var(k, v) };
    }
    let mut vars: HashMap<&'static str, String> = env.into_iter().collect();
    vars.insert("CCM_PORT", free_port().to_string());
    Arc::new(move |k| vars.get(k).cloned())
}

#[test]
fn disk_channels_take_these_argument_shapes_in_the_real_core() {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("disk-x3-{}", std::process::id()));
    let lookup = isolate(&dir);
    let dir = std::fs::canonicalize(&dir).expect("real dir");
    let slot = CoreSlot::new();
    let (ui, fx, _calls, _flags) = bridge(Arc::new(RecordingNotifier::default()), "Open".into());
    let (_commands, cmd_rx) = ChannelCommands::pair();
    let (tx, _rx) = async_channel::unbounded();
    Box::new(CoreSource::new(slot.clone(), ui, fx).with_lookup(lookup).with_options(BootOptions { desk: true, mcp: false }).with_commands(cmd_rx)).start(tx);
    let core = CoreChannels::new(slot.clone());
    let deadline = Instant::now() + Duration::from_secs(30);
    while core.call("ccm:agentdata-state", &[]).is_err() && Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(40));
    }
    let call = |channel: &str, args: &[Value]| core.call(channel, args).unwrap_or_else(|e| panic!("{channel}: {}", e.detail()));

    let added = call("ccm:organize-add-source", &[json!("pick")]);
    let state = org::parse_state(&added).expect("state");
    assert!(state.source.ends_with("picked"), "{added}");
    let removed = org::parse_state(&call("ccm:organize-remove-source", &[json!(state.source)])).expect("state");
    assert!(!removed.sources.iter().any(|s| s.path == state.source), "{removed:?}");
    let patched = org::parse_state(&call("ccm:organize-settings", &[org::rules_patch(&[org::Rule { kind: "ext".into(), value: "png".into(), folder: "Shots".into() }])])).expect("state");
    assert_eq!(patched.rules.len(), 1);
    let plan = org::parse_plan(&call("ccm:organize-plan", &[json!({ "source": patched.source })]));
    assert_eq!(plan.items.iter().map(|i| (i.name.as_str(), i.folder.as_str())).collect::<Vec<_>>(), [("photo.png", "Shots")], "{plan:?}");
    let ran = call("ccm:organize-run", &[json!({ "plan": plan.id, "exclude": Vec::<String>::new() })]);
    assert_eq!(ran["moved"].as_f64(), Some(1.0), "{ran}");
    let after = org::parse_state(&call("ccm:organize-state", &[])).expect("state");
    let undone = call("ccm:organize-undo", &[json!({ "run": after.runs[0].id })]);
    assert_eq!(undone["restored"].as_f64(), Some(1.0), "{undone}");
    assert!(dir.join("downloads").join("photo.png").is_file());
    assert!(org::parse_junk(&call("ccm:organize-junk", &[])).items.is_empty());

    let agents = ad::parse_state(&call("ccm:agentdata-state", &[])).expect("agent state");
    assert!(agents.places.iter().all(|p| Path::new(&p.root).starts_with(&dir) || p.root.contains("disk-x3-")), "{agents:?}");
    let roots = ad::parse_roots(&call("ccm:agentdata-scan", &[])).expect("roots");
    assert!(roots.iter().any(|r| r.agent == "claude" && r.groups.iter().any(|g| g.id == "debugLogs" && g.cleanable)), "{roots:?}");
    for (channel, arg) in [
        ("ccm:agentdata-clean", json!({ "agent": "claude", "groups": ["debugLogs"], "olderDays": 90 })),
        ("ccm:agentdata-strip", json!({ "minDays": 30 })),
    ] {
        assert_eq!(call(channel, &[arg])["error"], "nothing", "{channel}");
    }
    for (channel, error) in [("ccm:agentdata-undo", "not-moved"), ("ccm:agentdata-delete-original", "not-moved"), ("ccm:agentdata-discard", "not-moved")] {
        assert_eq!(call(channel, &[json!({ "agent": "codex" })])["error"], error, "{channel}");
    }
    assert_eq!(call("ccm:agentdata-cancel", &[]), json!(false));
    slot.shutdown();
    let _ = std::fs::remove_dir_all(&dir);
}
