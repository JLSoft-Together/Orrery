use super::machines::SessionRef;
use parking_lot::Mutex;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AnswerOutcome {
    Sent,
    Unavailable,
    Refused,
    TextOnly,
    Changed,
    Busy,
    Draft,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ItemKey {
    pub id: String,
    pub stamp: String,
}

#[derive(Clone, PartialEq, Eq)]
pub struct TextAsk {
    pub session: SessionRef,
    pub item: Option<ItemKey>,
    pub text: String,
}

pub const PASTE_START: &[u8] = b"\x1b[200~";
pub const PASTE_END: &[u8] = b"\x1b[201~";

pub fn answer_key_allowed(key: &str) -> bool {
    let mut chars = key.chars();
    matches!((chars.next(), chars.next()), (Some(c), None) if c.is_ascii_alphanumeric())
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MenuItem {
    pub index: u32,
    pub label: String,
}

pub fn item_for_key(items: &[MenuItem], key: &str) -> Option<usize> {
    if !answer_key_allowed(key) {
        return None;
    }
    if let Ok(n) = key.parse::<u32>() {
        return items.iter().position(|i| i.index == n);
    }
    let tag = format!("({})", key.to_ascii_lowercase());
    items.iter().position(|i| i.label.to_ascii_lowercase().contains(&tag))
}

pub fn clean_paste(text: &str) -> String {
    let clean: String = text.replace("\r\n", "\n").chars().filter(|c| *c == '\n' || *c == '\t' || !c.is_control()).collect();
    clean.trim_end().to_owned()
}

pub fn submit_line(text: &str) -> Option<String> {
    Some(core_vm::derive::inbox_answer::clean_answer_text(text)).filter(|t| !t.is_empty())
}

pub fn paste_bytes(text: &str) -> Option<Vec<u8>> {
    let clean = clean_paste(text);
    if clean.trim().is_empty() {
        return None;
    }
    let mut out = PASTE_START.to_vec();
    out.extend_from_slice(clean.as_bytes());
    out.extend_from_slice(PASTE_END);
    Some(out)
}

#[derive(Clone, Default)]
pub struct PidBook(std::sync::Arc<parking_lot::RwLock<std::collections::HashMap<String, Vec<u32>>>>);

impl PidBook {
    pub fn sync(&self, state: &super::state::MonitorState) {
        let next: std::collections::HashMap<String, Vec<u32>> = state.terminals.iter().map(|t| (t.id.clone(), t.pids())).filter(|(_, p)| !p.is_empty()).collect();
        let mut book = self.0.write();
        if *book != next {
            *book = next;
        }
    }

    pub fn pids(&self, id: &str) -> Vec<u32> {
        self.0.read().get(id).cloned().unwrap_or_default()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MenuAnswerOutcome {
    Sent,
    Changed,
    Unavailable,
    Refused,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MenuSeen {
    pub pane_key: String,
    pub menu: core_vm::derive::inbox_answer::AnswerMenu,
    pub question: String,
    pub since_ms: u64,
}

pub trait PaneInput: Send + Sync {
    fn answer(&self, target: &SessionRef, key: &str) -> AnswerOutcome;

    fn insert(&self, _target: &SessionRef, _text: &str) -> AnswerOutcome {
        AnswerOutcome::Unavailable
    }

    fn submit(&self, _ask: &TextAsk) -> AnswerOutcome {
        AnswerOutcome::Unavailable
    }

    fn prompt(&self, _target: &SessionRef, _text: &str) -> AnswerOutcome {
        AnswerOutcome::Unavailable
    }

    fn text_ready(&self, _target: &SessionRef) -> bool {
        false
    }

    fn menu(&self, _target: &SessionRef) -> Option<MenuSeen> {
        None
    }

    fn answer_menu_sig(&self, _target: &SessionRef, _pane_key: &str, _sig: &str, _index: i64) -> MenuAnswerOutcome {
        MenuAnswerOutcome::Unavailable
    }
}

pub struct UnavailablePaneInput;

impl PaneInput for UnavailablePaneInput {
    fn answer(&self, _: &SessionRef, _: &str) -> AnswerOutcome {
        AnswerOutcome::Unavailable
    }
}

#[derive(Default)]
pub struct DevPaneInput {
    sent: Mutex<Vec<String>>,
}

impl DevPaneInput {
    pub fn sent(&self) -> Vec<String> {
        self.sent.lock().clone()
    }
}

impl PaneInput for DevPaneInput {
    fn answer(&self, target: &SessionRef, key: &str) -> AnswerOutcome {
        let line = format!("{}/{}={key}", target.machine, target.id);
        eprintln!("orrery-win: pane-input (dev stub) {line}");
        self.sent.lock().push(line);
        AnswerOutcome::Sent
    }

    fn insert(&self, target: &SessionRef, text: &str) -> AnswerOutcome {
        eprintln!("orrery-win: pane-input insert (dev stub) {}/{} {} chars", target.machine, target.id, text.chars().count());
        self.sent.lock().push(format!("{}/{}+{text}", target.machine, target.id));
        AnswerOutcome::Sent
    }

    fn text_ready(&self, _: &SessionRef) -> bool {
        true
    }

    fn prompt(&self, target: &SessionRef, text: &str) -> AnswerOutcome {
        self.sent.lock().push(format!("{}/{}>{text}", target.machine, target.id));
        AnswerOutcome::Sent
    }

    fn submit(&self, ask: &TextAsk) -> AnswerOutcome {
        let (target, text) = (&ask.session, ask.text.as_str());
        match submit_line(text) {
            Some(_) => {
                eprintln!("orrery-win: pane-input submit (dev stub) {}/{} {} chars", target.machine, target.id, text.chars().count());
                self.sent.lock().push(format!("{}/{}!{text}", target.machine, target.id));
                AnswerOutcome::Sent
            }
            None => AnswerOutcome::Refused,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn menu_keys_map_to_item_positions() {
        let items = vec![
            MenuItem { index: 1, label: "Yes, proceed (y)".into() },
            MenuItem { index: 2, label: "Yes, and don't ask again (p)".into() },
            MenuItem { index: 3, label: "No (esc)".into() },
        ];
        assert_eq!(item_for_key(&items, "2"), Some(1));
        assert_eq!(item_for_key(&items, "3"), Some(2));
        assert_eq!(item_for_key(&items, "9"), None);
        assert_eq!(item_for_key(&items, "y"), Some(0));
        assert_eq!(item_for_key(&items, "P"), Some(1));
        assert_eq!(item_for_key(&items, "q"), None);
        assert_eq!(item_for_key(&items, "12"), None);
        assert_eq!(item_for_key(&items, "\r"), None);
        assert_eq!(item_for_key(&[], "1"), None);
    }

    #[test]
    fn dev_stub_records_and_unavailable_refuses() {
        let dev = DevPaneInput::default();
        assert_eq!(dev.answer(&SessionRef::new("local", "t1"), "2"), AnswerOutcome::Sent);
        assert_eq!(dev.sent(), ["local/t1=2"]);
        assert_eq!(dev.insert(&SessionRef::new("local", "t1"), "note"), AnswerOutcome::Sent);
        assert_eq!(dev.sent()[1], "local/t1+note");
        assert_eq!(UnavailablePaneInput.insert(&SessionRef::new("local", "t1"), "x"), AnswerOutcome::Unavailable);
        assert_eq!(UnavailablePaneInput.answer(&SessionRef::new("local", "t1"), "1"), AnswerOutcome::Unavailable);
    }

    #[test]
    fn keys_and_paste_are_safe() {
        assert!(answer_key_allowed("1") && answer_key_allowed("y") && answer_key_allowed("Z"));
        assert!(!answer_key_allowed("") && !answer_key_allowed("12") && !answer_key_allowed("\r") && !answer_key_allowed("é") && !answer_key_allowed("\x1b"));
        assert_eq!(clean_paste("a\r\nb\x1b[31m\x07c\td"), "a\nb[31mc\td");
        let bytes = paste_bytes("fix this\n").unwrap_or_default();
        assert!(bytes.starts_with(PASTE_START) && bytes.ends_with(PASTE_END));
        assert!(bytes.ends_with(b"fix this\x1b[201~"));
        assert!(!bytes.ends_with(b"\r") && !bytes.contains(&b'\r'));
        assert!(paste_bytes("  \n").is_none());
    }

    #[test]
    fn pid_book_follows_state() {
        use crate::vm::dto::Terminal;
        let book = PidBook::default();
        let mut state = crate::vm::state::MonitorState::default();
        state.terminals.push(Terminal { id: "t1".into(), process_id: Some(42), parent_process_id: Some(7), ..Default::default() });
        state.terminals.push(Terminal { id: "t2".into(), ..Default::default() });
        book.sync(&state);
        assert_eq!(book.pids("t1"), [42, 7]);
        assert!(book.pids("t2").is_empty());
        state.terminals.clear();
        book.sync(&state);
        assert!(book.pids("t1").is_empty());
    }
}
