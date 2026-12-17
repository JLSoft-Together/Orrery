use super::remote::PaneHost;
use crate::vm::machines::{LOCAL_ID, SessionRef};
use crate::vm::pane_input::{AnswerOutcome, MenuAnswerOutcome, MenuSeen, PaneInput, PidBook, answer_key_allowed, item_for_key, paste_bytes, submit_bytes};
use std::sync::Arc;

pub struct HubPaneInput {
    host: Arc<dyn PaneHost>,
    pids: PidBook,
}

impl HubPaneInput {
    pub fn new(host: Arc<dyn PaneHost>, pids: PidBook) -> HubPaneInput {
        HubPaneInput { host, pids }
    }

    fn owner_of(&self, target: &SessionRef) -> Result<String, AnswerOutcome> {
        if target.machine != LOCAL_ID {
            return Err(AnswerOutcome::Refused);
        }
        let pids = self.pids.pids(&target.id);
        if pids.is_empty() {
            return Err(AnswerOutcome::Unavailable);
        }
        self.host.owner(&pids).ok_or(AnswerOutcome::Unavailable)
    }

    fn deliver(&self, target: &SessionRef, bytes: &[u8]) -> AnswerOutcome {
        match self.owner_of(target) {
            Ok(owner) if self.host.send_keys(&owner, bytes) => AnswerOutcome::Sent,
            Ok(_) => AnswerOutcome::Unavailable,
            Err(out) => out,
        }
    }

    fn choose(&self, target: &SessionRef, key: &str) -> AnswerOutcome {
        let owner = match self.owner_of(target) {
            Ok(o) => o,
            Err(out) => return out,
        };
        let Some(items) = self.host.menu_items(&owner) else {
            return if self.host.send_keys(&owner, key.as_bytes()) { AnswerOutcome::Sent } else { AnswerOutcome::Unavailable };
        };
        match item_for_key(&items, key) {
            Some(i) if self.host.answer_menu(&owner, i) => AnswerOutcome::Sent,
            Some(_) => AnswerOutcome::Unavailable,
            None => AnswerOutcome::Refused,
        }
    }
}

impl PaneInput for HubPaneInput {
    fn answer(&self, target: &SessionRef, key: &str) -> AnswerOutcome {
        if !answer_key_allowed(key) {
            return AnswerOutcome::Refused;
        }
        self.choose(target, key)
    }

    fn insert(&self, target: &SessionRef, text: &str) -> AnswerOutcome {
        match paste_bytes(text) {
            Some(bytes) => self.deliver(target, &bytes),
            None => AnswerOutcome::Refused,
        }
    }

    fn submit(&self, target: &SessionRef, text: &str) -> AnswerOutcome {
        let Some(bytes) = submit_bytes(text) else { return AnswerOutcome::Refused };
        let owner = match self.owner_of(target) {
            Ok(o) => o,
            Err(out) => return out,
        };
        if self.host.menu_seen(&owner).is_some() {
            return AnswerOutcome::Refused;
        }
        if self.host.send_keys(&owner, &bytes) { AnswerOutcome::Sent } else { AnswerOutcome::Unavailable }
    }

    fn answer_menu_sig(&self, target: &SessionRef, pane_key: &str, sig: &str, index: i64) -> MenuAnswerOutcome {
        if target.machine != LOCAL_ID {
            return MenuAnswerOutcome::Refused;
        }
        match self.owner_of(target) {
            Ok(owner) if owner == pane_key => self.host.answer_menu_sig(pane_key, sig, index),
            Ok(_) => MenuAnswerOutcome::Changed,
            Err(_) => MenuAnswerOutcome::Unavailable,
        }
    }

