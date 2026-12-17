use super::composer::{find_composer, without_composer};
use super::keys::menu_state_key;
use super::parse::{parse_term_menu, TermMenu};
use super::question::menu_question;
use super::screen::Screen;
use super::text::blank;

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
    pub ask_changed: bool,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum ScreenAsk {
    #[default]
    Unread,
    Clear,
    Draft,
    Unsure,
    Menu,
}

pub fn scan_screen(screen: &Screen) -> (ScreenAsk, Option<SeenMenu>) {
    if screen.lines.iter().all(|l| blank(l)) {
        return (ScreenAsk::Unread, None);
    }
    let composer = find_composer(screen);
    let rest = composer.as_ref().and_then(|c| without_composer(screen, c));
    let lines = rest.as_ref().unwrap_or(&screen.lines);
    match parse_term_menu(lines, Some(screen.cursor)) {
        Some(menu) if menu.confident => {
            let question = menu_question(lines, &menu);
            (ScreenAsk::Menu, Some(SeenMenu { menu, question }))
        }
        Some(_) => (ScreenAsk::Unsure, None),
        None => match composer.filter(|_| rest.is_some()) {
            Some(c) if c.is_empty() => (ScreenAsk::Clear, None),
            Some(_) => (ScreenAsk::Draft, None),
            None => (ScreenAsk::Unsure, None),
        },
    }
}

pub fn parse_screen(screen: &Screen) -> Option<SeenMenu> {
    scan_screen(screen).1
}

#[derive(Debug, Default)]
pub struct MenuState {
    menu: Option<TermMenu>,
    seen: Option<SeenMenu>,
    ask: ScreenAsk,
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

    pub fn ask(&self) -> ScreenAsk {
        self.ask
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
                ask_changed: self.apply_ask(ScreenAsk::Unread),
            };
        }
        let screen = read();
        let (ask, found) = scan_screen(&screen);
        let menu_next = if want_bar && screen.at_bottom {
            found.as_ref().map(|s| s.menu.clone())
        } else {
            None
        };
        let seen_changed = self.apply_seen(if watching { found } else { None });
        Tick {
            menu_changed: self.apply(menu_next),
            seen_changed,
            ask_changed: self.apply_ask(ask),
        }
    }

    pub fn detach(&mut self) -> Tick {
        self.deadline = None;
        Tick {
            menu_changed: self.apply(None),
            seen_changed: self.apply_seen(None),
            ask_changed: self.apply_ask(ScreenAsk::Unread),
        }
    }

    pub fn dispose(&mut self) -> Tick {
        let t = self.detach();
        self.disposed = true;
        t
    }

    fn apply_ask(&mut self, next: ScreenAsk) -> bool {
        std::mem::replace(&mut self.ask, next) != next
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
