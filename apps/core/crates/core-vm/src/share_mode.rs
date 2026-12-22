use crate::text::{mask_shared, MASK};

pub const SHARE_KEY: &str = "ccm.shareMode";
pub const SHARE_KEY_WIN: &str = "Ctrl+Alt+H";
pub const SHARE_KEY_MAC: &str = "⌃⌥H";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StoreWrite {
    Set(&'static str),
    Remove,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ShareMode {
    on: bool,
}

impl ShareMode {
    pub fn from_stored(value: Option<&str>) -> ShareMode {
        ShareMode { on: value == Some("1") }
    }

    pub fn on(&self) -> bool {
        self.on
    }

    pub fn set(&mut self, on: bool) -> Option<StoreWrite> {
        if self.on == on {
            return None;
        }
        self.on = on;
        Some(if on { StoreWrite::Set("1") } else { StoreWrite::Remove })
    }

    pub fn toggle(&mut self) -> Option<StoreWrite> {
        self.set(!self.on)
    }

    pub fn shown(&self, text: &str) -> String {
        if self.on {
            mask_shared(text)
        } else {
            text.to_string()
        }
    }

    pub fn shown_opt(&self, text: Option<&str>) -> Option<String> {
        text.map(|t| self.shown(t))
    }

    pub fn shown_name(&self, text: &str) -> String {
        if self.on {
            MASK.to_string()
        } else {
            text.to_string()
        }
    }

    pub fn root_attr(&self) -> Option<&'static str> {
        self.on.then_some("on")
    }
}
