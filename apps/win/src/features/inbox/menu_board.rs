use crate::vm::machines::{LOCAL_ID, SessionRef};
use crate::vm::pane_input::{MenuSeen, PaneInput};
use core_vm::derive::inbox_answer::{ToastOption, menu_sig, toast_options};
use core_vm::menu_queue::{MenuQueue, item_for_answer};
use std::collections::{HashMap, HashSet};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MenuOptions {
    pub sig: String,
    pub question: String,
    pub options: Vec<ToastOption>,
}

pub use crate::vm::pane_input::MenuAnswerOutcome as MenuAnswer;

#[derive(Default)]
pub struct MenuBoard {
    queue: MenuQueue,
    pane_of: HashMap<SessionRef, String>,
}

impl MenuBoard {
    pub fn report(&mut self, session: &SessionRef, seen: Option<MenuSeen>) {
        if session.machine != LOCAL_ID {
            return;
        }
        let old = self.pane_of.get(session).cloned();
        let Some(seen) = seen else {
            if let Some(key) = self.pane_of.remove(session) {
                self.queue.forget(&key);
            }
            return;
        };
        if old.as_deref().is_some_and(|k| k != seen.pane_key) {
            self.queue.forget(old.as_deref().unwrap_or_default());
        }
        self.pane_of.insert(session.clone(), seen.pane_key.clone());
        self.queue.report(&seen.pane_key, Some((seen.menu, seen.question)), seen.since_ms as f64);
    }

    pub fn retain_sessions(&mut self, live: &HashSet<SessionRef>) {
        let gone: Vec<SessionRef> = self.pane_of.keys().filter(|s| !live.contains(*s)).cloned().collect();
        for s in gone {
            if let Some(key) = self.pane_of.remove(&s) {
                self.queue.forget(&key);
            }
        }
    }

    pub fn count(&self) -> usize {
        self.queue.count()
    }

    pub fn has(&self, session: &SessionRef) -> bool {
        self.pane_of.contains_key(session)
    }

    pub fn options(&self, session: &SessionRef) -> Option<MenuOptions> {
        let entry = self.queue.entry_of(self.pane_of.get(session)?)?;
        let options = toast_options(&entry.menu)?;
        Some(MenuOptions { sig: menu_sig(&entry.menu, &entry.question), question: entry.question.clone(), options })
    }

    pub fn next(&self, current: Option<&SessionRef>) -> Option<SessionRef> {
        let at = current.and_then(|c| self.pane_of.get(c)).map(String::as_str);
        let key = self.queue.next(at)?;
        self.pane_of.iter().find(|(_, k)| **k == key).map(|(s, _)| s.clone())
    }
}

pub fn answer_confirmed(input: &dyn PaneInput, session: &SessionRef, sig: &str, index: i64) -> MenuAnswer {
    if session.machine != LOCAL_ID {
        return MenuAnswer::Refused;
    }
    let Some(seen) = input.menu(session) else { return MenuAnswer::Changed };
    if item_for_answer(&seen.menu, &seen.question, sig, index).is_none() {
        return MenuAnswer::Changed;
    }
    input.answer_menu_sig(session, &seen.pane_key, sig, index)
}

#[cfg(test)]
mod tests {
    use super::*;
    use core_vm::derive::inbox_answer::{AnswerMenu, AnswerMenuItem, MenuKind};
    use parking_lot::Mutex;

    pub fn menu(labels: &[&str]) -> AnswerMenu {
        let items = labels.iter().enumerate().map(|(i, l)| AnswerMenuItem { index: i as i64 + 1, label: (*l).into(), row: i as i64, is_other: false, is_submit: false }).collect();
        AnswerMenu { kind: MenuKind::Permission, agent: "claude".into(), items, numbered: true }
    }

    fn seen(key: &str, labels: &[&str], q: &str) -> MenuSeen {
        MenuSeen { pane_key: key.into(), menu: menu(labels), question: q.into(), since_ms: 10 }
    }

    fn local(id: &str) -> SessionRef {
        SessionRef::new(LOCAL_ID, id)
    }

    struct Fake {
        reads: Mutex<std::collections::VecDeque<Option<MenuSeen>>>,
        typed: Mutex<Vec<String>>,
        out: MenuAnswer,
    }

    impl PaneInput for Fake {
        fn answer(&self, t: &SessionRef, key: &str) -> crate::vm::pane_input::AnswerOutcome {
            self.typed.lock().push(format!("raw:{}:{key}", t.id));
            crate::vm::pane_input::AnswerOutcome::Sent
        }
        fn menu(&self, _: &SessionRef) -> Option<MenuSeen> {
            self.reads.lock().pop_front().flatten()
        }
        fn answer_menu_sig(&self, _: &SessionRef, pane_key: &str, sig: &str, index: i64) -> MenuAnswer {
            let now = self.reads.lock().pop_front().flatten();
            match now {
                Some(m) if m.pane_key == pane_key && menu_sig(&m.menu, &m.question) == sig => {
                    self.typed.lock().push(format!("{pane_key}:{index}"));
                    self.out
                }
                Some(_) | None => MenuAnswer::Changed,
            }
        }
    }

    fn fake(reads: Vec<Option<MenuSeen>>, out: MenuAnswer) -> Fake {
        Fake { reads: Mutex::new(reads.into()), typed: Mutex::new(Vec::new()), out }
    }

