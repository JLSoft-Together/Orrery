use super::keys::menu_state_key;
use super::parse::{parse_term_menu, TermMenu};
use super::question::menu_question;
use super::screen::Screen;

pub const MENU_THROTTLE_MS: u64 = 100;
pub const HIDDEN_MENU_THROTTLE_MS: u64 = 1000;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SeenMenu {
    pub menu: TermMenu,
    pub question: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Gate {
    pub enabled: bool,
    pub observe: bool,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Tick {
    pub menu_changed: bool,
    pub seen_changed: bool,
}

pub fn parse_screen(screen: &Screen) -> Option<SeenMenu> {
    let found = parse_term_menu(&screen.lines, Some(screen.cursor))?;
    if !found.confident {
        return None;
    }
    let question = menu_question(&screen.lines, &found);
    Some(SeenMenu {
        menu: found,
        question,
    })
}

#[derive(Debug, Default)]
pub struct MenuState {
    menu: Option<TermMenu>,
    seen: Option<SeenMenu>,
    shown_key: String,
    seen_key: String,
    deadline: Option<u64>,
    disposed: bool,
}

impl MenuState {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn menu(&self) -> Option<&TermMenu> {
        self.menu.as_ref()
    }

    pub fn seen(&self) -> Option<&SeenMenu> {
        self.seen.as_ref()
    }

    pub fn deadline(&self) -> Option<u64> {
        self.deadline
    }

    pub fn disposed(&self) -> bool {
        self.disposed
    }

    pub fn schedule(&mut self, now: u64, interval_ms: u64) {
        if self.disposed || self.deadline.is_some() {
            return;
        }
        self.deadline = Some(now + interval_ms);
    }

    pub fn due(&self, now: u64) -> bool {
        self.deadline.is_some_and(|d| now >= d)
    }

    pub fn poll(&mut self, now: u64, gate: Gate, read: impl FnOnce() -> Screen) -> Option<Tick> {
        if !self.due(now) {
            return None;
        }
        self.deadline = None;
        Some(self.tick(gate, read))
    }

    pub fn refresh(&mut self, gate: Gate, read: impl FnOnce() -> Screen) -> Tick {
        self.deadline = None;
        self.tick(gate, read)
    }

    pub fn tick(&mut self, gate: Gate, read: impl FnOnce() -> Screen) -> Tick {
        let watching = !self.disposed && gate.observe;
        let want_bar = !self.disposed && gate.enabled;
        if !watching && !want_bar {
            return Tick {
                menu_changed: self.apply(None),
                seen_changed: self.apply_seen(None),
            };
        }
        let screen = read();
        let found = parse_screen(&screen);
        let menu_next = if want_bar && screen.at_bottom {
            found.as_ref().map(|s| s.menu.clone())
        } else {
            None
        };
        let seen_changed = self.apply_seen(if watching { found } else { None });
        Tick {
            menu_changed: self.apply(menu_next),
            seen_changed,
        }
    }

    pub fn detach(&mut self) -> Tick {
        self.deadline = None;
        Tick {
            menu_changed: self.apply(None),
            seen_changed: self.apply_seen(None),
        }
    }

    pub fn dispose(&mut self) -> Tick {
        let t = self.detach();
        self.disposed = true;
        t
    }

    fn apply(&mut self, next: Option<TermMenu>) -> bool {
        let key = next.as_ref().map(menu_state_key).unwrap_or_default();
        if key == self.shown_key {
            return false;
        }
        self.shown_key = key;
        self.menu = next;
        true
    }

    fn apply_seen(&mut self, next: Option<SeenMenu>) -> bool {
        let key = next
            .as_ref()
            .map(|s| format!("{}|{}", menu_state_key(&s.menu), s.question))
            .unwrap_or_default();
        if key == self.seen_key {
            return false;
        }
        self.seen_key = key;
        self.seen = next;
        true
    }
}
