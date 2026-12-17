use core_vm::derive::inbox_answer::{AnswerMenu, AnswerMenuItem, MenuKind, menu_sig};
use gpui::{AppContext, TestAppContext, VisualTestContext};
use orrery_win::app::root::{Page, Root};
use orrery_win::boot::args::StartOpts;
use orrery_win::features::inbox::InboxView;
use orrery_win::vm::fixture::FixtureSource;
use orrery_win::vm::machines::{PendingQuestion, QuestionKind, Questions, SessionRef};
use orrery_win::vm::model::VmModel;
use orrery_win::vm::pane_input::{AnswerOutcome, MenuAnswerOutcome, MenuSeen, PaneInput, TextAsk};
use orrery_win::vm::services::Services;
use orrery_win::window::main_win::install_globals;
use parking_lot::Mutex;
use std::sync::Arc;

#[derive(Default)]
struct Pane {
    menu: Mutex<Option<MenuSeen>>,
    typed: Mutex<Vec<String>>,
    menu_hidden: std::sync::atomic::AtomicBool,
    asks: std::sync::atomic::AtomicUsize,
}

impl PaneInput for Pane {
    fn answer(&self, t: &SessionRef, key: &str) -> AnswerOutcome {
        self.typed.lock().push(format!("{}:{key}", t.id));
        AnswerOutcome::Sent
    }
    fn menu(&self, _: &SessionRef) -> Option<MenuSeen> {
        self.menu.lock().clone()
    }
    fn answer_menu_sig(&self, _: &SessionRef, pane_key: &str, sig: &str, index: i64) -> MenuAnswerOutcome {
        match self.menu.lock().as_ref() {
            Some(m) if m.pane_key == pane_key && menu_sig(&m.menu, &m.question) == sig => {
                self.typed.lock().push(format!("{pane_key}:{index}"));
                MenuAnswerOutcome::Sent
            }
            _ => MenuAnswerOutcome::Changed,
        }
    }
    fn text_ready(&self, _: &SessionRef) -> bool {
        self.asks.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        self.menu.lock().is_none() && !self.menu_hidden.load(std::sync::atomic::Ordering::SeqCst)
    }
    fn submit(&self, ask: &TextAsk) -> AnswerOutcome {
        self.typed.lock().push(format!("submit:{}:{}", ask.session.id, ask.text));
        AnswerOutcome::Sent
    }
}

fn menu(q: &str) -> MenuSeen {
    let items = ["Allow", "Deny"].iter().enumerate().map(|(i, l)| AnswerMenuItem { index: i as i64 + 1, label: (*l).into(), row: i as i64, is_other: false, is_submit: false }).collect();
    MenuSeen { pane_key: "pty-1".into(), menu: AnswerMenu { kind: MenuKind::Permission, agent: "claude".into(), items, numbered: true }, question: q.into(), since_ms: 5 }
}

fn setup(cx: &mut TestAppContext, pane: Arc<Pane>) -> (gpui::Entity<Root>, &mut VisualTestContext) {
    setup_with(cx, pane, Questions::new())
}

fn setup_with(cx: &mut TestAppContext, pane: Arc<Pane>, questions: Questions) -> (gpui::Entity<Root>, &mut VisualTestContext) {
    cx.update(|cx| install_globals(&StartOpts { prefs: false, ..Default::default() }, false, cx));
    let vm = cx.new(|cx| VmModel::start(Box::new(FixtureSource::new()), false, cx));
    cx.run_until_parked();
    vm.update(cx, |m, cx| m.set_machines(orrery_win::vm::fixture_peers::peers(jiff::Timestamp::now()), questions, cx));
    let services = Services::with_input(pane);
    let (root, vcx) = cx.add_window_view(|window, cx| Root::new(vm, services, window, cx));
    vcx.run_until_parked();
    root.update_in(vcx, |r, window, cx| r.show_page(Page::Inbox, window, cx));
    vcx.run_until_parked();
    (root, vcx)
}

fn inbox(root: &gpui::Entity<Root>, cx: &mut VisualTestContext) -> gpui::Entity<InboxView> {
    root.read_with(cx, |r, _| r.inbox().expect("inbox").clone())
}

