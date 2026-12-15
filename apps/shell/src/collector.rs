use serde_json::Value;
use tauri::{AppHandle, Manager};

use crate::state::Shell;

pub fn stop(app: &AppHandle) -> Value {
    if app.state::<Shell>().stop_serve() {
        crate::power::idle(app);
        crate::attention::clear(app);
    }
    Value::Null
}

pub fn start(app: &AppHandle) -> Value {
    let shell = app.state::<Shell>();
    if shell.stopped.load(std::sync::atomic::Ordering::SeqCst) {
        return Value::Null;
    }
    match shell.start_serve(Some(crate::folder_pick::picker())) {
        Ok(true) => crate::toast::refresh_health(app),
        Ok(false) => {}
        Err(e) => eprintln!("[shell] collector restart failed: {e:?}"),
    }
    Value::Null
}