    fn menu(&self, target: &SessionRef) -> Option<MenuSeen> {
        let owner = self.owner_of(target).ok()?;
        self.host.menu_seen(&owner)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::term::remote::PaneOpen;
    use crate::vm::pane_input::MenuItem;
    use crate::term::session::{RemotePty, TermFeed};
    use crate::vm::dto::Terminal;
    use crate::vm::state::MonitorState;
    use parking_lot::Mutex;

    #[derive(Default)]
    struct Log(Mutex<Vec<String>>);

    struct FakeHost {
        log: Arc<Log>,
        ready: bool,
        menu: Option<Vec<MenuItem>>,
        seen: Mutex<std::collections::VecDeque<Option<MenuSeen>>>,
    }

    impl PaneHost for FakeHost {
        fn owner(&self, pids: &[u32]) -> Option<String> {
            pids.contains(&42).then(|| "pane-1".to_owned())
        }
        fn open(&self, _: &PaneOpen, _: u16, _: u16, _: TermFeed) -> Result<Box<dyn RemotePty>, String> {
            Err("no".into())
        }
        fn menu_items(&self, _: &str) -> Option<Vec<MenuItem>> {
            self.menu.clone()
        }
        fn menu_seen(&self, _: &str) -> Option<MenuSeen> {
            self.seen.lock().pop_front().flatten()
        }
        fn answer_menu_sig(&self, pane_key: &str, sig: &str, index: i64) -> MenuAnswerOutcome {
            match self.seen.lock().pop_front().flatten() {
                Some(m) if core_vm::derive::inbox_answer::menu_sig(&m.menu, &m.question) == sig => {
                    self.log.0.lock().push(format!("sig:{pane_key}:{index}"));
                    MenuAnswerOutcome::Sent
                }
                _ => MenuAnswerOutcome::Changed,
            }
        }
        fn answer_menu(&self, owner: &str, item: usize) -> bool {
            self.log.0.lock().push(format!("menu:{owner}:{item}"));
            self.ready
        }
        fn send_keys(&self, owner: &str, bytes: &[u8]) -> bool {
            self.log.0.lock().push(format!("keys:{owner}"));
            self.log.0.lock().push(format!("in:{}", String::from_utf8_lossy(bytes)));
            self.ready
        }
    }

    fn rig(ready: bool) -> (HubPaneInput, Arc<Log>) {
        rig_menu(ready, None)
    }

    fn rig_menu(ready: bool, menu: Option<Vec<MenuItem>>) -> (HubPaneInput, Arc<Log>) {
        let log = Arc::new(Log::default());
        let book = PidBook::default();
        let mut state = MonitorState::default();
        state.terminals.push(Terminal { id: "t1".into(), process_id: Some(42), ..Default::default() });
        state.terminals.push(Terminal { id: "t2".into(), process_id: Some(9), ..Default::default() });
        book.sync(&state);
        (HubPaneInput::new(Arc::new(FakeHost { log: log.clone(), ready, menu, seen: Default::default() }), book), log)
    }

    fn seen_menu(q: &str) -> MenuSeen {
        use core_vm::derive::inbox_answer::{AnswerMenu, AnswerMenuItem, MenuKind};
        let items = ["Yes", "No"].iter().enumerate().map(|(i, l)| AnswerMenuItem { index: i as i64 + 1, label: (*l).into(), row: i as i64, is_other: false, is_submit: false }).collect();
        MenuSeen { pane_key: "pane-1".into(), menu: AnswerMenu { kind: MenuKind::Permission, agent: "claude".into(), items, numbered: true }, question: q.into(), since_ms: 1 }
    }

    fn rig_seen(reads: Vec<Option<MenuSeen>>) -> (HubPaneInput, Arc<Log>) {
        let log = Arc::new(Log::default());
        let book = PidBook::default();
        let mut state = MonitorState::default();
        state.terminals.push(Terminal { id: "t1".into(), process_id: Some(42), ..Default::default() });
        book.sync(&state);
        (HubPaneInput::new(Arc::new(FakeHost { log: log.clone(), ready: true, menu: None, seen: Mutex::new(reads.into()) }), book), log)
    }

    #[test]
    fn menu_answer_is_atomic_and_never_falls_back_to_raw_keys() {
        use core_vm::derive::inbox_answer::menu_sig;
        let t = SessionRef::new(LOCAL_ID, "t1");
        let m = seen_menu("Run?");
        let sig = menu_sig(&m.menu, &m.question);
        let (ok, log) = rig_seen(vec![Some(m.clone())]);
        assert_eq!(ok.answer_menu_sig(&t, "pane-1", &sig, 2), MenuAnswerOutcome::Sent);
        assert_eq!(*log.0.lock(), ["sig:pane-1:2"]);
        for second in [None, Some(seen_menu("Another?"))] {
            let (input, log) = rig_seen(vec![second]);
            assert_eq!(input.answer_menu_sig(&t, "pane-1", &sig, 2), MenuAnswerOutcome::Changed);
            assert!(log.0.lock().is_empty());
        }
        let (other, log) = rig_seen(vec![Some(m.clone())]);
        assert_eq!(other.answer_menu_sig(&t, "pane-9", &sig, 2), MenuAnswerOutcome::Changed);
        assert_eq!(other.answer_menu_sig(&SessionRef::new("peer", "t1"), "pane-1", &sig, 2), MenuAnswerOutcome::Refused);
        assert_eq!(other.answer_menu_sig(&SessionRef::new(LOCAL_ID, "gone"), "pane-1", &sig, 2), MenuAnswerOutcome::Unavailable);
        assert!(log.0.lock().is_empty());
    }

    #[test]
    fn submit_is_refused_while_a_menu_is_on_screen() {
        let t = SessionRef::new(LOCAL_ID, "t1");
        let (input, log) = rig_seen(vec![Some(seen_menu("Run?"))]);
        assert_eq!(input.submit(&t, "yes"), AnswerOutcome::Refused);
        assert!(log.0.lock().is_empty());
        let (clear, log) = rig_seen(vec![None]);
        assert_eq!(clear.submit(&t, "yes"), AnswerOutcome::Sent);
        assert_eq!(log.0.lock().len(), 2);
    }

    #[test]
    fn answers_type_one_key_through_send_keys() {
        let (input, log) = rig(true);
        assert_eq!(input.answer(&SessionRef::new(LOCAL_ID, "t1"), "2"), AnswerOutcome::Sent);
        assert_eq!(*log.0.lock(), ["keys:pane-1", "in:2"]);
        assert_eq!(input.answer(&SessionRef::new(LOCAL_ID, "t1"), "2\r"), AnswerOutcome::Refused);
        assert_eq!(input.answer(&SessionRef::new("peer", "t1"), "2"), AnswerOutcome::Refused);
        assert_eq!(input.answer(&SessionRef::new(LOCAL_ID, "t2"), "1"), AnswerOutcome::Unavailable);
        assert_eq!(input.answer(&SessionRef::new(LOCAL_ID, "gone"), "1"), AnswerOutcome::Unavailable);
        assert_eq!(log.0.lock().len(), 2);
    }

    #[test]
    fn notes_paste_without_enter_and_need_a_ready_pane() {
        let (input, log) = rig(true);
        assert_eq!(input.insert(&SessionRef::new(LOCAL_ID, "t1"), "look at a.rs\n"), AnswerOutcome::Sent);
        let sent = log.0.lock()[1].clone();
        assert!(sent.starts_with("in:\u{1b}[200~look at a.rs") && sent.ends_with("\u{1b}[201~"));
        assert!(!sent.contains('\r'));
        assert_eq!(input.insert(&SessionRef::new(LOCAL_ID, "t1"), " "), AnswerOutcome::Refused);
        let (late, _) = rig(false);
        assert_eq!(late.answer(&SessionRef::new(LOCAL_ID, "t1"), "1"), AnswerOutcome::Unavailable);
    }

    #[test]
    fn submit_types_clean_text_with_enter_for_a_local_ready_pane_only() {
        let (input, log) = rig(true);
        let t = SessionRef::new(LOCAL_ID, "t1");
        assert_eq!(input.submit(&t, "yes\x07 please\n"), AnswerOutcome::Sent);
        assert_eq!(*log.0.lock(), ["keys:pane-1", "in:yes please\r"]);
        assert_eq!(input.submit(&t, "  \n"), AnswerOutcome::Refused);
        assert_eq!(input.submit(&SessionRef::new("peer", "t1"), "x"), AnswerOutcome::Refused);
        assert_eq!(input.submit(&SessionRef::new(LOCAL_ID, "gone"), "x"), AnswerOutcome::Unavailable);
        assert_eq!(log.0.lock().len(), 2);
        let (late, _) = rig(false);
        assert_eq!(late.submit(&t, "x"), AnswerOutcome::Unavailable);
    }

    #[test]
    fn a_menu_on_screen_is_answered_by_item_not_by_typing() {
        let items = vec![MenuItem { index: 1, label: "Yes".into() }, MenuItem { index: 2, label: "No".into() }];
        let (input, log) = rig_menu(true, Some(items.clone()));
        let t = SessionRef::new(LOCAL_ID, "t1");
        assert_eq!(input.answer(&t, "2"), AnswerOutcome::Sent);
        assert_eq!(*log.0.lock(), ["menu:pane-1:1"]);
        assert_eq!(input.answer(&t, "7"), AnswerOutcome::Refused);
        assert_eq!(log.0.lock().len(), 1);
        let (stuck, log) = rig_menu(false, Some(items));
        assert_eq!(stuck.answer(&t, "1"), AnswerOutcome::Unavailable);
        assert_eq!(*log.0.lock(), ["menu:pane-1:0"]);
        let (plain, log) = rig_menu(true, None);
        assert_eq!(plain.answer(&t, "1"), AnswerOutcome::Sent);
        assert_eq!(log.0.lock()[0], "keys:pane-1");
    }
}