fn local_waiting(view: &gpui::Entity<InboxView>, cx: &mut VisualTestContext) -> String {
    view.read_with(cx, |v, _| v.groups().iter().flat_map(|g| &g.cards).find(|c| c.session.machine == "local" && c.status.needs_owner()).map(|c| c.id.clone()).expect("local waiting card"))
}

#[gpui::test]
fn a_reported_menu_shows_options_and_a_click_types_that_key(cx: &mut TestAppContext) {
    let pane = Arc::new(Pane::default());
    *pane.menu.lock() = Some(menu("Run it?"));
    let (root, cx) = setup(cx, pane.clone());
    let view = inbox(&root, cx);
    let id = local_waiting(&view, cx);
    assert_eq!(view.read_with(cx, |v, _| v.menu_count()), 1);
    let sig = view.read_with(cx, |v, _| v.menu_options_of(&id).expect("options").sig);
    assert_eq!(sig, menu_sig(&menu("Run it?").menu, "Run it?"));
    assert!(pane.typed.lock().is_empty());
    view.update(cx, |v, cx| assert!(v.answer_menu(&id, &sig, 2, cx)));
    cx.run_until_parked();
    assert_eq!(pane.typed.lock().len(), 1);
    assert_eq!(pane.typed.lock()[0], "pty-1:2");
    view.update(cx, |v, cx| assert!(!v.answer_menu(&id, &sig, 1, cx)));
    cx.run_until_parked();
    assert_eq!(pane.typed.lock().len(), 1);
}

#[gpui::test]
fn a_changed_menu_refuses_the_stale_click_and_types_nothing(cx: &mut TestAppContext) {
    let pane = Arc::new(Pane::default());
    *pane.menu.lock() = Some(menu("Run it?"));
    let (root, cx) = setup(cx, pane.clone());
    let view = inbox(&root, cx);
    let id = local_waiting(&view, cx);
    let sig = view.read_with(cx, |v, _| v.menu_options_of(&id).expect("options").sig);
    *pane.menu.lock() = Some(menu("A different question?"));
    view.update(cx, |v, cx| assert!(v.answer_menu(&id, &sig, 1, cx)));
    cx.run_until_parked();
    assert!(pane.typed.lock().is_empty());
}

#[gpui::test]
fn no_menu_on_screen_means_no_options_and_a_click_is_refused(cx: &mut TestAppContext) {
    let pane = Arc::new(Pane::default());
    let (root, cx) = setup(cx, pane.clone());
    let view = inbox(&root, cx);
    let id = local_waiting(&view, cx);
    assert_eq!(view.read_with(cx, |v, _| v.menu_count()), 0);
    assert!(view.read_with(cx, |v, _| v.menu_options_of(&id)).is_none());
    view.update(cx, |v, cx| {
        v.answer_menu(&id, "deadbeef", 1, cx);
    });
    cx.run_until_parked();
    assert!(pane.typed.lock().is_empty());
}

#[gpui::test]
fn key_m_selects_the_session_that_owns_the_menu(cx: &mut TestAppContext) {
    let pane = Arc::new(Pane::default());
    *pane.menu.lock() = Some(menu("Run it?"));
    let (root, cx) = setup(cx, pane);
    let view = inbox(&root, cx);
    let id = local_waiting(&view, cx);
    cx.simulate_keystrokes("m");
    assert_eq!(view.read_with(cx, |v, _| v.selected().map(str::to_owned)), Some(id));
}

#[gpui::test]
fn a_second_menu_in_the_same_card_is_answerable_after_the_first_was_sent(cx: &mut TestAppContext) {
    let pane = Arc::new(Pane::default());
    *pane.menu.lock() = Some(menu("First?"));
    let (root, cx) = setup(cx, pane.clone());
    let view = inbox(&root, cx);
    let id = local_waiting(&view, cx);
    let sig1 = view.read_with(cx, |v, _| v.menu_options_of(&id).expect("options").sig);
    view.update(cx, |v, cx| assert!(v.answer_menu(&id, &sig1, 1, cx)));
    cx.run_until_parked();
    assert_eq!(pane.typed.lock().len(), 1);
    *pane.menu.lock() = Some(menu("Second?"));
    cx.executor().advance_clock(std::time::Duration::from_millis(2000));
    cx.run_until_parked();
    let sig2 = view.read_with(cx, |v, _| v.menu_options_of(&id).expect("options").sig);
    assert_ne!(sig1, sig2);
    view.update(cx, |v, cx| assert!(v.answer_menu(&id, &sig2, 2, cx)));
    cx.run_until_parked();
    assert_eq!(*pane.typed.lock(), ["pty-1:1", "pty-1:2"]);
}

