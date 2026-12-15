use std::sync::atomic::Ordering;
use std::sync::Arc;

use serde_json::{json, Value};

use super::*;
use crate::testing::{lock, temp_core, FakeUi, FakeWorkspace};
use crate::ShellKind;

fn attached(tag: &str) -> (Arc<HostCore>, Arc<FakeUi>, PathBuf) {
    let (core, dir) = temp_core(tag);
    let ui = Arc::new(FakeUi::new().with_main(true));
    core.attach(ui.clone(), ShellKind::Page(Arc::new(FakeWorkspace::new())));
    (core, ui, dir)
}

#[test]
fn the_caller_page_comes_from_the_webview_label() {
    assert_eq!(CallerPage::of("main"), CallerPage::Main);
    assert_eq!(CallerPage::of("compact"), CallerPage::Compact);
    assert_eq!(CallerPage::of("guest-1"), CallerPage::Other("guest-1"));
    assert_eq!(CallerPage::Compact.label(), "compact");
    assert!(CallerPage::Main.answers_asks());
    assert!(!CallerPage::Compact.answers_asks());
    assert!(!CallerPage::Other("guest-1").answers_asks());
}

#[test]
fn only_the_main_page_answers_an_ask() {
    let (core, _ui, dir) = attached("ipc-ask");
    let rx = core.asks().open("a1");
    dispatch(&core, CallerPage::Compact, "ccm:orrery-reply", &[json!("a1"), json!({ "ok": true })]).unwrap();
    assert!(rx.try_recv().is_err());
    dispatch(&core, CallerPage::Main, "ccm:orrery-reply", &[json!("a1"), json!({ "ok": true })]).unwrap();
    assert_eq!(rx.try_recv().unwrap(), json!({ "ok": true }));
    let focus = core.asks().open("focus");
    dispatch(&core, CallerPage::Compact, "ccm:focus-reply", &[json!(true)]).unwrap();
    assert!(focus.try_recv().is_err());
    dispatch(&core, CallerPage::Main, "ccm:focus-reply", &[json!(true)]).unwrap();
    assert_eq!(focus.try_recv().unwrap(), json!(true));
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn badge_and_tray_waiting_come_only_from_the_main_page() {
    let (core, ui, dir) = attached("ipc-badge");
    dispatch(&core, CallerPage::Compact, "ccm:badge", &[json!(3), json!(true)]).unwrap();
    dispatch(&core, CallerPage::Main, "ccm:badge", &[json!(5000), json!(true)]).unwrap();
    assert_eq!(*lock(&ui.badges), vec![(999, true)]);
    let waiting = json!({ "total": 2, "running": 1, "errors": 0, "items": [] });
    dispatch(&core, CallerPage::Compact, "ccm:tray-waiting", std::slice::from_ref(&waiting)).unwrap();
    let before = ui.tray_refreshes.load(Ordering::SeqCst);
    dispatch(&core, CallerPage::Main, "ccm:tray-waiting", &[waiting]).unwrap();
    assert!(ui.tray_refreshes.load(Ordering::SeqCst) >= before);
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn the_locale_is_saved_and_refreshes_the_tray() {
    let (core, ui, dir) = attached("ipc-locale");
    assert_eq!(dispatch(&core, CallerPage::Main, "ccm:locale", &[json!("fr")]).unwrap(), json!(false));
    assert_eq!(ui.tray_refreshes.load(Ordering::SeqCst), 0);
    assert_eq!(dispatch(&core, CallerPage::Main, "ccm:locale", &[json!("vi")]).unwrap(), json!(true));
    assert_eq!(core.locale(), "vi");
    assert_eq!(ui.tray_refreshes.load(Ordering::SeqCst), 1);
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn only_web_links_open_outside() {
    let (core, ui, dir) = attached("ipc-open");
    for url in ["file:///etc/passwd", "javascript:alert(1)", "https://example.com/a", "HTTP://example.com"] {
        assert_eq!(dispatch(&core, CallerPage::Main, "ccm:open-external", &[json!(url)]).unwrap(), json!(true));
    }
    assert_eq!(*lock(&ui.urls), vec!["https://example.com/a".to_owned(), "HTTP://example.com".to_owned()]);
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn a_new_look_paints_the_window_background_once() {
    let (core, ui, dir) = attached("ipc-look");
    let look = json!({ "canvas": "#101010", "surface": "#202020", "ink": "#eeeeee", "muted": "#999999", "faint": "#666666", "accent": "#3366ff", "dark": true });
    assert_eq!(dispatch(&core, CallerPage::Main, "ccm:appearance", std::slice::from_ref(&look)).unwrap(), json!(true));
    dispatch(&core, CallerPage::Main, "ccm:appearance", &[look]).unwrap();
    assert_eq!(*lock(&ui.backgrounds), vec!["#101010".to_owned()]);
    assert_eq!(dispatch(&core, CallerPage::Main, "ccm:appearance", &[json!(7)]).unwrap(), json!(false));
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn the_folder_picker_starts_in_an_existing_absolute_folder() {
    let (core, ui, dir) = attached("ipc-pick");
    *lock(&ui.pick_answer) = Some(vec![dir.clone()]);
    let got = dispatch(&core, CallerPage::Main, "ccm:pick-folder", &[json!(dir.to_string_lossy())]).unwrap();
    assert_eq!(got, json!(dir.to_string_lossy()));
    *lock(&ui.pick_answer) = None;
    assert_eq!(dispatch(&core, CallerPage::Main, "ccm:pick-folder", &[json!("relative")]).unwrap(), Value::Null);
    let picks = lock(&ui.picks).clone();
    assert_eq!(picks.len(), 2);
    assert!(picks[0].folder && !picks[0].multiple);
    assert_eq!(picks[0].start.as_deref(), Some(dir.as_path()));
    assert_eq!(picks[1].start, None);
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn the_start_dir_must_be_an_existing_absolute_folder() {
    assert_eq!(start_dir(&json!(std::env::temp_dir().to_string_lossy())), Some(std::env::temp_dir()));
    assert_eq!(start_dir(&json!("relative")), None);
    assert_eq!(start_dir(&json!(5)), None);
    assert_eq!(start_dir(&Value::Null), None);
}

#[test]
fn a_failed_pty_endpoint_answers_null() {
    assert_eq!(endpoint_reply(Err("pty host stopped".into())), Value::Null);
    let ep = crate::pty::Endpoint { url: "ws://127.0.0.1:1/pty".into(), protocol: "ccm.pty.x".into() };
    assert_eq!(endpoint_reply(Ok(ep)), json!({ "url": "ws://127.0.0.1:1/pty", "protocol": "ccm.pty.x" }));
}

#[test]
fn bad_clipboard_images_never_reach_the_ui() {
    let (core, ui, dir) = attached("ipc-clip");
    assert_eq!(dispatch(&core, CallerPage::Main, "ccm:clipboard-image", &[json!("data:image/png;base64,AAAA")]).unwrap(), json!(false));
    assert_eq!(dispatch(&core, CallerPage::Main, "ccm:clipboard-image-file", &[json!("relative.png")]).unwrap(), json!(false));
    assert_eq!(dispatch(&core, CallerPage::Main, "ccm:clipboard-image-file", &[json!(3)]).unwrap(), json!(false));
    assert!(lock(&ui.clipboard_images).is_empty());
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn an_unknown_channel_is_not_ported_and_every_local_channel_is_handled() {
    let (core, _ui, dir) = attached("ipc-unknown");
    assert_eq!(dispatch(&core, CallerPage::Main, "shell:nope", &[]), Err("not ported: shell:nope".to_owned()));
    assert!(!handles("ccm:nope"));
    assert!(!handles("ccm:zoom"));
    assert!(!handles("shell:window"));
    for c in LOCAL {
        assert!(handles(c), "{c}");
    }
    for c in crate::remote::CHANNELS.iter().chain(files::CHANNELS.iter()).chain(crate::preview::ipc::CHANNELS.iter()) {
        assert!(handles(c), "{c}");
    }
    let _ = std::fs::remove_dir_all(dir);
}
