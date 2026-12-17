#![cfg(feature = "host")]

use gpui::{Modifiers, TestAppContext, VisualTestContext};
use orrery_win::boot::args::StartOpts;
use orrery_win::features::settings::{AboutInfo, SettingsPage, SettingsView};
use orrery_win::host::bridge::{UiCall, bridge};
use orrery_win::vm::channels::{Channels, ChannelHub};
use orrery_win::vm::commands::ChannelCommands;
use orrery_win::vm::core_source::{CoreChannels, CoreSlot, CoreSource, Lookup};
use orrery_win::vm::file_access::Switch;
use orrery_win::vm::notify::RecordingNotifier;
use orrery_win::vm::source::SessionSource;
use orrery_win::window::main_win::install_globals;
use serde_json::{Value, json};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

const SWITCH: &str = "settings-full-access";
const FORGET: &str = "settings-forget-grants";

fn isolate(dir: &Path, port: u16) -> Lookup {
    let _ = std::fs::remove_dir_all(dir);
    std::fs::create_dir_all(dir.join("claude").join("projects")).expect("data");
    let home = dir.to_string_lossy().into_owned();
    let vars: HashMap<&'static str, String> = HashMap::from([
        ("CCM_DATA_DIR", home.clone()),
        ("CCM_PORT", port.to_string()),
        ("HOME", home.clone()),
        ("USERPROFILE", home),
        ("CLAUDE_CONFIG_DIR", dir.join("claude").to_string_lossy().into_owned()),
        ("CCM_KEYRING_SERVICE", "Orrery Win Test".to_owned()),
        ("CCM_CODEX", "0".to_owned()),
        ("CCM_DEEPSEEK", "0".to_owned()),
        ("CCM_VERIFY_PROCESSES", "0".to_owned()),
        ("CCM_UPDATE_FEED", "http://127.0.0.1:9/none".to_owned()),
    ]);
    Arc::new(move |k| vars.get(k).cloned())
}

struct Boot {
    slot: Arc<CoreSlot>,
    asked: Arc<AtomicUsize>,
    answer: Arc<AtomicUsize>,
}

fn boot(lookup: Lookup) -> Boot {
    let slot = CoreSlot::new();
    let (asked, answer) = (Arc::new(AtomicUsize::new(0)), Arc::new(AtomicUsize::new(0)));
    let (a, b, mine) = (asked.clone(), answer.clone(), slot.clone());
    std::thread::spawn(move || {
        let (ui, fx, calls, _flags) = bridge(Arc::new(RecordingNotifier::default()), "Open".into());
        let (_commands, cmd_rx) = ChannelCommands::pair();
        let (tx, rx) = async_channel::unbounded();
        Box::new(CoreSource::new(mine, ui, fx).with_lookup(lookup).with_commands(cmd_rx)).start(tx);
        std::thread::spawn(move || while rx.recv_blocking().is_ok() {});
        while let Ok(call) = calls.recv_blocking() {
            if let UiCall::Confirm(_, reply) = call {
                a.fetch_add(1, Ordering::SeqCst);
                let _ = reply.send(Some(b.load(Ordering::SeqCst)));
            }
        }
    });
    assert!(slot.wait_ready(Duration::from_secs(60)).is_some(), "core never booted");
    Boot { slot, asked, answer }
}

fn read_kind(hub: &CoreChannels, path: &Path) -> String {
    let v = hub.call("ccm:read-file", &[json!(path.to_string_lossy())]).expect("read-file is served by the desk");
    v["kind"].as_str().unwrap_or("?").to_owned()
}

fn click(cx: &mut VisualTestContext, selector: &'static str) {
    let bounds = cx.debug_bounds(selector).unwrap_or_else(|| panic!("{selector} is not on screen"));
    cx.simulate_click(bounds.center(), Modifiers::none());
}

