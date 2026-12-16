use crate::os::tray_menu::TrayView;
use crate::vm::notify::{Notification, Notifier};
use serde_json::Value;
use std::collections::VecDeque;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, MutexGuard};

const LOG_KEEP: usize = 2000;

#[derive(Clone, Debug, PartialEq)]
pub struct NotifyEntry {
    pub seq: u64,
    pub kind: &'static str,
    pub title: String,
    pub body: String,
    pub security: bool,
}

#[derive(Default)]
struct State {
    tray: Option<TrayView>,
    badge: usize,
    answers: VecDeque<(String, Value)>,
    notices: Vec<NotifyEntry>,
    seq: u64,
}

fn state() -> MutexGuard<'static, State> {
    static S: Mutex<State> = Mutex::new(State {
        tray: None,
        badge: 0,
        answers: VecDeque::new(),
        notices: Vec::new(),
        seq: 0,
    });
    S.lock().unwrap_or_else(|e| e.into_inner())
}

pub fn tray_applied(view: &TrayView) {
    state().tray = Some(view.clone());
}

pub fn tray() -> Option<TrayView> {
    state().tray.clone()
}

pub fn badge_set(count: usize) {
    state().badge = count;
}

pub fn badge() -> usize {
    state().badge
}

pub fn push_answer(dialog: &str, value: Value) {
    state().answers.push_back((dialog.to_owned(), value));
}

pub fn pending_answers() -> usize {
    state().answers.len()
}

fn take_answer(title: &str) -> Option<Value> {
    let mut s = state();
    let at = s.answers.iter().position(|(d, _)| d == "*" || title.contains(d.as_str()))?;
    s.answers.remove(at).map(|(_, v)| v)
}

pub fn confirm_index(value: &Value, buttons: usize, cancel: usize) -> Option<usize> {
    match value {
        Value::Number(n) => n.as_u64().map(|i| i as usize).filter(|i| *i < buttons.max(1)),
        Value::String(s) if s == "ok" => Some(0),
        Value::String(s) if s == "cancel" => Some(cancel),
        _ => None,
    }
}

pub fn answer_confirm(title: &str, buttons: usize, cancel: usize) -> Option<usize> {
    let v = take_answer(title)?;
    Some(confirm_index(&v, buttons, cancel).unwrap_or(cancel))
}

pub fn paths_of(value: &Value) -> Vec<PathBuf> {
    match value {
        Value::String(s) => vec![PathBuf::from(s)],
        Value::Array(a) => a.iter().filter_map(Value::as_str).map(PathBuf::from).collect(),
        _ => Vec::new(),
    }
}

pub fn answer_paths(title: &str) -> Option<Vec<PathBuf>> {
    take_answer(title).map(|v| paths_of(&v))
}

pub fn record_notice(n: &Notification) {
    let mut s = state();
    s.seq += 1;
    let seq = s.seq;
    s.notices.push(NotifyEntry { seq, kind: if n.security { "security" } else { "notification" }, title: n.title.clone(), body: n.body.clone(), security: n.security });
    if s.notices.len() > LOG_KEEP {
        s.notices.remove(0);
    }
}

pub fn notices_since(since: u64) -> Vec<NotifyEntry> {
    state().notices.iter().filter(|e| e.seq > since).cloned().collect()
}

struct Recording(Arc<dyn Notifier>);

impl Notifier for Recording {
    fn post(&self, n: &Notification) {
        record_notice(n);
        self.0.post(n);
    }

    fn withdraw(&self, id: &str, thread: &str) {
        self.0.withdraw(id, thread);
    }
}

pub fn wrap_notifier(inner: Arc<dyn Notifier>) -> Arc<dyn Notifier> {
    Arc::new(Recording(inner))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn confirm_values_map_to_button_index() {
        assert_eq!(confirm_index(&json!("ok"), 2, 1), Some(0));
        assert_eq!(confirm_index(&json!("cancel"), 2, 1), Some(1));
        assert_eq!(confirm_index(&json!(1), 2, 1), Some(1));
        assert_eq!(confirm_index(&json!(5), 2, 1), None);
        assert_eq!(confirm_index(&json!(null), 2, 1), None);
    }

    #[test]
    fn paths_accept_string_or_list() {
        assert_eq!(paths_of(&json!("/a")), vec![PathBuf::from("/a")]);
        assert_eq!(paths_of(&json!(["/a", "/b"])), vec![PathBuf::from("/a"), PathBuf::from("/b")]);
        assert!(paths_of(&json!(3)).is_empty());
    }

    #[test]
    fn answers_are_consumed_once_by_title_or_wildcard() {
        push_answer("Quit now", json!("ok"));
        push_answer("*", json!("cancel"));
        assert_eq!(answer_confirm("Quit now?", 2, 1), Some(0));
        assert_eq!(answer_confirm("Other", 2, 1), Some(1));
        assert_eq!(answer_confirm("Other", 2, 1), None);
    }
}
