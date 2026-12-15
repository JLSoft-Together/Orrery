use crate::os::{RUN_KEY, is_enabled, run_command};

pub fn apply(set: Option<bool>, name: &str) -> Option<bool> {
    let exe = std::env::current_exe().ok()?.to_string_lossy().into_owned();
    let key = windows_registry::CURRENT_USER.create(RUN_KEY).ok()?;
    match set {
        Some(true) => {
            let cmd = run_command(&exe)?;
            key.set_string(name, &cmd).ok()?;
        }
        Some(false) => {
            let _ = key.remove_value(name);
        }
        None => {}
    }
    Some(is_enabled(key.get_string(name).ok().as_deref(), &exe))
}
