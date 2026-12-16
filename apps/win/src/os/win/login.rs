#[cfg(feature = "host")]
pub fn apply(set: Option<bool>, name: &str) -> Option<bool> {
    use host_core::autostart::{State, win_io};
    let exe = std::env::current_exe().ok()?.to_string_lossy().into_owned();
    let result = match set {
        Some(true) => win_io::enable(&win_io::KEYS, name, &exe),
        Some(false) => win_io::disable(&win_io::KEYS, name),
        None => Ok(()),
    };
    if let Err(e) = result {
        eprintln!("orrery-win: login item: {e}");
    }
    win_io::state(&win_io::KEYS, name, &exe).ok().map(|s| s == State::On)
}

#[cfg(not(feature = "host"))]
pub fn apply(set: Option<bool>, name: &str) -> Option<bool> {
    use crate::os::{RUN_KEY, is_enabled, run_command};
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