fn settle(cx: &mut VisualTestContext, view: &gpui::Entity<SettingsView>) {
    for _ in 0..200 {
        cx.run_until_parked();
        if !view.read_with(cx, |v, _| v.access_busy()) {
            return;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    panic!("the core never answered");
}

fn saved_full_access(dir: &Path) -> Option<bool> {
    let raw = std::fs::read_to_string(dir.join("preview-full-access.json")).ok()?;
    serde_json::from_str::<Value>(&raw).ok()?.get("full")?.as_bool()
}

#[gpui::test]
fn the_switch_and_forget_button_drive_the_real_core_gate(cx: &mut TestAppContext) {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("access9-{}", std::process::id()));
    let port = std::net::TcpListener::bind(("127.0.0.1", 0)).and_then(|l| l.local_addr()).map(|a| a.port()).expect("port");
    let lookup = isolate(&dir, port);
    let (granted, other) = (dir.join("granted"), dir.join("other"));
    std::fs::create_dir_all(&granted).expect("granted");
    std::fs::create_dir_all(&other).expect("other");
    std::fs::write(granted.join("a.txt"), "hello").expect("a");
    std::fs::write(other.join("b.txt"), "secret").expect("b");
    let core = boot(lookup);
    let hub = CoreChannels::new(core.slot.clone());
    assert!(core.slot.core().expect("core").preview().expect("gate").gate.grant_folder(&granted.to_string_lossy()));
    assert_eq!(hub.call("ccm:full-access", &[json!(false)]), Ok(json!(false)));

    cx.update(|cx| {
        install_globals(&StartOpts { prefs: false, ..Default::default() }, false, cx);
        cx.set_global(ChannelHub(Arc::new(CoreChannels::new(core.slot.clone()))));
    });
    let (view, cx) = cx.add_window_view(|_, cx| SettingsView::new(SettingsPage::Data, Vec::new(), AboutInfo::default(), cx));
    cx.run_until_parked();
    for _ in 0..100 {
        if view.read_with(cx, |v, _| v.full_access()) != Switch::Loading {
            break;
        }
        std::thread::sleep(Duration::from_millis(20));
        cx.run_until_parked();
    }
    assert_eq!(view.read_with(cx, |v, _| v.full_access()), Switch::Off);
    assert_eq!((read_kind(&hub, &granted.join("a.txt")), read_kind(&hub, &other.join("b.txt"))), ("text".to_owned(), "denied".to_owned()));

    core.answer.store(1, Ordering::SeqCst);
    click(cx, SWITCH);
    settle(cx, &view);
    assert_eq!((view.read_with(cx, |v, _| v.full_access()), core.asked.load(Ordering::SeqCst)), (Switch::Off, 1));
    assert_eq!(read_kind(&hub, &other.join("b.txt")), "denied");

    core.answer.store(0, Ordering::SeqCst);
    click(cx, SWITCH);
    settle(cx, &view);
    assert_eq!((view.read_with(cx, |v, _| v.full_access()), core.asked.load(Ordering::SeqCst)), (Switch::On, 2));
    assert_eq!(read_kind(&hub, &other.join("b.txt")), "text");
    assert_eq!(saved_full_access(&dir), Some(true));

    click(cx, SWITCH);
    settle(cx, &view);
    assert_eq!((view.read_with(cx, |v, _| v.full_access()), core.asked.load(Ordering::SeqCst)), (Switch::Off, 2));
    assert_eq!(read_kind(&hub, &other.join("b.txt")), "denied");
    assert_eq!(saved_full_access(&dir), Some(false));
    assert_eq!(hub.call("ccm:full-access", &[Value::Null]), Ok(json!(false)));

    assert_eq!(read_kind(&hub, &granted.join("a.txt")), "text");
    click(cx, FORGET);
    for _ in 0..200 {
        cx.run_until_parked();
        if view.read_with(cx, |v, _| v.grants_forgotten()) {
            break;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    assert!(view.read_with(cx, |v, _| v.grants_forgotten()));
    assert_eq!(read_kind(&hub, &granted.join("a.txt")), "denied");
    cx.executor().advance_clock(Duration::from_millis(4100));
    cx.run_until_parked();
    assert!(!view.read_with(cx, |v, _| v.grants_forgotten()));
    core.slot.shutdown();
    let _ = std::fs::remove_dir_all(&dir);
}
