use super::*;

pub const SEND_KEYS_MAX: usize = 2_000 * 4 + 1;
pub const SUBMIT_DELAY: Duration = Duration::from_millis(crate::workspace::service::pane_life::SUBMIT_DELAY_MS);

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum KeysError {
    Bad,
    Held,
    Gone,
    NotReady,
    Refused,
    Open(String),
}

impl std::fmt::Display for KeysError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            KeysError::Bad => "bad keys",
            KeysError::Held => "screen changed",
            KeysError::Gone => "pane gone",
            KeysError::NotReady => "pane not ready",
            KeysError::Refused => "input refused",
            KeysError::Open(e) => e,
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Typed {
    Sent,
    Held,
    TextOnly,
    Gone,
    Failed,
}

pub type KeysGuard<'a> = &'a (dyn Fn() -> bool + 'a);

pub type KeysRoute<'a> = dyn Fn(&str, &[u8], KeysGuard<'_>) -> Result<(), KeysError> + 'a;

pub struct Typist<'a> {
    pub route: &'a KeysRoute<'a>,
    pub pause: &'a dyn Fn(Duration),
}

impl Typist<'_> {
    pub fn submit(&self, pane: &str, text: &str, ready: KeysGuard<'_>, typed: KeysGuard<'_>) -> Typed {
        match (self.route)(pane, text.as_bytes(), ready) {
            Ok(()) => {}
            Err(KeysError::Held) => return Typed::Held,
            Err(KeysError::Gone) => return Typed::Gone,
            Err(_) => return Typed::Failed,
        }
        (self.pause)(SUBMIT_DELAY);
        match (self.route)(pane, b"\r", typed) {
            Ok(()) => Typed::Sent,
            Err(_) => Typed::TextOnly,
        }
    }
}

pub fn keys_fit(owner: &str, bytes: &[u8]) -> bool {
    !owner.is_empty() && !bytes.is_empty() && bytes.len() <= SEND_KEYS_MAX
}

pub fn is_clear(pane: Option<&BoardPane>) -> bool {
    pane.is_some_and(|p| p.running && p.screen == ScreenAsk::Clear)
}

impl TermHub {
    pub fn screen_clear(&self, owner: &str) -> bool {
        is_clear(self.board().pane_now(owner, wall_ms()).as_ref())
    }

    pub fn screen_ask(&self, owner: &str) -> Option<ScreenAsk> {
        self.board().pane_now(owner, wall_ms()).filter(|p| p.running).map(|p| p.screen)
    }

    pub fn send_keys(&self, owner: &str, bytes: &[u8]) -> Result<(), String> {
        self.send_keys_when(owner, bytes, &|| true).map_err(|e| e.to_string())
    }

    pub fn send_keys_when(&self, owner: &str, bytes: &[u8], guard: KeysGuard<'_>) -> Result<(), KeysError> {
        if !keys_fit(owner, bytes) {
            return Err(KeysError::Bad);
        }
        if let Some(client) = self.board().client(owner) {
            if !guard() {
                return Err(KeysError::Held);
            }
            return if client.input(bytes) { Ok(()) } else { Err(KeysError::Refused) };
        }
        let (tx, rx) = std::sync::mpsc::channel::<Result<(), KeysError>>();
        let tx = Mutex::new(Some(tx));
        let sink: TermSink = Arc::new(move |ev| {
            let done = match ev {
                TermEvent::Ready { .. } => Some(Ok(())),
                TermEvent::Gone => Some(Err(KeysError::Gone)),
                TermEvent::Closed | TermEvent::Error(_) => Some(Err(KeysError::NotReady)),
                _ => None,
            };
            if let Some(out) = done {
                if let Some(tx) = lock(&tx).take() {
                    let _ = tx.send(out);
                }
            }
        });
        let pane = self.open(&TermOpen::Attach { id: owner.to_owned(), view: true }, 80, 24, sink).map_err(KeysError::Open)?;
        let sent = match rx.recv_timeout(KEYS_READY_MAX).unwrap_or(Err(KeysError::NotReady)) {
            Err(e) => Err(e),
            Ok(()) if !guard() => Err(KeysError::Held),
            Ok(()) if pane.input(bytes) => Ok(()),
            Ok(()) => Err(KeysError::Refused),
        };
        pane.detach();
        sent
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::VecDeque;

    fn run(clear: &[bool], fail: Option<KeysError>) -> (Typed, Vec<String>) {
        let log = Mutex::new(Vec::new());
        let reads: Mutex<VecDeque<bool>> = Mutex::new(clear.iter().copied().collect());
        let next = || lock(&reads).pop_front().unwrap_or(false);
        let route: &KeysRoute<'_> = &|pane, bytes, guard| {
            assert!(keys_fit(pane, bytes));
            if let Some(e) = &fail {
                return Err(e.clone());
            }
            if !guard() {
                return Err(KeysError::Held);
            }
            lock(&log).push(format!("{pane}={}", String::from_utf8_lossy(bytes).escape_debug()));
            Ok(())
        };
        let pause = |d: Duration| lock(&log).push(format!("wait {}", d.as_millis()));
        let out = Typist { route, pause: &pause }.submit("p1", "yes", &next, &next);
        let seen = lock(&log).clone();
        (out, seen)
    }

    #[test]
    fn text_then_a_pause_then_a_separate_enter() {
        let (out, log) = run(&[true, true], None);
        assert_eq!(out, Typed::Sent);
        assert_eq!(log, ["p1=yes", "wait 200", "p1=\\r"]);
    }

    #[test]
    fn a_menu_before_the_text_types_nothing_and_one_after_it_holds_enter() {
        assert_eq!(run(&[false], None), (Typed::Held, Vec::new()));
        let (out, log) = run(&[true, false], None);
        assert_eq!(out, Typed::TextOnly);
        assert_eq!(log, ["p1=yes", "wait 200"]);
    }

    #[test]
    fn only_a_gone_pane_is_reported_as_gone() {
        assert_eq!(run(&[true], Some(KeysError::Gone)).0, Typed::Gone);
        for e in [KeysError::Bad, KeysError::NotReady, KeysError::Refused, KeysError::Open("x".into())] {
            assert_eq!(run(&[true], Some(e)).0, Typed::Failed);
        }
    }

    #[test]
    fn the_length_check_takes_2000_characters_of_any_width() {
        assert!(keys_fit("p", "ế".repeat(2_000).as_bytes()));
        assert!(keys_fit("p", format!("{}\r", "\u{1F600}".repeat(2_000)).as_bytes()));
        assert!(!keys_fit("p", "\u{1F600}".repeat(2_001).as_bytes()));
        assert!(!keys_fit("", b"1") && !keys_fit("p", b""));
    }
}
