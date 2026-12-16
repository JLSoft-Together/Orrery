use std::collections::HashSet;
use std::sync::{Arc, RwLock};

#[uniffi::export(with_foreign)]
pub trait ChannelEventCallback: Send + Sync {
    fn on_event(&self, name: String, payload_json: String);
}

struct Slot {
    names: HashSet<String>,
    cb: Arc<dyn ChannelEventCallback>,
}

#[derive(Default)]
pub struct EventTap {
    slot: RwLock<Option<Slot>>,
}

impl EventTap {
    pub fn set(&self, names: Vec<String>, cb: Arc<dyn ChannelEventCallback>) {
        let names = names.into_iter().collect();
        *self.slot.write().unwrap_or_else(|e| e.into_inner()) = Some(Slot { names, cb });
    }

    pub fn clear(&self) {
        *self.slot.write().unwrap_or_else(|e| e.into_inner()) = None;
    }

    pub fn forward(&self, event: &str, payload_json: &str) {
        let cb = {
            let guard = self.slot.read().unwrap_or_else(|e| e.into_inner());
            match guard.as_ref() {
                Some(s) if s.names.contains(event) => s.cb.clone(),
                _ => return,
            }
        };
        cb.on_event(event.to_owned(), payload_json.to_owned());
    }
}
