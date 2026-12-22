#![cfg(feature = "host")]

use host_core::config::BootOptions;
use orrery_win::host::bridge::bridge;
use orrery_win::vm::channels::Channels;
use orrery_win::vm::commands::ChannelCommands;
use orrery_win::vm::core_source::{CoreChannels, CoreSlot, CoreSource, Lookup};
use orrery_win::vm::notify::RecordingNotifier;
use orrery_win::vm::run_dto::parse_run_configs;
use orrery_win::vm::run_import::classify;
use orrery_win::vm::source::SessionSource;
use serde_json::{Value, json};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

fn free_port() -> u16 {
    std::net::TcpListener::bind(("127.0.0.1", 0)).and_then(|l| l.local_addr()).map(|a| a.port()).unwrap_or(4496)
}

fn isolate(dir: &Path) -> Lookup {
    let _ = std::fs::remove_dir_all(dir);
    for sub in ["claude", "codex", "proj/.run", "proj/lib"] {
        std::fs::create_dir_all(dir.join(sub)).expect("dir");
    }
    std::fs::write(dir.join("proj/pubspec.yaml"), "name: p\n").expect("file");
    std::fs::write(dir.join("proj/lib/main.dart"), "void main() {}\n").expect("file");
    let conf = |name: &str| format!(r#"<configuration name="{name}" type="FlutterRunConfigurationType"><option name="filePath" value="$PROJECT_DIR$/lib/main.dart" /></configuration>"#);
    std::fs::write(dir.join("proj/.run/a.run.xml"), format!("<component>{}{}</component>", conf("one"), conf("two"))).expect("file");
    let text = |p: &Path| p.to_string_lossy().into_owned();
    let env = [
        ("HOME", text(dir)),
        ("USERPROFILE", text(dir)),
        ("CLAUDE_CONFIG_DIR", text(&dir.join("claude"))),
        ("CODEX_HOME", text(&dir.join("codex"))),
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
fn run_and_build_channels_take_these_shapes_in_the_real_core() {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("run-x6-{}", std::process::id()));
    let lookup = isolate(&dir);
    let dir = std::fs::canonicalize(&dir).expect("real dir");
    let root = dir.join("proj").to_string_lossy().into_owned();
    let slot = CoreSlot::new();
    let (ui, fx, _calls, _flags) = bridge(Arc::new(RecordingNotifier::default()), "Open".into());
    let (_commands, cmd_rx) = ChannelCommands::pair();
    let (tx, _rx) = async_channel::unbounded();
    Box::new(CoreSource::new(slot.clone(), ui, fx).with_lookup(lookup).with_options(BootOptions { desk: true, mcp: false }).with_commands(cmd_rx)).start(tx);
    let core = CoreChannels::new(slot.clone());
    let deadline = Instant::now() + Duration::from_secs(30);
    while core.call("ccm:run-settings", &[]).is_err() && Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(40));
    }
    let call = |channel: &str, args: &[Value]| core.call(channel, args).unwrap_or_else(|e| panic!("{channel}: {}", e.detail()));

    let gate = call("ccm:run-configs", &[json!(root)]);
    assert!(gate.as_array().is_some_and(Vec::is_empty), "{gate}");
    let found = parse_run_configs(&call("ccm:run-config-import", &[json!(root), json!("scan")]));
    let items = classify(found, &[]);
    assert_eq!(items.iter().map(|c| c.config.name.as_str()).collect::<Vec<_>>(), ["one", "two"], "the project must be allowed by the gate");
    assert_eq!(call("ccm:run-configs", &[json!(root)]), json!([]), "scan must not write");
    assert_eq!(call("ccm:run-config-import", &[json!(root), json!(7)]), json!([]));
    let saved = parse_run_configs(&call("ccm:run-config-import", &[json!(root), json!([items[1].config.id])]));
    assert_eq!(saved.iter().map(|c| c.name.as_str()).collect::<Vec<_>>(), ["two"]);
    assert_eq!(parse_run_configs(&call("ccm:run-configs", &[json!(root)])).len(), 1);
    assert_eq!(call("ccm:run-config-import", &[json!(root), json!([items[1].config.id])]), json!([]), "an existing id is never overwritten");

    let history = call("ccm:build-history", &[json!({ "root": root })]);
    assert!(history["ok"] == true && history["entries"].as_array().is_some_and(Vec::is_empty), "{history}");
    let compare = call("ccm:build-compare", &[json!({ "root": root, "a": "x", "b": "y" })]);
    assert_eq!(compare["error"], "invalid", "{compare}");
    let skip = call("ccm:build-skip", &[json!({ "root": root, "id": "nope" })]);
    assert_eq!(skip["error"], "invalid", "{skip}");

    let broken = dir.join("proj").join("broken.apk");
    std::fs::write(&broken, "not a zip").expect("file");
    let broken = broken.to_string_lossy().into_owned();
    let checked = call("ccm:build-check", &[json!({ "root": root, "path": broken, "cached": true })]);
    assert_eq!(checked["error"], "not-zip", "{checked}");
    let compared = call("ccm:apk-compare", &[json!({ "path": broken, "other": broken })]);
    assert_eq!(compared["ok"], false, "{compared}");
    assert!(compared["error"].is_string(), "{compared}");
    let _ = std::fs::remove_dir_all(&dir);
}
