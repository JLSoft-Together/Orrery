use std::collections::HashMap;
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::Mutex;
use std::time::Duration;

use serde_json::Value;

use crate::sync::lock;
use crate::ui::{HostUi, Target};

pub type Replies = Mutex<HashMap<String, Sender<Value>>>;

#[derive(Default)]
pub struct AskTable {
    replies: Replies,
}

impl AskTable {
    pub fn replies(&self) -> &Replies {
        &self.replies
    }

    pub fn open(&self, id: &str) -> Receiver<Value> {
        let (tx, rx) = mpsc::channel();
        lock(&self.replies).insert(id.to_owned(), tx);
        rx
    }

    pub fn close(&self, id: &str) {
        lock(&self.replies).remove(id);
    }

    pub fn reply(&self, id: &str, value: Value) -> bool {
        match lock(&self.replies).remove(id) {
            Some(tx) => tx.send(value).is_ok(),
            None => false,
        }
    }

    pub fn ask(&self, ui: &dyn HostUi, id: &str, event: &str, payload: Value, timeout: Duration) -> Option<Value> {
        if !ui.has_main() {
            return None;
        }
        let rx = self.open(id);
        ui.emit(Target::Main, event, payload);
        let got = rx.recv_timeout(timeout).ok();
        self.close(id);
        got
    }

    #[cfg(test)]
    fn pending(&self) -> usize {
        lock(&self.replies).len()
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use serde_json::json;

    use super::*;
    use crate::testing::FakeUi;

    #[test]
    fn no_main_page_means_no_ask() {
        let table = AskTable::default();
        let ui = FakeUi::new();
        assert_eq!(table.ask(&ui, "a", "ccm:orrery", json!({}), Duration::from_millis(10)), None);
        assert!(ui.emitted().is_empty());
        assert_eq!(table.pending(), 0);
    }

    #[test]
    fn a_reply_reaches_the_asker_and_the_entry_is_cleared() {
        let table = Arc::new(AskTable::default());
        let ui = Arc::new(FakeUi::new().with_main(true));
        let answer = table.clone();
        let watcher = ui.clone();
        let replier = std::thread::spawn(move || {
            while watcher.emitted().is_empty() {
                std::thread::yield_now();
            }
            answer.reply("a1", json!({ "ok": true }))
        });
        let got = table.ask(ui.as_ref(), "a1", "ccm:orrery", json!({ "id": "a1" }), Duration::from_secs(5));
        assert!(replier.join().unwrap());
        assert_eq!(got, Some(json!({ "ok": true })));
        assert_eq!(ui.emitted(), vec![(Target::Main, "ccm:orrery".to_owned(), json!({ "id": "a1" }))]);
        assert_eq!(table.pending(), 0);
    }

    #[test]
    fn a_silent_page_times_out_and_a_late_reply_is_refused() {
        let table = AskTable::default();
        let ui = FakeUi::new().with_main(false);
        assert_eq!(table.ask(&ui, "focus", "ccm:focus", json!("t1"), Duration::from_millis(20)), None);
        assert_eq!(table.pending(), 0);
        assert!(!table.reply("focus", json!(true)));
    }

    #[test]
    fn open_and_close_cover_many_pages_at_once() {
        let table = AskTable::default();
        let a = table.open("main:1");
        let b = table.open("compact:2");
        assert_eq!(table.pending(), 2);
        assert!(table.reply("main:1", json!(true)));
        assert_eq!(a.recv_timeout(Duration::from_secs(1)).ok(), Some(json!(true)));
        table.close("compact:2");
        assert!(b.recv_timeout(Duration::from_millis(10)).is_err());
        assert_eq!(table.pending(), 0);
    }
}
