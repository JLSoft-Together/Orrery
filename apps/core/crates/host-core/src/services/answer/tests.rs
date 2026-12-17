use std::sync::{Arc, Mutex};

use term_core::menu::{TermMenu, TermMenuItem, TermMenuKind};

use super::*;
use crate::testing::lock;
use crate::services::badge::tests::item;
use crate::term_hub::{BoardMenu, ScreenAsk};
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
    BoardPane { id: "pane-t1".into(), pid: 7, running, screen: if menu { ScreenAsk::Menu } else { ScreenAsk::Clear }, menu: menu.then(|| BoardMenu { menu: m, question: "Run it?".into(), since_ms: 1 }) }
}

struct Rig {
    items: Vec<InboxItem>,
    pane: Option<BoardPane>,
    status: Option<&'static str>,
    gate: Mutex<TextGate>,
    sent: Mutex<Vec<(String, Vec<u8>)>>,
    fail: Option<KeysError>,
    before_write: Option<BoardPane>,
    after_text: Option<BoardPane>,
    paused: Mutex<Vec<u64>>,
    settled: Option<BoardPane>,
    after_text_status: Option<&'static str>,
    second: Option<(&'static str, Option<&'static str>)>,
    second_out: Mutex<Vec<TextResult>>,
}

impl Rig {
    fn new() -> Rig {
        Rig { items: vec![item("a", "question", "t1", Some("Deploy?"))], pane: Some(pane(true, false)), status: Some("waiting"), gate: Mutex::default(), sent: Mutex::default(), fail: None, before_write: None, after_text: None, paused: Mutex::default(), settled: None, after_text_status: None, second: None, second_out: Mutex::default() }
    }

    fn ask(&self, stamp: &str, text: &str, pane_key: Option<&str>) -> TextResult {
        self.ask_item("a", stamp, text, pane_key)
    }

    fn ask_item(&self, item_id: &str, stamp: &str, text: &str, pane_key: Option<&str>) -> TextResult {
        let live = Mutex::new(self.pane.clone());
        let pane = |_: &str| lock(&live).clone();
        let now = Mutex::new(self.status);
        let status = |_: &str| lock(&now).map(str::to_owned);
        let typed = |_: &str, text: &str| {
            assert!(!text.is_empty());
            lock(&live).as_ref().is_some_and(|p| p.running && matches!(p.screen, ScreenAsk::Clear | ScreenAsk::Draft))
        };
        let items = || Arc::new(self.items.clone());
        let world = World { items: &items, pane: &pane, typed: &typed, status: &status };
        let route: &KeysRoute<'_> = &|k, b, guard| {
            if let Some(e) = &self.fail {
                return Err(e.clone());
            }
            if let Some(p) = &self.before_write {
                *lock(&live) = Some(p.clone());
            }
            if !guard() {
                return Err(KeysError::Held);
            }
            lock(&self.sent).push((k.to_owned(), b.to_vec()));
            Ok(())
        };
        let pause = |d: Duration| {
            assert!(self.gate.try_lock().is_ok());
            lock(&self.paused).push(d.as_millis() as u64);
            if let Some(p) = self.settled.as_ref().filter(|_| d == SETTLE_STEP) {
                *lock(&live) = Some(p.clone());
            }
            if d == SETTLE_STEP {
                return;
            }
            if self.after_text_status.is_some() {
                *lock(&now) = self.after_text_status;
            }
            if let Some((id, pane_key)) = self.second {
                let stamp = format!("s-{id}");
                let out = std::thread::scope(|s| s.spawn(|| self.ask_item(id, &stamp, "second", pane_key)).join().unwrap());
                lock(&self.second_out).push(out);
            }
            if let Some(p) = &self.after_text {
                *lock(&live) = Some(p.clone());
            }
        };
        send_with(&self.gate, &world, route, &pause, &Ask { item_id, stamp, text, pane_key })
    }
}

