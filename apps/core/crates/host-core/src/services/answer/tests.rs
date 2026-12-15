use std::sync::{Arc, Mutex};

use term_core::menu::{TermMenu, TermMenuItem, TermMenuKind};

use super::*;
use crate::testing::lock;
use crate::services::badge::tests::item;
use crate::term_hub::BoardMenu;
use crate::testing::{temp_core, FakeEffects, FakeUi};

fn pane(running: bool, menu: bool) -> BoardPane {
    let m = TermMenu {
        kind: TermMenuKind::Permission,
        agent: "claude",
        items: vec![TermMenuItem { index: 1, label: "Yes".into(), row: 3, selected: true, checked: None, is_other: false, is_submit: false }],
        highlighted: Some(1),
        numbered: true,
        confident: true,
        first_row: 3,
        last_row: 4,
    };
    BoardPane { id: "pane-t1".into(), pid: 7, running, menu: menu.then(|| BoardMenu { menu: m, question: "Run it?".into(), since_ms: 1 }) }
}

struct Rig {
    items: Vec<InboxItem>,
    pane: Option<BoardPane>,
    status: Option<&'static str>,
    gate: Mutex<TextGate>,
    sent: Mutex<Vec<(String, Vec<u8>)>>,
    fail: bool,
}

impl Rig {
    fn new() -> Rig {
        Rig { items: vec![item("a", "question", "t1", Some("Deploy?"))], pane: Some(pane(true, false)), status: Some("waiting"), gate: Mutex::default(), sent: Mutex::default(), fail: false }
    }

    fn ask(&self, stamp: &str, text: &str, pane_key: Option<&str>) -> TextResult {
        let pane = |_: &str| self.pane.clone();
        let status = |_: &str| self.status.map(str::to_owned);
        let world = World { items: &self.items, pane: &pane, status: &status };
        let route = |k: &str, b: &[u8]| {
            if self.fail {
                return Err("refused".to_owned());
            }
            lock(&self.sent).push((k.to_owned(), b.to_vec()));
            Ok(())
        };
        send_with(&self.gate, &world, &route, &Ask { item_id: "a", stamp, text, pane_key })
    }
}

#[test]
fn sends_text_plus_enter_once() {
    let r = Rig::new();
    assert_eq!(r.ask("s-a", "  yes\u{7}please \n", None), TextResult::Sent);
    assert_eq!(*lock(&r.sent), vec![("pane-t1".to_owned(), b"yes please\r".to_vec())]);
    assert_eq!(r.ask("s-a", "again", None), TextResult::Changed);
    assert_eq!(lock(&r.sent).len(), 1);
}

#[test]
fn refuses_when_stamp_changed() {
    let r = Rig::new();
    assert_eq!(r.ask("s-old", "yes", None), TextResult::Changed);
    assert_eq!(r.ask("s-a", "yes", Some("other-pane")), TextResult::Changed);
    assert!(lock(&r.sent).is_empty());
    let none = Rig { items: Vec::new(), ..Rig::new() };
    assert_eq!(none.ask("s-a", "yes", None), TextResult::Changed);
}

#[test]
fn refuses_when_pane_gone() {
    let r = Rig { pane: None, ..Rig::new() };
    assert_eq!(r.ask("s-a", "yes", None), TextResult::Gone);
    assert!(lock(&r.sent).is_empty());
}

#[test]
fn refuses_when_pane_closed() {
    let r = Rig { pane: Some(pane(false, false)), ..Rig::new() };
    assert_eq!(r.ask("s-a", "yes", None), TextResult::Gone);
    assert!(lock(&r.sent).is_empty());
}

