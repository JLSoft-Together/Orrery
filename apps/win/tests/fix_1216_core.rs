#![cfg(feature = "host")]

use gpui::TestAppContext;
use orrery_win::boot::args::StartOpts;
use orrery_win::host::bridge::{UiCall, bridge};
use orrery_win::vm::channels::{ChannelHub, Channels};
use orrery_win::vm::commands::ChannelCommands;
use orrery_win::vm::core_source::{CoreChannels, CoreSlot, CoreSource, Lookup};
use orrery_win::vm::notify::RecordingNotifier;
use orrery_win::vm::prefs::Prefs;
use orrery_win::vm::prefs_store::{self, PrefsStore};
use orrery_win::vm::source::SessionSource;
use orrery_win::window::main_win::install_globals;
use parking_lot::Mutex;
use serde_json::json;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

fn isolate(dir: &Path) -> Lookup {
    let _ = std::fs::remove_dir_all(dir);
    std::fs::create_dir_all(dir.join("claude").join("projects")).expect("data");
    let port = std::net::TcpListener::bind(("127.0.0.1", 0)).and_then(|l| l.local_addr()).map(|a| a.port()).expect("port");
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

type Titles = Arc<Mutex<Vec<String>>>;

fn boot(lookup: Lookup, locale: Option<&str>) -> (Arc<CoreSlot>, Titles) {
    let slot = CoreSlot::new();
    let titles: Titles = Arc::default();
    let (mine, seen, locale) = (slot.clone(), titles.clone(), locale.map(str::to_owned));
    std::thread::spawn(move || {
        let (ui, fx, calls, _flags) = bridge(Arc::new(RecordingNotifier::default()), "Open".into());
        let (_commands, cmd_rx) = ChannelCommands::pair();
        let (tx, rx) = async_channel::unbounded();
        let mut source = CoreSource::new(mine, ui, fx).with_lookup(lookup).with_commands(cmd_rx);
        if let Some(l) = &locale {
            source = source.with_locale(l);
        }
        Box::new(source).start(tx);
        std::thread::spawn(move || while rx.recv_blocking().is_ok() {});
        while let Ok(call) = calls.recv_blocking() {
            if let UiCall::Confirm(req, reply) = call {
                seen.lock().push(format!("{} | {}", req.title, req.buttons.join("/")));
                let _ = reply.send(Some(req.cancel));
            }
        }
    });
    assert!(slot.wait_ready(Duration::from_secs(60)).is_some(), "core never booted");
    (slot, titles)
}

fn ask_dialog(hub: &CoreChannels, titles: &Titles) -> String {
    let before = titles.lock().len();
    let _ = hub.call("ccm:full-access", &[json!(false)]);
    let _ = hub.call("ccm:full-access", &[json!(true)]);
    let all = titles.lock();
    assert_eq!(all.len(), before + 1, "exactly one dialog");
    all[before].clone()
}

fn dir(tag: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("fix16-{tag}-{}", std::process::id()))
}

fn english(s: &str) -> bool {
    s.is_ascii()
}

#[gpui::test]
fn the_first_dialog_of_an_english_profile_is_english(cx: &mut TestAppContext) {
    let d = dir("first");
    let (slot, titles) = boot(isolate(&d), Some("en"));
    let hub = CoreChannels::new(slot.clone());
    let text = ask_dialog(&hub, &titles);
    assert!(english(&text), "{text}");
    let _ = cx;
    slot.shutdown();
    let _ = std::fs::remove_dir_all(&d);
}

#[gpui::test]
fn changing_the_language_while_running_changes_the_dialogs(cx: &mut TestAppContext) {
    let d = dir("live");
    let (slot, titles) = boot(isolate(&d), Some("en"));
    let hub = CoreChannels::new(slot.clone());
    cx.update(|cx| {
        install_globals(&StartOpts { prefs: false, ..Default::default() }, false, cx);
        cx.set_global(PrefsStore::memory(Prefs::default()));
        cx.set_global(ChannelHub(Arc::new(CoreChannels::new(slot.clone()))));
    });
    let wait_for = |want: &str| {
        let end = Instant::now() + Duration::from_secs(10);
        while slot.core().expect("core").locale() != want && Instant::now() < end {
            cx.run_until_parked();
            std::thread::sleep(Duration::from_millis(20));
        }
    };
    cx.update(|cx| prefs_store::update(cx, |p| p.locale = Some("vi".into())));
    wait_for("vi");
    let vi = ask_dialog(&hub, &titles);
    assert!(!english(&vi), "{vi}");
    cx.update(|cx| prefs_store::update(cx, |p| p.locale = Some("en".into())));
    wait_for("en");
    let en = ask_dialog(&hub, &titles);
    assert!(english(&en), "{en}");
    slot.shutdown();
    let _ = std::fs::remove_dir_all(&d);
}

#[gpui::test]
fn without_a_locale_the_core_keeps_its_vietnamese_default(cx: &mut TestAppContext) {
    let d = dir("none");
    let (slot, titles) = boot(isolate(&d), None);
    let hub = CoreChannels::new(slot.clone());
    let text = ask_dialog(&hub, &titles);
    assert!(!english(&text), "{text}");
    let _ = cx;
    slot.shutdown();
    let _ = std::fs::remove_dir_all(&d);
}
