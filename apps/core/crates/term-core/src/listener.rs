use std::sync::{Arc, Mutex};

use alacritty_terminal::event::{Event, EventListener};

pub const EVENT_QUEUE_MAX: usize = 4096;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Platform {
    Windows,
    Mac,
}

impl Platform {
    pub fn host() -> Self {
        if cfg!(target_os = "macos") {
            Platform::Mac
        } else {
            Platform::Windows
        }
    }

    pub fn answers_queries(self) -> bool {
        matches!(self, Platform::Windows)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ModelEvent {
    Title(Option<String>),
    Bell,
    Clipboard(String),
    PtyWrite(Vec<u8>),
}

#[derive(Clone)]
pub struct Listener {
    platform: Platform,
    queue: Arc<Mutex<Vec<ModelEvent>>>,
}

impl Listener {
    pub fn new(platform: Platform) -> Self {
        Listener { platform, queue: Arc::new(Mutex::new(Vec::new())) }
    }

    pub fn drain(&self) -> Vec<ModelEvent> {
        match self.queue.lock() {
            Ok(mut q) => std::mem::take(&mut *q),
            Err(poisoned) => std::mem::take(&mut *poisoned.into_inner()),
        }
    }

    fn push(&self, ev: ModelEvent) {
        let mut q = match self.queue.lock() {
            Ok(q) => q,
            Err(poisoned) => poisoned.into_inner(),
        };
        if q.len() < EVENT_QUEUE_MAX {
            q.push(ev);
        }
    }
}

impl EventListener for Listener {
    fn send_event(&self, event: Event) {
        match event {
            Event::Title(t) => self.push(ModelEvent::Title(Some(t))),
            Event::ResetTitle => self.push(ModelEvent::Title(None)),
            Event::Bell => self.push(ModelEvent::Bell),
            Event::ClipboardStore(_, text) => self.push(ModelEvent::Clipboard(text)),
            Event::PtyWrite(text) if self.platform.answers_queries() => self.push(ModelEvent::PtyWrite(text.into_bytes())),
            _ => {}
        }
    }
}