#[test]
fn refuses_when_the_pane_is_no_longer_waiting_or_shows_a_permission_menu() {
    let moved_on = Rig { status: Some("working"), ..Rig::new() };
    assert_eq!(moved_on.ask("s-a", "yes", None), TextResult::Changed);
    let unknown = Rig { status: None, ..Rig::new() };
    assert_eq!(unknown.ask("s-a", "yes", None), TextResult::Changed);
    let menu = Rig { pane: Some(pane(true, true)), ..Rig::new() };
    assert_eq!(menu.ask("s-a", "yes", None), TextResult::Changed);
    let permission_item = Rig { items: vec![item("a", "permission", "t1", None)], pane: Some(pane(true, true)), ..Rig::new() };
    assert_eq!(permission_item.ask("s-a", "1", None), TextResult::Changed);
    for r in [moved_on, unknown, menu, permission_item] {
        assert!(lock(&r.sent).is_empty());
    }
}

#[test]
fn refuses_when_busy() {
    let r = Rig::new();
    assert!(lock(&r.gate).begin("pane-t1"));
    assert_eq!(r.ask("s-a", "yes", None), TextResult::Busy);
    lock(&r.gate).end("pane-t1");
    assert_eq!(r.ask("s-a", "yes", None), TextResult::Sent);
    assert!(!lock(&r.gate).busy("pane-t1"));
}

#[test]
fn empty_text_is_refused() {
    let r = Rig::new();
    assert_eq!(r.ask("s-a", " \n\u{7}\t", None), TextResult::Empty);
    assert!(lock(&r.sent).is_empty());
    assert_eq!(r.ask("s-a", "ok", None), TextResult::Sent);
}

#[test]
fn a_failed_write_reports_gone_and_leaves_the_item_answerable() {
    let mut r = Rig::new();
    r.fail = true;
    assert_eq!(r.ask("s-a", "yes", None), TextResult::Gone);
    r.fail = false;
    assert_eq!(r.ask("s-a", "yes", None), TextResult::Sent);
}

#[test]
fn the_sent_mark_is_dropped_with_items_that_left_the_inbox() {
    let mut g = TextGate::default();
    let live = vec![item("a", "question", "t1", None)];
    g.mark("a", "s1", &live);
    assert!(g.is_sent("a", "s1"));
    let later = vec![item("b", "question", "t2", None)];
    g.mark("b", "s2", &later);
    assert!(!g.is_sent("a", "s1") && g.is_sent("b", "s2"));
}

fn native(tag: &str) -> (Arc<HostCore>, Arc<FakeUi>, std::path::PathBuf) {
    let (core, dir) = temp_core(tag);
    let ui = Arc::new(FakeUi::new());
    core.attach(ui.clone(), crate::ShellKind::Native(Arc::new(FakeEffects::new())));
    (core, ui, dir)
}

#[test]
fn inbox_and_notification_share_one_path_and_a_refusal_shows_a_toast_without_the_text() {
    let (core, ui, dir) = native("answer-shared");
    let secret = "hunter2-do-not-leak";
    assert_eq!(send_text(&core, "gone", "s", secret), TextResult::Changed);
    let ev = NoticeReplyEvent { pane_key: "pane-t1".into(), item_id: "gone".into(), stamp: "s".into(), text: secret.into() };
    assert_eq!(notice_reply(&core, &ev), Err("changed".into()));
    assert_eq!(core.services().toasts.len(), 1);
    let all = format!("{:?}{:?}", ui.emitted(), crate::sync::lock(&ui.notices));
    assert!(!all.contains(secret), "{all}");
    assert!(all.contains(text(&core.locale()).reply_changed));
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn the_key_route_can_be_swapped_for_the_workspace_service() {
    let (core, _ui, dir) = native("answer-route");
    let seen: Arc<Mutex<Vec<String>>> = Arc::default();
    let s = seen.clone();
    core.services().set_key_route(Some(Arc::new(move |_, k, _| {
        lock(&s).push(k.to_owned());
        Ok(())
    })));
    assert!(core.services().key_route().is_some());
    core.services().set_key_route(None);
    assert!(core.services().key_route().is_none());
    let _ = std::fs::remove_dir_all(dir);
}
