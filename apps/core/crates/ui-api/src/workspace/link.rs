use crate::error::{ErrorCode, UiError};
use core_prefs::PrefOp;
use host_core::HostCore;
use serde_json::Value;

pub trait WorkspaceLink {
    fn call(&self, channel: &str, args: Vec<Value>) -> Result<Value, UiError>;
    fn pref(&self, key: &str) -> Option<String>;
    fn set_pref(&self, key: &str, value: &str) -> bool;
}

impl WorkspaceLink for HostCore {
    fn call(&self, channel: &str, args: Vec<Value>) -> Result<Value, UiError> {
        self.call_inside(channel, Value::Array(args)).map_err(|e| {
            if e.starts_with("not ported") {
                UiError::with_detail(ErrorCode::NotFound, channel)
            } else {
                UiError::failed(&e)
            }
        })
    }

    fn pref(&self, key: &str) -> Option<String> {
        self.prefs()?.get(key)
    }

    fn set_pref(&self, key: &str, value: &str) -> bool {
        match self.prefs() {
            Some(p) => p.apply(&[PrefOp::Set { key: key.to_owned(), value: value.to_owned() }]).is_ok(),
            None => false,
        }
    }
}