#[test]
fn sends_text_plus_enter_once() {
    let r = Rig::new();
    assert_eq!(r.ask("s-a", "  yes\u{7}please \n", None), TextResult::Sent);
    assert_eq!(*lock(&r.sent), vec![("pane-t1".to_owned(), b"yes please".to_vec()), ("pane-t1".to_owned(), b"\r".to_vec())]);
    assert_eq!(r.ask("s-a", "again", None), TextResult::Changed);
    assert_eq!(lock(&r.sent).len(), 2);
    assert_eq!(*lock(&r.paused), [200]);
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

fn with_screen(screen: ScreenAsk) -> BoardPane {
    BoardPane { screen, ..pane(true, false) }
}

#[test]
fn refuses_when_the_screen_is_unread_or_may_hold_a_menu() {
    for screen in [ScreenAsk::Unread, ScreenAsk::Unsure] {
        let r = Rig { pane: Some(with_screen(screen)), ..Rig::new() };
        assert_eq!(r.ask("s-a", "yes", None), TextResult::Changed, "{screen:?}");
        assert!(lock(&r.sent).is_empty());
    }
}

#[test]
fn a_menu_that_opens_just_before_the_write_stops_the_text() {
    let r = Rig { before_write: Some(pane(true, true)), ..Rig::new() };
    assert_eq!(r.ask("s-a", "yes", None), TextResult::Changed);
    let closed = Rig { before_write: Some(pane(false, false)), ..Rig::new() };
    assert_eq!(closed.ask("s-a", "yes", None), TextResult::Gone);
    assert!(lock(&r.sent).is_empty() && lock(&closed.sent).is_empty());
}

#[test]
fn a_menu_that_opens_after_the_text_holds_enter_and_blocks_a_second_send() {
    for after in [pane(true, true), with_screen(ScreenAsk::Unsure), pane(false, false)] {
        let r = Rig { after_text: Some(after), ..Rig::new() };
        assert_eq!(r.ask("s-a", "yes", None), TextResult::TextOnly);
        assert_eq!(*lock(&r.sent), vec![("pane-t1".to_owned(), b"yes".to_vec())]);
        assert_eq!(r.ask("s-a", "yes", None), TextResult::Changed);
        assert_eq!(lock(&r.sent).len(), 1);
    }
}

#[test]
fn a_screen_that_is_still_drawing_is_waited_for_and_given_up_after_the_limit() {
    let late = Rig { pane: Some(with_screen(ScreenAsk::Unread)), settled: Some(pane(true, false)), ..Rig::new() };
    assert_eq!(late.ask("s-a", "yes", None), TextResult::Sent);
    assert_eq!(*lock(&late.paused), [50, 200]);
    let menu = Rig { pane: Some(with_screen(ScreenAsk::Unread)), settled: Some(pane(true, true)), ..Rig::new() };
    assert_eq!(menu.ask("s-a", "yes", None), TextResult::Changed);
    let never = Rig { pane: Some(with_screen(ScreenAsk::Unread)), ..Rig::new() };
    assert_eq!(never.ask("s-a", "yes", None), TextResult::Changed);
    assert_eq!(lock(&never.paused).len() as u128, KEYS_READY_MAX.as_millis() / SETTLE_STEP.as_millis());
    assert!(lock(&menu.sent).is_empty() && lock(&never.sent).is_empty());
}

#[test]
fn unsent_text_in_the_input_box_is_its_own_refusal() {
    let r = Rig { pane: Some(with_screen(ScreenAsk::Draft)), ..Rig::new() };
    assert_eq!(r.ask("s-a", "yes", None), TextResult::Draft);
    assert!(lock(&r.sent).is_empty());
    assert!(!lock(&r.gate).busy("pane-t1") && !lock(&r.gate).is_sent("a", "s-a"));
    for lang in ["en", "vi"] {
        assert_ne!(TextResult::Draft.refusal(text(lang)), TextResult::Changed.refusal(text(lang)));
    }
}

#[test]
fn an_agent_that_started_working_after_the_text_does_not_get_enter() {
    let r = Rig { after_text_status: Some("working"), ..Rig::new() };
    assert_eq!(r.ask("s-a", "yes", None), TextResult::TextOnly);
    assert_eq!(lock(&r.sent).len(), 1);
}

#[test]
fn a_notification_and_the_inbox_cannot_type_into_one_pane_at_the_same_time() {
    let both = || vec![item("a", "question", "t1", None), item("b", "question", "t1", None)];
    for (first, second) in [(Some("pane-t1"), None), (None, Some("pane-t1"))] {
        let r = Rig { items: both(), second: Some(("b", second)), ..Rig::new() };
        assert_eq!(r.ask("s-a", "first", first), TextResult::Sent);
        assert_eq!(*lock(&r.second_out), [TextResult::Busy]);
        assert_eq!(*lock(&r.sent), vec![("pane-t1".to_owned(), b"first".to_vec()), ("pane-t1".to_owned(), b"\r".to_vec())]);
        let same = Rig { second: Some(("a", second)), ..Rig::new() };
        assert_eq!(same.ask("s-a", "first", first), TextResult::Sent);
        assert_eq!(*lock(&same.second_out), [TextResult::Changed]);
    }
}

#[test]
fn a_panic_while_typing_frees_the_pane_but_never_types_the_answer_again() {
    let r = Rig::new();
    let broken = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let plan = Plan { item_id: "a".into(), stamp: "s-a".into(), pane_key: "pane-t1".into(), text: "yes".into() };
        lock(&r.gate).begin(&plan.pane_key);
        lock(&r.gate).mark(&plan.item_id, &plan.stamp, &r.items);
        let _hold = Hold { gate: &r.gate, plan: &plan, answered: true };
        panic!("route failed");
    }));
    assert!(broken.is_err());
    assert!(!lock(&r.gate).busy("pane-t1") && lock(&r.gate).is_sent("a", "s-a"));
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
fn a_notification_reply_keeps_its_text_and_is_refused_over_2000_characters() {
    let r = Rig::new();
    let long = "ế".repeat(REPLY_TEXT_MAX);
    assert_eq!(r.ask("s-a", &format!("{long}x"), Some("pane-t1")), TextResult::TooLong);
    assert_eq!(r.ask("s-a", " \n\u{7}", Some("pane-t1")), TextResult::Empty);
    assert!(lock(&r.sent).is_empty());
    assert_eq!(r.ask("s-a", &long, Some("pane-t1")), TextResult::Sent);
    assert!(crate::term_hub::keys_fit("pane-t1", long.as_bytes()));
    assert_eq!(lock(&r.sent)[0], ("pane-t1".to_owned(), long.into_bytes()));
    assert_eq!(clean_reply_text(" a  b\r\nc\u{2028}d\u{1b}[A "), Ok("a  b c d [A".to_owned()));
}

