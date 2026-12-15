use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

use core_vm::toasts::{DismissReason, ToastAction, ToastInput, ToastKind};

use super::*;
use crate::testing::{temp_core, FakeUi};

fn input(text: &str, ms: Option<u64>) -> ToastInput {
    ToastInput { id: None, kind: ToastKind::Info, text: text.into(), title: None, detail: None, meta: None, art: None, timeout_ms: ms, actions: Vec::new() }
}

fn rig(tag: &str) -> (Arc<HostCore>, Arc<FakeUi>, std::path::PathBuf) {
    let (core, dir) = temp_core(tag);
    let ui = Arc::new(FakeUi::new());
    core.attach(ui.clone(), crate::ShellKind::Page(Arc::new(crate::workspace::NullWorkspace)));
    (core, ui, dir)
}

fn last_ids(ui: &FakeUi) -> Vec<String> {
    let emits = ui.emitted();
    let (_, event, payload) = emits.iter().rev().find(|(_, e, _)| e == EVENT).cloned().expect("toast event");
    assert_eq!(event, EVENT);
    payload["toasts"].as_array().unwrap().iter().map(|t| t["input"]["text"].as_str().unwrap().to_owned()).collect()
}

#[test]
fn the_queue_shows_max_3_and_emits_the_visible_list_on_every_change() {
    let (core, ui, dir) = rig("toast-queue");
    let hub = &core.services().toasts;
    let ids: Vec<String> = (1..=4).map(|n| hub.push(&core, input(&format!("t{n}"), Some(0)))).collect();
    assert_eq!(hub.len(), 4);
    assert_eq!(last_ids(&ui), vec!["t2", "t3", "t4"]);
    hub.remove(&core, &ids[0]);
    assert_eq!(hub.len(), 3);
    assert_eq!(last_ids(&ui), vec!["t2", "t3", "t4"]);
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn the_same_id_replaces_instead_of_stacking() {
    let (core, _ui, dir) = rig("toast-dedupe");
    let hub = &core.services().toasts;
    let mut a = input("first", Some(0));
    a.id = Some("undo-1".into());
    let mut b = input("second", Some(0));
    b.id = Some("undo-1".into());
    hub.push(&core, a);
    hub.push(&core, b);
    assert_eq!(hub.len(), 1);
    assert_eq!(hub.visible_json()["toasts"][0]["input"]["text"], "second");
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn a_timeout_dismisses_the_toast_and_a_hold_keeps_it() {
    let (core, ui, dir) = rig("toast-timeout");
    let hub = &core.services().toasts;
    let id = hub.push(&core, input("gone soon", Some(40)));
    let kept = hub.push(&core, input("held", Some(40)));
    hub.hold(&core, &kept, true);
    let start = Instant::now();
    while hub.len() > 1 && start.elapsed() < Duration::from_secs(3) {
        std::thread::sleep(Duration::from_millis(10));
    }
    assert_eq!(hub.len(), 1);
    assert_eq!(last_ids(&ui), vec!["held"]);
    assert_ne!(id, kept);
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn an_action_reaches_the_sink_only_for_a_live_toast_and_a_known_action() {
    let (core, _ui, dir) = rig("toast-act");
    let hub = &core.services().toasts;
    let hits = Arc::new(AtomicUsize::new(0));
    let seen = hits.clone();
    hub.on_action(Some(Arc::new(move |_, toast, action| {
        assert_eq!((toast, action), ("undo-9", "undo"));
        seen.fetch_add(1, Ordering::SeqCst);
    })));
    let mut t = input("Deleted", Some(0));
    t.id = Some("undo-9".into());
    t.actions = vec![ToastAction { id: "undo".into(), label: "Undo".into(), primary: true }];
    hub.push(&core, t);
    hub.act(&core, "undo-9", "undo");
    hub.act(&core, "undo-9", "other");
    hub.act(&core, "nope", "undo");
    assert_eq!(hits.load(Ordering::SeqCst), 1);
    hub.dismiss(&core, "undo-9", DismissReason::Close);
    hub.act(&core, "undo-9", "undo");
    assert_eq!(hits.load(Ordering::SeqCst), 1);
    assert!(hub.is_empty());
    let _ = std::fs::remove_dir_all(dir);
}