#[gpui::test]
fn a_click_without_options_does_not_start_sending(cx: &mut TestAppContext) {
    let pane = Arc::new(Pane::default());
    let (root, cx) = setup(cx, pane.clone());
    let view = inbox(&root, cx);
    let id = local_waiting(&view, cx);
    view.update(cx, |v, cx| assert!(!v.answer_menu(&id, "deadbeef", 1, cx)));
}

fn reply_field_shown(cx: &mut TestAppContext, pane: Arc<Pane>) -> bool {
    let q = PendingQuestion { id: "q-text".into(), session_id: "t-review".into(), kind: QuestionKind::Question, prompt: "Which file?".into(), detail: None, choices: Vec::new() };
    let (root, cx) = setup_with(cx, pane, Questions::from([("t-review".to_owned(), q)]));
    let view = inbox(&root, cx);
    let id = local_waiting(&view, cx);
    view.read_with(cx, |v, _| v.shows_reply_field(&id))
}

#[gpui::test]
fn the_reply_field_shows_on_a_clear_screen(cx: &mut TestAppContext) {
    assert!(reply_field_shown(cx, Arc::new(Pane::default())));
}

#[gpui::test]
fn the_reply_field_is_hidden_while_the_screen_may_hold_a_menu(cx: &mut TestAppContext) {
    let pane = Arc::new(Pane::default());
    pane.menu_hidden.store(true, std::sync::atomic::Ordering::SeqCst);
    assert!(!reply_field_shown(cx, pane));
}

#[gpui::test]
fn the_reply_field_comes_back_once_the_screen_is_clear_and_is_not_asked_for_while_hidden(cx: &mut TestAppContext) {
    use std::sync::atomic::Ordering::SeqCst;
    let pane = Arc::new(Pane::default());
    pane.menu_hidden.store(true, SeqCst);
    let q = PendingQuestion { id: "q-text".into(), session_id: "t-review".into(), kind: QuestionKind::Question, prompt: "Which file?".into(), detail: None, choices: Vec::new() };
    let (root, cx) = setup_with(cx, pane.clone(), Questions::from([("t-review".to_owned(), q)]));
    let view = inbox(&root, cx);
    let id = local_waiting(&view, cx);
    let wait = |cx: &mut VisualTestContext| {
        cx.executor().advance_clock(std::time::Duration::from_millis(1600));
        cx.run_until_parked();
    };
    root.update_in(cx, |r, window, cx| r.show_page(Page::Workspace, window, cx));
    wait(cx);
    let asked = pane.asks.load(SeqCst);
    wait(cx);
    wait(cx);
    assert_eq!(pane.asks.load(SeqCst), asked);
    root.update_in(cx, |r, window, cx| r.show_page(Page::Inbox, window, cx));
    wait(cx);
    assert!(pane.asks.load(SeqCst) > asked);
    assert!(!view.read_with(cx, |v, _| v.shows_reply_field(&id)));
    pane.menu_hidden.store(false, SeqCst);
    wait(cx);
    assert!(view.read_with(cx, |v, _| v.shows_reply_field(&id)));
}

#[gpui::test]
fn the_text_reply_goes_through_the_view_as_one_submit(cx: &mut TestAppContext) {
    let pane = Arc::new(Pane::default());
    let q = PendingQuestion { id: "q-text".into(), session_id: "t-review".into(), kind: QuestionKind::Question, prompt: "Which file?".into(), detail: None, choices: Vec::new() };
    let (root, cx) = setup_with(cx, pane.clone(), Questions::from([("t-review".to_owned(), q)]));
    let view = inbox(&root, cx);
    let id = local_waiting(&view, cx);
    let field = view.read_with(cx, |v, _| v.reply_field(&id)).expect("reply field");
    field.update(cx, |f, cx| f.set_text("src/main.rs", cx));
    cx.run_until_parked();
    view.update(cx, |v, cx| assert!(v.send_text(&id, cx).is_some()));
    cx.run_until_parked();
    view.update(cx, |v, cx| assert!(v.send_text(&id, cx).is_none()));
    assert_eq!(*pane.typed.lock(), ["submit:t-review:src/main.rs"]);
}
