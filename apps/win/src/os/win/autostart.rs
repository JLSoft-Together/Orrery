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

#[cfg(feature = "host")]
pub fn heal(name: &str) -> bool {
    use host_core::autostart::win_io;
    let Ok(exe) = std::env::current_exe().map(|p| p.to_string_lossy().into_owned()) else { return false };
    let local = std::env::var("LOCALAPPDATA").ok();
    let files = std::env::var("ProgramFiles").ok();
    let dirs = crate::os::autostart::install_dirs(&exe, local.as_deref(), files.as_deref());
    let refs: Vec<&str> = dirs.iter().map(String::as_str).collect();
    match win_io::rewrite_if_own(&win_io::KEYS, name, &exe, &refs) {
        Ok(changed) => changed,
        Err(e) => {
            eprintln!("orrery-win: autostart heal: {e}");
            false
        }
    }
}

#[cfg(not(feature = "host"))]
pub fn heal(_name: &str) -> bool {
    false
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