    #[test]
    fn report_keeps_since_and_forgets_when_the_menu_goes() {
        let mut b = MenuBoard::default();
        b.report(&local("a"), Some(seen("p1", &["Yes", "No"], "Run?")));
        assert_eq!(b.count(), 1);
        assert!(b.has(&local("a")));
        b.report(&local("a"), None);
        assert_eq!(b.count(), 0);
        assert!(!b.has(&local("a")));
    }

    #[test]
    fn remote_sessions_never_enter_the_queue() {
        let mut b = MenuBoard::default();
        b.report(&SessionRef::new("peer", "a"), Some(seen("p1", &["Yes", "No"], "Run?")));
        assert_eq!(b.count(), 0);
        let input = fake(vec![Some(seen("p1", &["Yes", "No"], "Run?"))], MenuAnswer::Sent);
        assert_eq!(answer_confirmed(&input, &SessionRef::new("peer", "a"), "x", 1), MenuAnswer::Refused);
        assert!(input.typed.lock().is_empty());
    }

    #[test]
    fn pane_key_change_and_vanished_sessions_drop_old_entries() {
        let mut b = MenuBoard::default();
        b.report(&local("a"), Some(seen("p1", &["Yes", "No"], "Run?")));
        b.report(&local("a"), Some(seen("p2", &["Yes", "No"], "Run?")));
        assert_eq!(b.count(), 1);
        b.report(&local("b"), Some(seen("p3", &["Yes", "No"], "Q")));
        b.retain_sessions(&HashSet::from([local("b")]));
        assert_eq!(b.count(), 1);
        assert!(!b.has(&local("a")));
    }

    #[test]
    fn next_cycles_in_since_order_and_wraps() {
        let mut b = MenuBoard::default();
        let mut s1 = seen("p1", &["Yes", "No"], "A");
        s1.since_ms = 5;
        let mut s2 = seen("p2", &["Yes", "No"], "B");
        s2.since_ms = 9;
        b.report(&local("a"), Some(s1));
        b.report(&local("b"), Some(s2));
        assert_eq!(b.next(None), Some(local("a")));
        assert_eq!(b.next(Some(&local("a"))), Some(local("b")));
        assert_eq!(b.next(Some(&local("b"))), Some(local("a")));
        assert_eq!(MenuBoard::default().next(None), None);
    }

    #[test]
    fn options_exist_only_for_at_most_three_numbered_answers() {
        let mut b = MenuBoard::default();
        b.report(&local("a"), Some(seen("p1", &["Yes", "No"], "Run?")));
        b.report(&local("b"), Some(seen("p2", &["1", "2", "3", "4"], "Pick")));
        let o = b.options(&local("a")).expect("options");
        assert_eq!(o.options.len(), 2);
        assert_eq!(o.sig.len(), 8);
        assert!(b.options(&local("b")).is_none());
    }

    #[test]
    fn a_click_types_the_key_only_when_the_menu_is_unchanged() {
        let m = seen("p1", &["Yes", "No"], "Run?");
        let sig = menu_sig(&m.menu, &m.question);
        let ok = fake(vec![Some(m.clone()), Some(m.clone())], MenuAnswer::Sent);
        assert_eq!(answer_confirmed(&ok, &local("a"), &sig, 2), MenuAnswer::Sent);
        assert_eq!(*ok.typed.lock(), ["p1:2"]);

        let moved = fake(vec![Some(seen("p1", &["Yes", "No"], "Another question?"))], MenuAnswer::Sent);
        assert_eq!(answer_confirmed(&moved, &local("a"), &sig, 2), MenuAnswer::Changed);
        let gone = fake(vec![None], MenuAnswer::Sent);
        assert_eq!(answer_confirmed(&gone, &local("a"), &sig, 2), MenuAnswer::Changed);
        let no_item = fake(vec![Some(m.clone())], MenuAnswer::Sent);
        assert_eq!(answer_confirmed(&no_item, &local("a"), &sig, 9), MenuAnswer::Changed);
        for f in [&moved, &gone, &no_item] {
            assert!(f.typed.lock().is_empty());
        }
        let stuck = fake(vec![Some(m.clone()), Some(m)], MenuAnswer::Unavailable);
        assert_eq!(answer_confirmed(&stuck, &local("a"), &sig, 1), MenuAnswer::Unavailable);
    }

    #[test]
    fn a_menu_that_changes_between_the_two_reads_types_nothing() {
        let m = seen("p1", &["Yes", "No"], "Run?");
        let sig = menu_sig(&m.menu, &m.question);
        let vanished = fake(vec![Some(m.clone()), None], MenuAnswer::Sent);
        assert_eq!(answer_confirmed(&vanished, &local("a"), &sig, 2), MenuAnswer::Changed);
        let replaced = fake(vec![Some(m.clone()), Some(seen("p1", &["Yes", "No"], "Next question?"))], MenuAnswer::Sent);
        assert_eq!(answer_confirmed(&replaced, &local("a"), &sig, 2), MenuAnswer::Changed);
        let other_pane = fake(vec![Some(m.clone()), Some(seen("p9", &["Yes", "No"], "Run?"))], MenuAnswer::Sent);
        assert_eq!(answer_confirmed(&other_pane, &local("a"), &sig, 2), MenuAnswer::Changed);
        for f in [&vanished, &replaced, &other_pane] {
            assert!(f.typed.lock().is_empty());
        }
    }
}
