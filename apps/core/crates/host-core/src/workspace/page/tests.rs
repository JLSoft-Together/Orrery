use std::sync::Arc;
use std::time::Duration;

use serde_json::{json, Value};

use super::*;
use crate::core::ShellKind;
use crate::testing::{temp_core, FakeUi};

fn rig(main: bool) -> (Arc<HostCore>, Arc<FakeUi>, Arc<PageWorkspace>, std::path::PathBuf) {
    let (core, dir) = temp_core("page");
    let ui = Arc::new(if main { FakeUi::new().with_main(true) } else { FakeUi::new() });
    let page = PageWorkspace::new(&core, NoKeep);
    core.attach(ui.clone(), ShellKind::Page(page.clone()));
    (core, ui, page, dir)
}

fn answer_each(core: &Arc<HostCore>, ui: &Arc<FakeUi>, count: usize, reply: impl Fn(&Target, &str, &Value) -> Option<(String, Value)> + Send + 'static) -> std::thread::JoinHandle<()> {
    let (core, ui) = (core.clone(), ui.clone());
    std::thread::spawn(move || {
        let mut seen = 0;
        let start = std::time::Instant::now();
        while seen < count && start.elapsed() < Duration::from_secs(5) {
            let emitted = ui.emitted();
            for (target, event, payload) in emitted.iter().skip(seen) {
                if let Some((id, v)) = reply(target, event, payload) {
                    while !core.asks().reply(&id, v.clone()) && start.elapsed() < Duration::from_secs(5) {
                        std::thread::yield_now();
                    }
                }
            }
            seen = emitted.len();
            std::thread::yield_now();
        }
    })
}

#[test]
fn an_action_reaches_the_main_page_with_the_caller_json() {
    let (core, ui, page, dir) = rig(true);
    page.set_ready(true);
    let replier = answer_each(&core, &ui, 1, |_, _, p| Some((p["id"].as_str()?.to_owned(), json!({ "ok": true, "paneKey": "p1" }))));
    let got = core.workspace().ask(WorkspaceAction::SessionOpen, json!({ "cwd": "/x" }), &Caller::Url, Duration::from_secs(5));
    replier.join().unwrap();
    assert_eq!(got, Asked::Reply(json!({ "ok": true, "paneKey": "p1" })));
    let (target, event, payload) = ui.emitted().remove(0);
    assert_eq!((target, event.as_str()), (Target::Main, ORRERY_EVENT));
    assert_eq!(payload["action"], "session.open");
    assert_eq!(payload["args"], json!({ "cwd": "/x" }));
    assert_eq!(payload["caller"], json!({ "source": "url" }));
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn no_main_window_is_offline_and_sends_nothing() {
    let (core, ui, page, dir) = rig(false);
    page.set_ready(true);
    assert!(!core.workspace().ready());
    assert_eq!(core.workspace().ask(WorkspaceAction::SessionList, json!({}), &Caller::Phone, Duration::from_millis(20)), Asked::Offline);
    assert!(!core.workspace().focus_terminal("t1", Duration::from_millis(20)));
    assert!(ui.emitted().is_empty());
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn a_page_still_loading_is_offline_after_the_deadline() {
    let (core, ui, _page, dir) = rig(true);
    assert_eq!(core.workspace().ask(WorkspaceAction::SessionList, json!({}), &Caller::Phone, Duration::from_millis(30)), Asked::Offline);
    assert!(ui.emitted().is_empty());
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn focus_is_handled_only_when_the_page_says_true() {
    let (core, ui, page, dir) = rig(true);
    page.set_ready(true);
    let replier = answer_each(&core, &ui, 1, |_, e, _| (e == FOCUS_EVENT).then(|| (FOCUS_ID.to_owned(), json!(true))));
    assert!(core.workspace().focus_terminal("t1", Duration::from_secs(5)));
    replier.join().unwrap();
    assert_eq!(ui.emitted()[0], (Target::Main, FOCUS_EVENT.to_owned(), json!("t1")));
    let replier = answer_each(&core, &ui, 2, |_, e, _| (e == FOCUS_EVENT).then(|| (FOCUS_ID.to_owned(), json!("yes"))));
    assert!(!core.workspace().focus_terminal("t2", Duration::from_secs(5)));
    replier.join().unwrap();
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn save_editors_asks_every_label_and_needs_all_true() {
    let (core, ui, page, dir) = rig(true);
    let labels = vec!["main".to_owned(), "compact".to_owned()];
    let replier = answer_each(&core, &ui, 2, |t, _, p| match t {
        Target::Owner(label) => Some((save_reply_key(label, p.as_u64()?), json!(true))),
        _ => None,
    });
    assert!(page.save_editors(&labels, Duration::from_secs(5)));
    replier.join().unwrap();
    let targets: Vec<Target> = ui.emitted().into_iter().map(|(t, e, _)| {
        assert_eq!(e, SAVE_ALL_EVENT);
        t
    }).collect();
    assert_eq!(targets, vec![Target::Owner("main".into()), Target::Owner("compact".into())]);
    let replier = answer_each(&core, &ui, 4, |t, _, p| match t {
        Target::Owner(label) if label == "main" => Some((save_reply_key(label, p.as_u64()?), json!(true))),
        _ => None,
    });
    assert!(!page.save_editors(&labels, Duration::from_millis(200)));
    replier.join().unwrap();
    assert_eq!(core.asks().replies().lock().unwrap().len(), 0);
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn a_dropped_core_leaves_the_page_offline() {
    let (core, _ui, page, dir) = rig(true);
    drop(core);
    assert!(!page.ready());
    assert_eq!(page.ask(WorkspaceAction::SessionList, json!({}), &Caller::Tray, Duration::from_millis(10)), Asked::Offline);
    assert!(page.save_editors(&[], Duration::from_millis(10)));
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn callers_serialize_like_the_page_expects() {
    assert_eq!(Caller::Mcp { pane: "p".into() }.to_json(), json!({ "source": "mcp", "pane": "p" }));
    assert_eq!(Caller::Telegram.to_json(), json!({ "source": "telegram" }));
    assert_eq!(Caller::Phone.to_json(), json!({ "source": "phone" }));
    assert_eq!(Caller::Url.to_json(), json!({ "source": "url" }));
    assert_eq!(Caller::Tray.to_json(), json!({ "source": "tray" }));
}
