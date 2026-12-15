use std::sync::atomic::Ordering;

use serde_json::Value;

use crate::core::HostCore;

pub fn stop(core: &HostCore) -> Value {
    if core.stop_serve() {
        crate::power::idle(core);
        crate::attention::clear(core);
    }
    Value::Null
}

pub fn start(core: &HostCore) -> Value {
    if core.stopped.load(Ordering::SeqCst) {
        return Value::Null;
    }
    let bridge = core.bridge();
    match core.start_serve(bridge.picker()) {
        Ok(true) => crate::toast::refresh_health(core),
        Ok(false) => {}
        Err(e) => eprintln!("[shell] collector restart failed: {e:?}"),
    }
    Value::Null
}
