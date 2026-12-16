#![cfg(feature = "host")]

use host_core::facade::{self, Confirm, DialogKind, HostCore, HostUi, NativeDialog, Notice, Target, UiEffects};
use host_core::testing::{FakeEffects, FakeUi, lock};
use host_core::{Asked, Caller, WorkspaceAction};
use orrery_win::host::bridge::{UiCall, bridge};
use orrery_win::vm::core_source::host_config_with;
use orrery_win::vm::notify::RecordingNotifier;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::time::Duration;

fn free_port() -> u16 {
    std::net::TcpListener::bind(("127.0.0.1", 0)).and_then(|l| l.local_addr()).map(|a| a.port()).unwrap_or(4498)
}

fn core(tag: &str) -> (Arc<HostCore>, PathBuf) {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("host-ui-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("dir");
    let vars: HashMap<&str, String> = HashMap::from([
        ("CCM_DATA_DIR", dir.to_string_lossy().into_owned()),
        ("CCM_PORT", free_port().to_string()),
        ("CCM_KEYRING_SERVICE", "Orrery Win Test".to_owned()),
        ("CCM_CORE_BIN", dir.join("orrery-core").to_string_lossy().into_owned()),
    ]);
    let cfg = host_config_with(&|k| vars.get(k).cloned()).expect("config");
    (facade::prepare(cfg).expect("prepare"), dir)
}

fn confirm() -> Confirm {
    Confirm { title: "Quit?".into(), detail: String::new(), buttons: vec!["Quit".into(), "Stay".into()], cancel: 1, kind: DialogKind::Warning }
}

#[derive(Debug, Default, PartialEq)]
struct Seen {
    focus: usize,
    reveals: Vec<(String, bool)>,
    settings: Vec<Option<String>>,
}

fn drive(fx: &dyn UiEffects) {
    fx.focus_window();
    fx.reveal_pane("t1", true);
    fx.open_dialog(NativeDialog::Settings { page: Some("usage".into()) });
    fx.open_dialog(NativeDialog::About);
    fx.open_dialog(NativeDialog::Confirm(confirm()));
    fx.workspace_changed(3);
}

fn seen_fake(fx: &FakeEffects) -> Seen {
    let settings = lock(&fx.dialogs)
        .iter()
        .filter_map(|d| match d {
            NativeDialog::Settings { page } => Some(page.clone()),
            NativeDialog::About => Some(Some("about".to_owned())),
            NativeDialog::Confirm(_) => None,
        })
        .collect();
    Seen { focus: fx.focused.load(Ordering::SeqCst), reveals: lock(&fx.reveals).clone(), settings }
}

fn seen_real(rx: &async_channel::Receiver<UiCall>) -> Seen {
    let mut seen = Seen::default();
    while let Ok(call) = rx.try_recv() {
        match call {
            UiCall::ShowMain => seen.focus += 1,
            UiCall::Select(id) => seen.reveals.push((id, true)),
            UiCall::Settings(page) => seen.settings.push(page),
            _ => {}
        }
    }
    seen
}

#[test]
fn real_and_fake_effects_see_the_same_calls_through_the_core() {
    let (real_core, d1) = core("fx-real");
    let (fake_core, d2) = core("fx-fake");
    let (ui, fx, rx, _) = bridge(Arc::new(RecordingNotifier::default()), "Open".into());
    facade::attach(&real_core, ui, fx);
    let fake = Arc::new(FakeEffects::new());
    facade::attach(&fake_core, Arc::new(FakeUi::new()), fake.clone());
    drive(real_core.effects().as_ref());
    drive(fake_core.effects().as_ref());
    let real = seen_real(&rx);
    assert_eq!(real, seen_fake(&fake));
    assert_eq!(real.focus, 1);
    assert_eq!(real.reveals, [("t1".to_owned(), true)]);
    assert_eq!(real.settings, [Some("usage".to_owned()), Some("about".to_owned())]);
    let _ = (std::fs::remove_dir_all(d1), std::fs::remove_dir_all(d2));
}

#[test]
fn workspace_service_answers_the_same_with_real_and_fake_effects() {
    let (real_core, d1) = core("ws-real");
    let (fake_core, d2) = core("ws-fake");
    let (ui, fx, _rx, _) = bridge(Arc::new(RecordingNotifier::default()), "Open".into());
    facade::attach(&real_core, ui, fx);
    facade::attach(&fake_core, Arc::new(FakeUi::new()), Arc::new(FakeEffects::new()));
    let ask = |core: &Arc<HostCore>| {
        let w = core.workspace();
        let reply = w.ask(WorkspaceAction::SessionList, serde_json::json!({}), &Caller::Tray, Duration::from_millis(50));
        (w.ready(), matches!(reply, Asked::Offline), w.focus_terminal("nope", Duration::from_millis(20)))
    };
    assert_eq!(ask(&real_core), ask(&fake_core));
    let _ = (std::fs::remove_dir_all(d1), std::fs::remove_dir_all(d2));
}

#[test]
fn core_threads_reach_the_real_win_ui_through_the_job_channel() {
    let (core, dir) = core("jobs");
    let rec = Arc::new(RecordingNotifier::default());
    let (ui, fx, rx, flags) = bridge(rec.clone(), "Open".into());
    facade::attach(&core, ui, fx);
    assert!(flags.visible.load(Ordering::SeqCst));
    let ui: Arc<dyn HostUi> = core.ui();
    assert!(ui.is_ui_thread());
    let worker = std::thread::spawn(move || {
        assert!(!ui.is_ui_thread());
        ui.emit(Target::Main, "ccm:select", serde_json::json!("t7"));
        ui.show_main();
        ui.notify(&Notice::plain("Build", "done"));
        assert!(ui.open_url("https://example.com"));
        assert!(!ui.open_url("file:///etc/passwd"));
        (ui.clipboard_text(), ui.confirm(&confirm()))
    });
    let mut served = 0;
    while served < 2 {
        match rx.recv_blocking() {
            Ok(UiCall::Clipboard(r)) => {
                r.send(Some("clip".into())).unwrap_or_default();
                served += 1;
            }
            Ok(UiCall::Confirm(req, r)) => {
                r.send(Some(req.cancel)).unwrap_or_default();
                served += 1;
            }
            Ok(_) => {}
            Err(_) => break,
        }
    }
    let (clip, asked) = worker.join().expect("worker");
    assert_eq!((clip.as_deref(), asked), (Some("clip"), Some(1)));
    assert_eq!(rec.posted().len(), 1);
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn a_blocked_ui_never_holds_a_core_thread_past_its_deadline() {
    let (ui, _fx, _rx, _) = bridge(Arc::new(RecordingNotifier::default()), "Open".into());
    let start = std::time::Instant::now();
    let got = std::thread::spawn(move || ui.clipboard_text()).join().expect("worker");
    assert!(got.is_none());
    assert!(start.elapsed() < Duration::from_secs(5));
}
