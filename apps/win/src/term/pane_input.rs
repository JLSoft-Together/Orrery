use super::remote::PaneHost;
use crate::vm::machines::{LOCAL_ID, SessionRef};
use crate::vm::pane_input::{AnswerOutcome, PaneInput, PidBook, answer_key_allowed, paste_bytes};
use std::sync::Arc;
use std::time::Duration;

pub const VIEW_WAIT: Duration = Duration::from_secs(3);

pub struct HubPaneInput {
    host: Arc<dyn PaneHost>,
    pids: PidBook,
    wait: Duration,
}

impl HubPaneInput {
    pub fn new(host: Arc<dyn PaneHost>, pids: PidBook) -> HubPaneInput {
        HubPaneInput { host, pids, wait: VIEW_WAIT }
    }

    fn deliver(&self, target: &SessionRef, bytes: &[u8]) -> AnswerOutcome {
        if target.machine != LOCAL_ID {
            return AnswerOutcome::Refused;
        }
        let pids = self.pids.pids(&target.id);
        if pids.is_empty() {
            return AnswerOutcome::Unavailable;
        }
        let Some(owner) = self.host.owner(&pids) else { return AnswerOutcome::Unavailable };
        let Some(pane) = self.host.view(&owner, self.wait) else { return AnswerOutcome::Unavailable };
        let ok = pane.input(bytes);
        pane.close();
        if ok { AnswerOutcome::Sent } else { AnswerOutcome::Unavailable }
    }
}

impl PaneInput for HubPaneInput {
    fn answer(&self, target: &SessionRef, key: &str) -> AnswerOutcome {
        if !answer_key_allowed(key) {
            return AnswerOutcome::Refused;
        }
        self.deliver(target, key.as_bytes())
    }

    fn insert(&self, target: &SessionRef, text: &str) -> AnswerOutcome {
        match paste_bytes(text) {
            Some(bytes) => self.deliver(target, &bytes),
            None => AnswerOutcome::Refused,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::term::remote::PaneOpen;
    use crate::term::session::{RemotePty, TermFeed};
    use crate::vm::dto::Terminal;
    use crate::vm::state::MonitorState;
    use parking_lot::Mutex;

    #[derive(Default)]
    struct Log(Mutex<Vec<String>>);

    struct FakePane(Arc<Log>);

    impl RemotePty for FakePane {
        fn input(&self, data: &[u8]) -> bool {
            self.0.0.lock().push(format!("in:{}", String::from_utf8_lossy(data)));
            true
        }
        fn resize(&self, _: u16, _: u16) {}
        fn close(&self) {
            self.0.0.lock().push("detach".into());
        }
    }

    struct FakeHost {
        log: Arc<Log>,
        ready: bool,
    }

    impl PaneHost for FakeHost {
        fn owner(&self, pids: &[u32]) -> Option<String> {
            pids.contains(&42).then(|| "pane-1".to_owned())
        }
        fn open(&self, _: &PaneOpen, _: u16, _: u16, _: TermFeed) -> Result<Box<dyn RemotePty>, String> {
            Err("no".into())
        }
        fn view(&self, owner: &str, _: Duration) -> Option<Box<dyn RemotePty>> {
            self.log.0.lock().push(format!("view:{owner}"));
            self.ready.then(|| Box::new(FakePane(self.log.clone())) as Box<dyn RemotePty>)
        }
    }

    fn rig(ready: bool) -> (HubPaneInput, Arc<Log>) {
        let log = Arc::new(Log::default());
        let book = PidBook::default();
        let mut state = MonitorState::default();
        state.terminals.push(Terminal { id: "t1".into(), process_id: Some(42), ..Default::default() });
        state.terminals.push(Terminal { id: "t2".into(), process_id: Some(9), ..Default::default() });
        book.sync(&state);
        (HubPaneInput::new(Arc::new(FakeHost { log: log.clone(), ready }), book), log)
    }

    #[test]
    fn answers_attach_as_viewer_type_one_key_then_detach() {
        let (input, log) = rig(true);
        assert_eq!(input.answer(&SessionRef::new(LOCAL_ID, "t1"), "2"), AnswerOutcome::Sent);
        assert_eq!(*log.0.lock(), ["view:pane-1", "in:2", "detach"]);
        assert_eq!(input.answer(&SessionRef::new(LOCAL_ID, "t1"), "2\r"), AnswerOutcome::Refused);
        assert_eq!(input.answer(&SessionRef::new("peer", "t1"), "2"), AnswerOutcome::Refused);
        assert_eq!(input.answer(&SessionRef::new(LOCAL_ID, "t2"), "1"), AnswerOutcome::Unavailable);
        assert_eq!(input.answer(&SessionRef::new(LOCAL_ID, "gone"), "1"), AnswerOutcome::Unavailable);
        assert_eq!(log.0.lock().len(), 3);
    }

    #[test]
    fn notes_paste_without_enter_and_need_a_ready_view() {
        let (input, log) = rig(true);
        assert_eq!(input.insert(&SessionRef::new(LOCAL_ID, "t1"), "look at a.rs\n"), AnswerOutcome::Sent);
        let sent = log.0.lock()[1].clone();
        assert!(sent.starts_with("in:\u{1b}[200~look at a.rs") && sent.ends_with("\u{1b}[201~"));
        assert!(!sent.contains('\r'));
        assert_eq!(input.insert(&SessionRef::new(LOCAL_ID, "t1"), " "), AnswerOutcome::Refused);
        let (late, _) = rig(false);
        assert_eq!(late.answer(&SessionRef::new(LOCAL_ID, "t1"), "1"), AnswerOutcome::Unavailable);
    }
}
