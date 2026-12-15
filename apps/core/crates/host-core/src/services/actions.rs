use std::sync::Arc;

use core_prefs::PrefOp;

use super::breaks::{ACTION_DONE, ACTION_OFF, TOAST_ID as BREAK_TOAST};
use super::facts::KEY_BREAK;
use super::toast::ActionSink;
use crate::core::HostCore;

pub fn sink() -> ActionSink {
    Arc::new(handle)
}

pub fn handle(core: &HostCore, toast_id: &str, action_id: &str) {
    match (toast_id, action_id) {
        (BREAK_TOAST, ACTION_OFF) => turn_off_break(core),
        (BREAK_TOAST, ACTION_DONE) => {}
        _ => {}
    }
}

fn turn_off_break(core: &HostCore) {
    let Some(prefs) = core.prefs() else { return };
    if let Err(e) = prefs.apply(&[PrefOp::Set { key: KEY_BREAK.to_owned(), value: "0".to_owned() }]) {
        eprintln!("[host] break off: {e:?}");
    }
}

#[cfg(test)]
mod tests;