#[test]
fn a_reply_event_never_prints_its_text() {
    let ev = NoticeReplyEvent { pane_key: "p".into(), item_id: "i".into(), stamp: "s".into(), text: "hunter2".into() };
    let shown = format!("{ev:?}");
    assert!(shown.contains("pane_key") && !shown.contains("hunter2"), "{shown}");
}

#[test]
fn a_failed_write_is_not_called_gone_and_leaves_the_item_answerable() {
    let mut r = Rig::new();
    for (e, want) in [(KeysError::Gone, TextResult::Gone), (KeysError::Bad, TextResult::Failed), (KeysError::NotReady, TextResult::Failed)] {
        r.fail = Some(e);
        assert_eq!(r.ask("s-a", "yes", None), want);
    }
    r.fail = None;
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
    core.services().set_key_route(Some(Arc::new(move |_, k, _, _| {
        lock(&s).push(k.to_owned());
        Ok(())
    })));
    assert!(core.services().key_route().is_some());
    core.services().set_key_route(None);
    assert!(core.services().key_route().is_none());
    let _ = std::fs::remove_dir_all(dir);
}

fn idle_rig() -> Rig {
    Rig { items: vec![item("idle:t1", "done", "t1", None)], status: Some("idle"), ..Rig::new() }
}

#[test]
fn a_notification_sends_the_next_prompt_to_an_idle_agent() {
    let r = idle_rig();
    assert_eq!(r.ask_item("idle:t1", "s-idle:t1", "run the tests", Some("pane-t1")), TextResult::Sent);
    assert_eq!(*lock(&r.sent), vec![("pane-t1".to_owned(), b"run the tests".to_vec()), ("pane-t1".to_owned(), b"\r".to_vec())]);
    assert_eq!(r.ask_item("idle:t1", "s-idle:t1", "again", Some("pane-t1")), TextResult::Changed);
}

#[test]
fn an_idle_reply_is_refused_when_anything_moved_on() {
    let ask = |r: &Rig, stamp: &str, pane: Option<&str>| r.ask_item("idle:t1", stamp, "go", pane);
    for status in ["working", "waiting", "error"] {
        let r = Rig { status: Some(status), ..idle_rig() };
        assert_eq!(ask(&r, "s-idle:t1", Some("pane-t1")), TextResult::Changed, "{status}");
        assert!(lock(&r.sent).is_empty());
    }
    let r = idle_rig();
    assert_eq!(ask(&r, "idle|older turn", Some("pane-t1")), TextResult::Changed);
    assert_eq!(ask(&r, "s-idle:t1", Some("other-pane")), TextResult::Changed);
    assert_eq!(ask(&r, "s-idle:t1", None), TextResult::Changed);
    assert!(lock(&r.sent).is_empty());
    for (screen, want) in [(ScreenAsk::Draft, TextResult::Draft), (ScreenAsk::Unsure, TextResult::Changed), (ScreenAsk::Unread, TextResult::Changed)] {
        let r = Rig { pane: Some(with_screen(screen)), ..idle_rig() };
        assert_eq!(ask(&r, "s-idle:t1", Some("pane-t1")), want, "{screen:?}");
        assert!(lock(&r.sent).is_empty());
    }
    let menu = Rig { pane: Some(pane(true, true)), ..idle_rig() };
    assert_eq!(ask(&menu, "s-idle:t1", Some("pane-t1")), TextResult::Changed);
    let gone = Rig { pane: Some(pane(false, false)), ..idle_rig() };
    assert_eq!(ask(&gone, "s-idle:t1", Some("pane-t1")), TextResult::Gone);
    assert!(lock(&menu.sent).is_empty() && lock(&gone.sent).is_empty());
}

#[test]
fn an_ordinary_done_item_never_takes_text() {
    let r = Rig { items: vec![item("a", "done", "t1", None)], status: Some("idle"), ..Rig::new() };
    assert_eq!(r.ask("s-a", "go", Some("pane-t1")), TextResult::Changed);
    assert!(lock(&r.sent).is_empty());
}
