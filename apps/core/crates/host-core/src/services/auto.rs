use std::sync::Arc;

use serde_json::Value;

use crate::core::HostCore;

pub const UPDATE_CHANNEL: &str = "desk:update-start";

pub fn start_remote(core: &Arc<HostCore>) -> bool {
    if core.remote().is_some() {
        return false;
    }
    crate::remote::host::install(core);
    let weak = Arc::downgrade(core);
    core.before_stop(move || {
        if let Some(core) = weak.upgrade() {
            crate::remote::host::shutdown(&core);
        }
    });
    core.remote().is_some()
}

pub fn start_update(core: &Arc<HostCore>) -> bool {
    let weak = Arc::downgrade(core);
    let spawned = std::thread::Builder::new().name("update-start".into()).spawn(move || {
        let Some(core) = weak.upgrade() else { return };
        if let Err(e) = core.call_inside(UPDATE_CHANNEL, Value::Null) {
            eprintln!("[host] update start: {e}");
        }
    });
    spawned.is_ok()
}

#[cfg(test)]
mod tests;
